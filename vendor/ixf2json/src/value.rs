//! Decoding column values from the data area of D records (IXFDCOLS).
//!
//! Every decoder works on a bounded slice and returns `Value::Invalid`
//! (with the stored bytes) instead of panicking or guessing.

use crate::decfloat::{self, DecFloat};
use crate::encoding::TextEncoding;

/// A decoded value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// SQL NULL (null indicator X'FFFF', or an LLS of length -1).
    Null,
    /// JSON number text: integers, exact DECIMAL with its scale, DECFLOAT,
    /// shortest round-trip floats.
    Number(String),
    /// Non-finite floating-point and DECFLOAT values: `NaN`, `sNaN`,
    /// `Infinity`, `-Infinity` (JSON has no number for them).
    Special(&'static str),
    Text(String),
    /// Binary content. `lob` distinguishes LOBs (controlled by `--blobs`)
    /// from short binary values (BINARY, VARBINARY, FOR BIT DATA;
    /// controlled by `--binary`).
    Binary {
        bytes: Vec<u8>,
        lob: bool,
    },
    /// An external reference kept as metadata (LOB location specifier or
    /// XML data specifier that was not resolved, or not asked to be):
    /// a JSON object describing it.
    Reference(serde_json::Value),
    /// A type code the tool does not know: the stored bytes.
    Unsupported {
        code: String,
        raw: String,
    },
    /// A value that could not be decoded: why, the stored bytes as hex,
    /// and the lossily decoded text when the problem is invalid text.
    Invalid {
        reason: String,
        raw: String,
        text: Option<String>,
    },
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn invalid(reason: impl Into<String>, raw: &[u8]) -> Value {
    Value::Invalid {
        reason: reason.into(),
        raw: hex(raw),
        text: None,
    }
}

pub fn int_le(b: &[u8]) -> Value {
    Value::Number(match b.len() {
        2 => i16::from_le_bytes([b[0], b[1]]).to_string(),
        4 => i32::from_le_bytes([b[0], b[1], b[2], b[3]]).to_string(),
        8 => i64::from_le_bytes(b.try_into().unwrap_or([0; 8])).to_string(),
        _ => return invalid("bad integer width", b),
    })
}

/// Packed decimal: `bytes` hold `2 * len - 1` digit nibbles and a sign
/// nibble (C, A, E, F positive; D, B negative). Exact: the result is the
/// decimal string with `scale` digits after the point.
pub fn packed_decimal(b: &[u8], precision: u32, scale: u32) -> Value {
    if b.is_empty() {
        return invalid("empty DECIMAL", b);
    }
    let mut digits = String::with_capacity(b.len() * 2);
    for (i, &x) in b.iter().enumerate() {
        let hi = x >> 4;
        let lo = x & 0x0F;
        if hi > 9 {
            return invalid("invalid packed-decimal digit", b);
        }
        digits.push(char::from(b'0' + hi));
        if i + 1 < b.len() {
            if lo > 9 {
                return invalid("invalid packed-decimal digit", b);
            }
            digits.push(char::from(b'0' + lo));
        }
    }
    let negative = match b[b.len() - 1] & 0x0F {
        0xD | 0xB => true,
        0xC | 0xA | 0xE | 0xF => false,
        _ => return invalid("invalid packed-decimal sign", b),
    };
    // More significant digits than the declared precision must be 0.
    let extra = digits.len().saturating_sub(precision as usize);
    if digits[..extra].bytes().any(|c| c != b'0') {
        return invalid("packed decimal exceeds its declared precision", b);
    }
    let scale = scale as usize;
    if scale > digits.len() {
        return invalid("DECIMAL scale larger than its digits", b);
    }
    let (int, frac) = digits.split_at(digits.len() - scale);
    let int = int.trim_start_matches('0');
    let int = if int.is_empty() { "0" } else { int };
    let zero = int == "0" && frac.bytes().all(|c| c == b'0');
    let mut s = String::new();
    if negative && !zero {
        s.push('-');
    }
    s.push_str(int);
    if scale > 0 {
        s.push('.');
        s.push_str(frac);
    }
    Value::Number(s)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum FloatOrder {
    /// Decide per column from the first value whose two readings differ in
    /// plausibility (see the README); little-endian when undecided
    Auto,
    Little,
    Big,
}

/// A float reading that is unlikely in business data: not finite,
/// subnormal, or with a magnitude outside 1e-30 .. 1e30 (1e-20 .. 1e20 for
/// REAL). Zero is plausible.
pub fn implausible(b: &[u8], little: bool) -> bool {
    match b.len() {
        8 => {
            let a: [u8; 8] = b.try_into().unwrap_or([0; 8]);
            let v = if little {
                f64::from_le_bytes(a)
            } else {
                f64::from_be_bytes(a)
            };
            v != 0.0 && (!v.is_normal() || !(1e-30..=1e30).contains(&v.abs()))
        }
        4 => {
            let a: [u8; 4] = b.try_into().unwrap_or([0; 4]);
            let v = if little {
                f32::from_le_bytes(a)
            } else {
                f32::from_be_bytes(a)
            };
            v != 0.0 && (!v.is_normal() || !(1e-20..=1e20).contains(&v.abs()))
        }
        _ => true,
    }
}

pub fn float(b: &[u8], little: bool) -> Value {
    let v = match b.len() {
        8 => {
            let a: [u8; 8] = b.try_into().unwrap_or([0; 8]);
            if little {
                f64::from_le_bytes(a)
            } else {
                f64::from_be_bytes(a)
            }
        }
        4 => {
            let a: [u8; 4] = b.try_into().unwrap_or([0; 4]);
            let f = if little {
                f32::from_le_bytes(a)
            } else {
                f32::from_be_bytes(a)
            };
            if f.is_finite() {
                // Shortest text that round-trips the f32 itself.
                return Value::Number(f.to_string());
            }
            f as f64
        }
        _ => return invalid("FLOAT length must be 4 or 8", b),
    };
    if v.is_nan() {
        Value::Special("NaN")
    } else if v.is_infinite() {
        Value::Special(if v > 0.0 { "Infinity" } else { "-Infinity" })
    } else {
        // `{:?}` is the shortest text that round-trips (`1.5`, `1e300`,
        // `-0.0`), all valid JSON numbers.
        Value::Number(format!("{v:?}"))
    }
}

pub fn dec_float(b: &[u8]) -> Value {
    match decfloat::decode(b) {
        Some(DecFloat::Finite(s)) => Value::Number(s),
        Some(DecFloat::Special(s)) => Value::Special(s),
        None => invalid("DECFLOAT length must be 8 or 16", b),
    }
}

/// Text with the column's encoding; invalid bytes are kept.
pub fn text(b: &[u8], enc: &TextEncoding, trim: bool) -> Value {
    let (mut s, bad) = enc.decode(b);
    if trim {
        let t = s.trim_end_matches([' ', '\u{3000}', '\0']).len();
        s.truncate(t);
    }
    if bad {
        Value::Invalid {
            reason: format!("text not valid in {}", enc.name),
            raw: hex(b),
            text: Some(s),
        }
    } else {
        Value::Text(s)
    }
}

fn digits(s: &str) -> Option<u32> {
    if !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()) {
        s.parse().ok()
    } else {
        None
    }
}

fn valid_date(y: u32, m: u32, d: u32) -> bool {
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=9999).contains(&y) && (1..=days).contains(&d)
}

/// `yyyy-mm-dd` (also accepted: `mm/dd/yyyy`, `dd.mm.yyyy`) -> `yyyy-mm-dd`.
fn date_str(s: &str) -> Option<String> {
    let (y, m, d) = if s.len() == 10 && &s[4..5] == "-" && &s[7..8] == "-" {
        (&s[0..4], &s[5..7], &s[8..10])
    } else if s.len() == 10 && &s[2..3] == "/" && &s[5..6] == "/" {
        (&s[6..10], &s[0..2], &s[3..5])
    } else if s.len() == 10 && &s[2..3] == "." && &s[5..6] == "." {
        (&s[6..10], &s[3..5], &s[0..2])
    } else {
        return None;
    };
    let (y, m, d) = (digits(y)?, digits(m)?, digits(d)?);
    valid_date(y, m, d).then(|| format!("{y:04}-{m:02}-{d:02}"))
}

/// `hh.mm.ss` or `hh:mm:ss` -> `hh:mm:ss` (24:00:00 is valid in Db2).
fn time_str(s: &str) -> Option<String> {
    if s.len() != 8 || !matches!(&s[2..3], "." | ":") || !matches!(&s[5..6], "." | ":") {
        return None;
    }
    let (h, m, sec) = (digits(&s[0..2])?, digits(&s[3..5])?, digits(&s[6..8])?);
    let ok = (h < 24 && m < 60 && sec < 60) || (h == 24 && m == 0 && sec == 0);
    ok.then(|| format!("{h:02}:{m:02}:{sec:02}"))
}

/// `yyyy-mm-dd-hh.mm.ss[.n...]` -> `yyyy-mm-ddThh:mm:ss[.n...]`.
fn timestamp_str(s: &str) -> Option<String> {
    if s.len() < 19 || !s.is_char_boundary(10) || !s.is_char_boundary(19) {
        return None;
    }
    let date = date_str(&s[0..10])?;
    if !matches!(&s[10..11], "-" | " " | "T") {
        return None;
    }
    let time = time_str(&s[11..19])?;
    let frac = &s[19..];
    if frac.is_empty() {
        return Some(format!("{date}T{time}"));
    }
    let f = frac.strip_prefix(['.', ','])?;
    (!f.is_empty() && f.len() <= 12 && f.bytes().all(|c| c.is_ascii_digit()))
        .then(|| format!("{date}T{time}.{f}"))
}

#[derive(Clone, Copy)]
pub enum Temporal {
    Date,
    Time,
    Timestamp,
}

/// DATE / TIME / TIMESTAMP stored as characters (ASCII in PC/IXF).
pub fn temporal(b: &[u8], t: Temporal) -> Value {
    let Ok(s) = std::str::from_utf8(b) else {
        return invalid("temporal value is not ASCII", b);
    };
    let s = s.trim_end_matches([' ', '\0']);
    let r = match t {
        Temporal::Date => date_str(s),
        Temporal::Time => time_str(s),
        Temporal::Timestamp => timestamp_str(s),
    };
    match r {
        Some(v) => Value::Text(v),
        None => Value::Invalid {
            reason: "not a valid date/time".into(),
            raw: hex(b),
            text: Some(s.to_string()),
        },
    }
}

/// File extension for binary content written with `--blobs DIR`.
pub fn sniff(b: &[u8]) -> &'static str {
    if b.starts_with(b"\x89PNG") {
        "png"
    } else if b.starts_with(b"\xFF\xD8\xFF") {
        "jpg"
    } else if b.starts_with(b"GIF8") {
        "gif"
    } else if b.starts_with(b"BM") && b.len() > 14 {
        "bmp"
    } else if b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") {
        "tif"
    } else if b.starts_with(b"%PDF") {
        "pdf"
    } else if b.starts_with(b"PK\x03\x04") {
        "zip"
    } else if b.starts_with(b"{\\rtf") {
        "rtf"
    } else if b.starts_with(b"\xD0\xCF\x11\xE0") {
        "ole"
    } else {
        "bin"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn num(v: Value) -> String {
        match v {
            Value::Number(s) => s,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn decimals() {
        // DECIMAL(5,2) 123.45 -> 3 bytes 12 34 5C
        assert_eq!(num(packed_decimal(&[0x12, 0x34, 0x5C], 5, 2)), "123.45");
        assert_eq!(num(packed_decimal(&[0x12, 0x34, 0x5D], 5, 2)), "-123.45");
        assert_eq!(num(packed_decimal(&[0x00, 0x00, 0x0D], 5, 2)), "0.00");
        assert_eq!(num(packed_decimal(&[0x00, 0x00, 0x5F], 5, 0)), "5");
        // DECIMAL(4,4): even precision has a leading pad nibble
        assert_eq!(num(packed_decimal(&[0x00, 0x12, 0x3C], 4, 4)), "0.0123");
        assert!(matches!(
            packed_decimal(&[0x10, 0x12, 0x3C], 4, 4),
            Value::Invalid { .. }
        ));
        assert!(matches!(
            packed_decimal(&[0x1A, 0x0C], 3, 0),
            Value::Invalid { .. }
        ));
        assert!(matches!(
            packed_decimal(&[0x12, 0x30], 3, 0),
            Value::Invalid { .. }
        ));
        // 31 digits, exact
        let mut b = vec![0x99u8; 15];
        b.push(0x9C);
        assert_eq!(
            num(packed_decimal(&b, 31, 2)),
            format!("{}.99", "9".repeat(29))
        );
    }

    #[test]
    fn integers_and_floats() {
        assert_eq!(num(int_le(&(-2i16).to_le_bytes())), "-2");
        assert_eq!(num(int_le(&i64::MIN.to_le_bytes())), i64::MIN.to_string());
        assert_eq!(num(float(&1.5f64.to_le_bytes(), true)), "1.5");
        assert_eq!(num(float(&1.5f64.to_be_bytes(), false)), "1.5");
        assert_eq!(num(float(&0.1f32.to_le_bytes(), true)), "0.1");
        assert_eq!(num(float(&(-0.0f64).to_le_bytes(), true)), "-0.0");
        assert_eq!(float(&f64::NAN.to_le_bytes(), true), Value::Special("NaN"));
        assert_eq!(
            float(&f64::NEG_INFINITY.to_le_bytes(), true),
            Value::Special("-Infinity")
        );
        assert!(!implausible(&123.45f64.to_le_bytes(), true));
        assert!(implausible(&123.45f64.to_le_bytes(), false));
        assert!(implausible(&1.0f64.to_le_bytes(), false));
    }

    #[test]
    fn temporals() {
        let t = |s: &str, k| match temporal(s.as_bytes(), k) {
            Value::Text(s) => s,
            other => format!("{other:?}"),
        };
        assert_eq!(t("2024-02-29", Temporal::Date), "2024-02-29");
        assert!(t("2023-02-29", Temporal::Date).contains("Invalid"));
        assert_eq!(t("12.34.56", Temporal::Time), "12:34:56");
        assert_eq!(t("24.00.00", Temporal::Time), "24:00:00");
        assert_eq!(
            t("2024-01-31-23.59.58.123456", Temporal::Timestamp),
            "2024-01-31T23:59:58.123456"
        );
        assert_eq!(
            t("2024-01-31-23.59.58", Temporal::Timestamp),
            "2024-01-31T23:59:58"
        );
        assert!(t("2024-01-31-23.59.58.", Temporal::Timestamp).contains("Invalid"));
    }
}
