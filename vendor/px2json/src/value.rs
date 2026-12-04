//! Decoding of record field values.
//!
//! User data is stored big-endian ("hi-byte to low-byte") with the sign bit
//! of the first byte inverted, so that records sort bytewise; a field of
//! all zero bytes is blank. Blank is not zero: a blank Number, Date or
//! Logical decodes to `Null`, a stored zero to `0`.

/// A decoded value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// Blank (Paradox has no separate SQL NULL).
    Null,
    Bool(bool),
    /// JSON number text: integers, shortest round-trip floats, and BCD with
    /// its stored scale (`12.500`).
    Number(String),
    Text(String),
    /// Binary content: `ext` is the file extension used with `--blobs DIR`
    /// (detected for common image formats, otherwise `bin`).
    Binary {
        bytes: Vec<u8>,
        ext: &'static str,
    },
    /// A value that could not be decoded; the stored bytes as hex, and why.
    Invalid {
        raw: String,
        reason: String,
    },
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn blank(b: &[u8]) -> bool {
    b.iter().all(|&c| c == 0)
}

/// Short (2 bytes), Long / Autoincrement / Date / Time (4 bytes).
pub fn sortable_int(b: &[u8]) -> Option<i64> {
    if blank(b) {
        return None;
    }
    Some(match b.len() {
        2 => (u16::from_be_bytes([b[0], b[1]]) ^ 0x8000) as i16 as i64,
        4 => (u32::from_be_bytes([b[0], b[1], b[2], b[3]]) ^ 0x8000_0000) as i32 as i64,
        _ => return None,
    })
}

/// Number, Money and Timestamp: an IEEE double, big-endian; positive values
/// have the sign bit inverted, negative values have every bit inverted.
pub fn sortable_f64(b: &[u8]) -> Option<f64> {
    if blank(b) || b.len() != 8 {
        return None;
    }
    let mut t = [0u8; 8];
    t.copy_from_slice(b);
    if t[0] & 0x80 != 0 {
        t[0] &= 0x7F;
    } else {
        for x in &mut t {
            *x = !*x;
        }
    }
    Some(f64::from_be_bytes(t))
}

/// Shortest text that round-trips the double, as a JSON number.
pub fn f64_text(v: f64) -> Option<String> {
    if !v.is_finite() {
        return None;
    }
    if v == 0.0 {
        return Some("0".into());
    }
    if v.fract() == 0.0 && v.abs() < 1e15 {
        return Some(format!("{}", v as i64));
    }
    Some(format!("{v:?}"))
}

/// BCD: 17 bytes. Byte 0 holds the sign (bit 7 set = positive) and the
/// scale (bits 0..5); then 32 decimal digits, one per nibble, the last
/// `scale` of them after the decimal point. Negative values store every
/// digit nibble inverted (9 - d is not used; d ^ 0xF is).
pub fn bcd(b: &[u8], field_scale: u8) -> Value {
    if blank(b) {
        return Value::Null;
    }
    let positive = b[0] & 0x80 != 0;
    let scale = (b[0] & 0x3F) as usize;
    // Paradox writes a blank BCD as the scale byte with the sign bit clear
    // and no digits (which would otherwise read as "-FFFF...").
    if !positive && b[1..].iter().all(|&c| c == 0) {
        return Value::Null;
    }
    let invalid = |why: &str| Value::Invalid {
        raw: hex(b),
        reason: why.to_string(),
    };
    if scale > 32 {
        return invalid("BCD scale above 32");
    }
    let mut digits = String::with_capacity(34);
    for i in 2..34 {
        let byte = b[i / 2];
        let nib = if i % 2 == 0 { byte >> 4 } else { byte & 0x0F };
        let d = if positive { nib } else { nib ^ 0x0F };
        if d > 9 {
            return invalid("BCD digit out of range");
        }
        digits.push((b'0' + d) as char);
    }
    let (int, frac) = digits.split_at(32 - scale);
    let int = int.trim_start_matches('0');
    let mut s = String::new();
    if !positive {
        s.push('-');
    }
    s.push_str(if int.is_empty() { "0" } else { int });
    if !frac.is_empty() {
        s.push('.');
        s.push_str(frac);
    }
    if s == "-0" || (s.starts_with("-0.") && s[3..].bytes().all(|c| c == b'0')) {
        s.remove(0);
    }
    if scale != field_scale as usize {
        // The value is still exact; the declared scale is only a display
        // property, but a mismatch is unusual enough to report.
        return Value::Invalid {
            raw: hex(b),
            reason: format!(
                "BCD value has scale {scale}, the field declares {field_scale} (value {s})"
            ),
        };
    }
    Value::Number(s)
}

/// Days since 0001-01-01 (day 1, proleptic Gregorian; the "Rata Die"
/// count) to a calendar date. Paradox and Delphi (`TTimeStamp.Date`) use
/// this count.
pub fn civil_from_rata_die(rd: i64) -> (i64, u32, u32) {
    // Howard Hinnant's civil_from_days, shifted from the Unix epoch.
    let z = rd - 719_163 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn date_text(rd: i64) -> String {
    let (y, m, d) = civil_from_rata_die(rd);
    let year = if (0..=9999).contains(&y) {
        format!("{y:04}")
    } else if y < 0 {
        format!("-{:04}", -y)
    } else {
        format!("+{y}")
    };
    format!("{year}-{m:02}-{d:02}")
}

pub fn time_text(ms: i64) -> String {
    let (h, m, s, f) = (ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000);
    if f == 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{h:02}:{m:02}:{s:02}.{f:03}")
    }
}

/// Date: a sortable 4-byte day count (1 = 0001-01-01).
pub fn date(b: &[u8]) -> Value {
    match sortable_int(b) {
        None => Value::Null,
        Some(rd) if rd < 1 => Value::Invalid {
            raw: hex(b),
            reason: format!("date before 0001-01-01 (day {rd}, {})", date_text(rd)),
        },
        Some(rd) => Value::Text(date_text(rd)),
    }
}

/// Time: a sortable 4-byte count of milliseconds since midnight.
pub fn time(b: &[u8]) -> Value {
    match sortable_int(b) {
        None => Value::Null,
        Some(ms) if !(0..86_400_000).contains(&ms) => Value::Invalid {
            raw: hex(b),
            reason: format!("time of {ms} ms is outside one day"),
        },
        Some(ms) => Value::Text(time_text(ms)),
    }
}

/// Timestamp: a sortable double, milliseconds since day 0 of the Date
/// count (so `days * 86400000 + ms_of_day`). A stored 0 is blank too.
pub fn timestamp(b: &[u8]) -> Value {
    let Some(v) = sortable_f64(b) else {
        return Value::Null;
    };
    if v == 0.0 {
        return Value::Null;
    }
    if !v.is_finite() || v.abs() > 1e18 {
        return Value::Invalid {
            raw: hex(b),
            reason: "timestamp out of range".into(),
        };
    }
    let ms = v.round() as i64;
    let (days, rem) = (ms.div_euclid(86_400_000), ms.rem_euclid(86_400_000));
    if days < 1 {
        return Value::Invalid {
            raw: hex(b),
            reason: format!(
                "timestamp before 0001-01-01 ({}T{})",
                date_text(days),
                time_text(rem)
            ),
        };
    }
    Value::Text(format!("{}T{}", date_text(days), time_text(rem)))
}

/// Logical: 0x80 false, 0x81 true, 0 blank.
pub fn logical(b: u8) -> Value {
    match b {
        0 => Value::Null,
        0x80 => Value::Bool(false),
        0x81 => Value::Bool(true),
        other => Value::Invalid {
            raw: format!("{other:02x}"),
            reason: "logical byte is not 0x80 or 0x81".into(),
        },
    }
}

/// File extension for binary content, from its magic bytes.
pub fn sniff(b: &[u8]) -> &'static str {
    if b.starts_with(b"BM") && b.len() > 14 {
        "bmp"
    } else if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "jpg"
    } else if b.starts_with(b"\x89PNG") {
        "png"
    } else if b.starts_with(b"GIF8") {
        "gif"
    } else if b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") {
        "tif"
    } else if b.starts_with(b"%PDF") {
        "pdf"
    } else if b.starts_with(b"{\\rtf") {
        "rtf"
    } else if b.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        // OLE2 compound document (embedded Word/Excel objects).
        "ole"
    } else if b.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A]) {
        "wmf"
    } else {
        "bin"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers() {
        assert_eq!(sortable_int(&[0x80, 0x01]), Some(1));
        assert_eq!(sortable_int(&[0x81, 0x00]), Some(256));
        assert_eq!(sortable_int(&[0x7F, 0xFF]), Some(-1));
        assert_eq!(sortable_int(&[0x80, 0x00]), Some(0));
        assert_eq!(sortable_int(&[0, 0]), None);
        assert_eq!(sortable_int(&[0x80, 0, 0, 0x28]), Some(40));
        assert_eq!(sortable_int(&[0x7F, 0xFF, 0xFF, 0xD8]), Some(-40));
    }

    fn enc(v: f64) -> [u8; 8] {
        let mut b = v.to_be_bytes();
        if v.is_sign_negative() {
            for x in &mut b {
                *x = !*x;
            }
        } else {
            b[0] |= 0x80;
        }
        b
    }

    #[test]
    fn doubles() {
        assert_eq!(sortable_f64(&enc(1.34)), Some(1.34));
        assert_eq!(sortable_f64(&enc(-40.0)), Some(-40.0));
        assert_eq!(sortable_f64(&enc(0.0)), Some(0.0));
        assert_eq!(sortable_f64(&[0; 8]), None);
        assert_eq!(f64_text(13.002).unwrap(), "13.002");
        assert_eq!(f64_text(2777815.0).unwrap(), "2777815");
        assert_eq!(f64_text(-40.0).unwrap(), "-40");
        assert_eq!(f64_text(-0.0).unwrap(), "0");
        assert_eq!(f64_text(1e-7).unwrap(), "1e-7");
        assert_eq!(f64_text(f64::NAN), None);
    }

    #[test]
    fn dates() {
        assert_eq!(date_text(1), "0001-01-01");
        assert_eq!(date_text(719_163), "1970-01-01");
        assert_eq!(date_text(730_006), "1999-09-09");
        assert_eq!(date_text(738_886), "2024-01-01");
        assert_eq!(date_text(0), "0000-12-31");
        assert_eq!(date_text(-366), "-0001-12-31");
        assert_eq!(time_text(4_212_000), "01:10:12");
        assert_eq!(time_text(40_271_123), "11:11:11.123");
        assert_eq!(
            timestamp(&enc(62_135_722_800_000.0)),
            Value::Text("1970-01-01T11:00:00".into())
        );
    }

    #[test]
    fn bcds() {
        // +40.000000, scale 6
        let mut b = [0u8; 17];
        b[0] = 0x80 | 6;
        // digits: 26 integer digits then 6 fractional; "40" ends the integer part
        let digits = "00000000000000000000000040000000";
        for (i, c) in digits.bytes().enumerate() {
            let n = c - b'0';
            let k = i + 2;
            if k % 2 == 0 {
                b[k / 2] |= n << 4;
            } else {
                b[k / 2] |= n;
            }
        }
        assert_eq!(bcd(&b, 6), Value::Number("40.000000".into()));
        // negative: digits inverted
        let mut n = b;
        n[0] = 6;
        for x in &mut n[1..] {
            *x = !*x;
        }
        assert_eq!(bcd(&n, 6), Value::Number("-40.000000".into()));
        let mut blank = [0u8; 17];
        blank[0] = 6;
        assert_eq!(bcd(&blank, 6), Value::Null);
        assert_eq!(bcd(&[0u8; 17], 6), Value::Null);
    }

    #[test]
    fn logicals() {
        assert_eq!(logical(0x81), Value::Bool(true));
        assert_eq!(logical(0x80), Value::Bool(false));
        assert_eq!(logical(0), Value::Null);
        assert!(matches!(logical(0x82), Value::Invalid { .. }));
    }
}
