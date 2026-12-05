//! Decoding field values from a data record's payload.
//!
//! Stored layouts (all confirmed by the Java, C# and Dart readers unless
//! marked otherwise in `FieldType::unverified`):
//!
//! * integers and SREAL/REAL: little-endian two's complement / IEEE 754
//! * DATE: u32 `yyyy << 16 | mm << 8 | dd` (0 = no date). This is the
//!   TopSpeed driver's DATE layout, not the Clarion standard day number.
//! * TIME: u32 `hh << 24 | mm << 16 | ss << 8 | hundredths` (0 = no time)
//! * DECIMAL: packed BCD, high nibble of the first byte is the sign (0 =
//!   positive), then digits; `places` digits after the point
//! * PDECIMAL: packed BCD with the sign in the low nibble of the last byte
//!   (0xD negative)
//! * BFLOAT4/8: Microsoft Binary Format floats
//! * STRING/PICTURE: space padded; CSTRING: NUL terminated; PSTRING:
//!   length byte first

use crate::encoding::TextEncoding;
use crate::schema::{Field, FieldType, TableDef};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    /// A number, as exact JSON number text (`12`, `-3.50`, `1.5e-7`).
    Number(String),
    Text(String),
    Date(String),
    Time(String),
    Bytes(Vec<u8>),
    Array(Vec<Value>),
    Group(Vec<(String, Value)>),
}

fn days_in_month(y: u32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        _ => 0,
    }
}

fn float_text(f: f64, as_f32: bool) -> Value {
    if !f.is_finite() {
        return Value::Text(f.to_string());
    }
    // Shortest text that round-trips at the stored precision.
    let s = if as_f32 {
        format!("{:?}", f as f32)
    } else {
        format!("{f:?}")
    };
    Value::Number(s)
}

/// Formats BCD digits with `places` decimals; `None` when a nibble is not
/// a decimal digit.
fn bcd_text(digits: &[u8], places: usize, negative: bool) -> Option<String> {
    if digits.iter().any(|&d| d > 9) {
        return None;
    }
    let mut s: String = digits.iter().map(|d| (b'0' + d) as char).collect();
    while s.len() < places + 1 {
        s.insert(0, '0');
    }
    let (int, frac) = s.split_at(s.len() - places);
    let int = int.trim_start_matches('0');
    let int = if int.is_empty() { "0" } else { int };
    let zero = digits.iter().all(|&d| d == 0);
    let mut out = String::new();
    if negative && !zero {
        out.push('-');
    }
    out.push_str(int);
    if places > 0 {
        out.push('.');
        out.push_str(frac);
    }
    Some(out)
}

fn mbf(b: &[u8]) -> f64 {
    let n = b.len();
    let exponent = b[n - 1];
    if exponent == 0 {
        return 0.0;
    }
    let top = (((b[n - 2] & 0x7f) as u32) << 16) | ((b[n - 3] as u32) << 8) | b[n - 4] as u32;
    let mut fraction = top as f64 / (1u64 << 23) as f64;
    if n == 8 {
        let low = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        fraction += low as f64 / (1u64 << 55) as f64;
    }
    let v = (1.0 + fraction) * 2f64.powi(exponent as i32 - 129);
    if b[n - 2] & 0x80 != 0 { -v } else { v }
}

fn trim_end_pad(b: &[u8]) -> &[u8] {
    let end = b
        .iter()
        .rposition(|&c| c != b' ' && c != 0)
        .map_or(0, |i| i + 1);
    &b[..end]
}

/// Decodes one element of `f` stored at `p[o..o+len]`. Problems are added
/// to `warn`.
pub fn decode_element(
    p: &[u8],
    f: &Field,
    o: usize,
    len: usize,
    enc: &TextEncoding,
    warn: &mut Vec<String>,
) -> Value {
    let Some(b) = p.get(o..o + len) else {
        warn.push(format!(
            "{}: bytes {o}..{} lie beyond the {}-byte record",
            f.name,
            o + len,
            p.len()
        ));
        return Value::Null;
    };
    if let Some(n) = f.ftype.fixed_size()
        && n != len
    {
        warn.push(format!(
            "{}: {} element is {len} bytes, expected {n}; exported as bytes",
            f.name,
            f.ftype.name()
        ));
        return Value::Bytes(b.to_vec());
    }
    let u32le = || u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    match f.ftype {
        FieldType::Byte => Value::Number(b[0].to_string()),
        FieldType::Short => Value::Number(i16::from_le_bytes([b[0], b[1]]).to_string()),
        FieldType::UShort => Value::Number(u16::from_le_bytes([b[0], b[1]]).to_string()),
        FieldType::Long => Value::Number((u32le() as i32).to_string()),
        FieldType::ULong => Value::Number(u32le().to_string()),
        FieldType::SReal => float_text(f32::from_bits(u32le()) as f64, true),
        FieldType::Real => {
            let mut a = [0u8; 8];
            a.copy_from_slice(b);
            float_text(f64::from_le_bytes(a), false)
        }
        FieldType::BFloat4 => float_text(mbf(b), true),
        FieldType::BFloat8 => float_text(mbf(b), false),
        FieldType::Date => {
            let v = u32le();
            if v == 0 {
                return Value::Null;
            }
            let (y, m, d) = (v >> 16, (v >> 8) & 0xff, v & 0xff);
            if y == 0 || m == 0 || m > 12 || d == 0 || d > days_in_month(y, m) {
                warn.push(format!(
                    "{}: invalid DATE 0x{v:08x} (y={y} m={m} d={d}); exported as stored",
                    f.name
                ));
                return Value::Text(format!("0x{v:08x}"));
            }
            Value::Date(format!("{y:04}-{m:02}-{d:02}"))
        }
        FieldType::Time => {
            let v = u32le();
            if v == 0 {
                return Value::Null;
            }
            let (h, m, s, c) = (
                (v >> 24) & 0x7f,
                (v >> 16) & 0xff,
                (v >> 8) & 0xff,
                v & 0xff,
            );
            if h > 23 || m > 59 || s > 59 || c > 99 {
                warn.push(format!(
                    "{}: invalid TIME 0x{v:08x}; exported as stored",
                    f.name
                ));
                return Value::Text(format!("0x{v:08x}"));
            }
            Value::Time(format!("{h:02}:{m:02}:{s:02}.{c:02}"))
        }
        FieldType::Decimal | FieldType::PDecimal => {
            if b.is_empty() {
                return Value::Null;
            }
            let (digits, negative): (Vec<u8>, bool) = if f.ftype == FieldType::Decimal {
                let mut d = vec![b[0] & 0x0f];
                for x in &b[1..] {
                    d.push(x >> 4);
                    d.push(x & 0x0f);
                }
                (d, b[0] >> 4 != 0)
            } else {
                let mut d = Vec::new();
                for (i, x) in b.iter().enumerate() {
                    d.push(x >> 4);
                    if i + 1 < b.len() {
                        d.push(x & 0x0f);
                    }
                }
                (d, b[b.len() - 1] & 0x0f == 0x0d)
            };
            match bcd_text(&digits, f.places as usize, negative) {
                Some(s) => Value::Number(s),
                None => {
                    warn.push(format!(
                        "{}: {} bytes {} are not BCD digits; exported as bytes",
                        f.name,
                        f.ftype.name(),
                        crate::bytes::hex(b)
                    ));
                    Value::Bytes(b.to_vec())
                }
            }
        }
        FieldType::String | FieldType::Picture => Value::Text(enc.decode(trim_end_pad(b))),
        FieldType::CString => {
            let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
            Value::Text(enc.decode(&b[..end]))
        }
        FieldType::PString => {
            if b.is_empty() {
                return Value::Text(String::new());
            }
            let n = (b[0] as usize).min(b.len() - 1);
            if b[0] as usize > b.len() - 1 {
                warn.push(format!(
                    "{}: PSTRING length byte {} exceeds the field; truncated",
                    f.name, b[0]
                ));
            }
            Value::Text(enc.decode(&b[1..1 + n]))
        }
        FieldType::Group | FieldType::Unknown => Value::Bytes(b.to_vec()),
    }
}

/// The value of field `f` (an array for DIM fields), with `base` added to
/// its offset (used for members of DIM groups).
pub fn field_value(
    p: &[u8],
    f: &Field,
    base: usize,
    enc: &TextEncoding,
    warn: &mut Vec<String>,
) -> Value {
    let el = f.element_length();
    if f.count() > 1 {
        Value::Array(
            (0..f.count())
                .map(|k| decode_element(p, f, base + f.offset + k * el, el, enc, warn))
                .collect(),
        )
    } else {
        decode_element(p, f, base + f.offset, f.length, enc, warn)
    }
}

/// A column of the flat (default) row layout: every non-GROUP field.
#[derive(Clone, Debug)]
pub struct Column {
    pub field: usize,
    pub name: String,
    /// DIM'd GROUPs enclosing the field, outermost first.
    pub dims: Vec<usize>,
}

/// Flat columns: every field that is not a GROUP (GROUPs without member
/// fields are kept, as raw bytes). Named by label; labels that occur more
/// than once are qualified with their GROUP path, then numbered.
pub fn columns(def: &TableDef) -> Vec<Column> {
    let has_children = |i: usize| def.fields.iter().any(|f| f.parent == Some(i));
    let mut cols: Vec<Column> = Vec::new();
    for f in &def.fields {
        if f.ftype == FieldType::Group && has_children(f.index) {
            continue;
        }
        let mut dims = Vec::new();
        let mut p = f.parent;
        while let Some(g) = p {
            if def.fields[g].count() > 1 {
                dims.push(g);
            }
            p = def.fields[g].parent;
        }
        dims.reverse();
        cols.push(Column {
            field: f.index,
            name: f.label().to_string(),
            dims,
        });
    }
    let count = |cols: &[Column], n: &str| cols.iter().filter(|c| c.name == n).count();
    let dup: Vec<bool> = cols.iter().map(|c| count(&cols, &c.name) > 1).collect();
    for (c, d) in cols.iter_mut().zip(dup) {
        if d {
            let mut path = vec![def.fields[c.field].label().to_string()];
            let mut p = def.fields[c.field].parent;
            while let Some(g) = p {
                path.push(def.fields[g].label().to_string());
                p = def.fields[g].parent;
            }
            path.reverse();
            c.name = path.join(".");
        }
    }
    let names: Vec<String> = cols.iter().map(|c| c.name.clone()).collect();
    for c in cols.iter_mut() {
        if names.iter().filter(|n| **n == c.name).count() > 1 {
            c.name = format!("{}#{}", c.name, c.field);
        }
    }
    cols
}

/// The value of a flat column: DIM'd enclosing GROUPs become arrays.
pub fn column_value(
    def: &TableDef,
    c: &Column,
    p: &[u8],
    enc: &TextEncoding,
    warn: &mut Vec<String>,
) -> Value {
    fn rec(
        def: &TableDef,
        f: &Field,
        dims: &[usize],
        base: usize,
        p: &[u8],
        enc: &TextEncoding,
        warn: &mut Vec<String>,
    ) -> Value {
        match dims.split_first() {
            None => field_value(p, f, base, enc, warn),
            Some((&g, rest)) => {
                let g = &def.fields[g];
                let el = g.element_length();
                Value::Array(
                    (0..g.count())
                        .map(|k| rec(def, f, rest, base + k * el, p, enc, warn))
                        .collect(),
                )
            }
        }
    }
    rec(def, &def.fields[c.field], &c.dims, 0, p, enc, warn)
}

/// The nested row layout: GROUPs become objects (arrays of objects when
/// DIM'd), keyed by label.
pub fn nested_values(
    def: &TableDef,
    p: &[u8],
    enc: &TextEncoding,
    warn: &mut Vec<String>,
) -> Vec<(String, Value)> {
    fn members(
        def: &TableDef,
        parent: Option<usize>,
        base: usize,
        p: &[u8],
        enc: &TextEncoding,
        warn: &mut Vec<String>,
    ) -> Vec<(String, Value)> {
        def.children(parent)
            .map(|f| {
                let has_children = def.fields.iter().any(|x| x.parent == Some(f.index));
                let v = if f.ftype == FieldType::Group && has_children {
                    if f.count() > 1 {
                        let el = f.element_length();
                        Value::Array(
                            (0..f.count())
                                .map(|k| {
                                    Value::Group(members(
                                        def,
                                        Some(f.index),
                                        base + k * el,
                                        p,
                                        enc,
                                        warn,
                                    ))
                                })
                                .collect(),
                        )
                    } else {
                        Value::Group(members(def, Some(f.index), base, p, enc, warn))
                    }
                } else {
                    field_value(p, f, base, enc, warn)
                };
                (f.label().to_string(), v)
            })
            .collect()
    }
    members(def, None, 0, p, enc, warn)
}

/// A Clarion standard date (days since 1800-12-28; 0 = no date) as
/// `YYYY-MM-DD`. Valid Clarion dates run from 1801-01-01 (4) to
/// 9999-12-31 (2994626).
pub fn clarion_date(n: i64) -> Option<String> {
    if !(4..=2_994_626).contains(&n) {
        return None;
    }
    // Days from 1970-01-01 (Clarion day 61730), then the civil-from-days
    // algorithm (Howard Hinnant).
    let z = n - 61_730 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    Some(format!("{y:04}-{m:02}-{d:02}"))
}

/// A Clarion standard time (hundredths of a second since midnight, plus
/// one; 0 = no time) as `HH:MM:SS.cc`.
pub fn clarion_time(n: i64) -> Option<String> {
    if !(1..=8_640_000).contains(&n) {
        return None;
    }
    let c = n - 1;
    Some(format!(
        "{:02}:{:02}:{:02}.{:02}",
        c / 360_000,
        c / 6000 % 60,
        c / 100 % 60,
        c % 100
    ))
}

/// Reinterprets an integer value as a Clarion standard date or time (for
/// LONG fields the application uses that way). Arrays are converted
/// element by element; 0 becomes null; out-of-range values are kept.
pub fn as_clarion(v: Value, time: bool, warn: &mut Vec<String>, name: &str) -> Value {
    match v {
        Value::Array(a) => Value::Array(
            a.into_iter()
                .map(|x| as_clarion(x, time, warn, name))
                .collect(),
        ),
        Value::Number(s) => match s.parse::<i64>() {
            Ok(0) => Value::Null,
            Ok(n) => {
                let r = if time {
                    clarion_time(n)
                } else {
                    clarion_date(n)
                };
                match r {
                    Some(t) if time => Value::Time(t),
                    Some(d) => Value::Date(d),
                    None => {
                        warn.push(format!(
                            "{name}: {n} is not a valid Clarion standard {}; kept as a number",
                            if time { "time" } else { "date" }
                        ));
                        Value::Number(s)
                    }
                }
            }
            Err(_) => Value::Number(s),
        },
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoding;

    #[test]
    fn clarion_standard_date_time() {
        assert_eq!(clarion_date(4).as_deref(), Some("1801-01-01"));
        assert_eq!(clarion_date(36_163).as_deref(), Some("1900-01-01"));
        assert_eq!(clarion_date(61_730).as_deref(), Some("1970-01-01"));
        assert_eq!(clarion_date(73_052).as_deref(), Some("2000-12-31"));
        assert_eq!(clarion_date(82_034).as_deref(), Some("2025-08-04"));
        assert_eq!(clarion_date(2_994_626).as_deref(), Some("9999-12-31"));
        assert_eq!(clarion_date(0), None);
        assert_eq!(clarion_time(1).as_deref(), Some("00:00:00.00"));
        assert_eq!(clarion_time(4_500_001).as_deref(), Some("12:30:00.00"));
        assert_eq!(clarion_time(8_640_000).as_deref(), Some("23:59:59.99"));
        assert_eq!(clarion_time(8_640_001), None);
        let mut w = Vec::new();
        assert_eq!(
            as_clarion(Value::Number("0".into()), false, &mut w, "D"),
            Value::Null
        );
        assert_eq!(
            as_clarion(Value::Number("-5".into()), false, &mut w, "D"),
            Value::Number("-5".into())
        );
        assert_eq!(w.len(), 1);
    }

    fn fld(t: FieldType, len: usize, places: u8) -> Field {
        Field {
            index: 0,
            type_code: 0,
            ftype: t,
            offset: 0,
            name: "F".into(),
            elements: 1,
            length: len,
            flags: 0,
            places,
            digits: 0,
            string_length: 0,
            picture: String::new(),
            parent: None,
        }
    }

    fn dec(t: FieldType, b: &[u8], places: u8) -> Value {
        let e = encoding::from_name("cp1252").unwrap();
        let mut w = Vec::new();
        decode_element(b, &fld(t, b.len(), places), 0, b.len(), &e, &mut w)
    }

    fn num(s: &str) -> Value {
        Value::Number(s.into())
    }

    #[test]
    fn integers_and_floats() {
        assert_eq!(dec(FieldType::Byte, &[0xff], 0), num("255"));
        assert_eq!(dec(FieldType::Short, &[0xfe, 0xff], 0), num("-2"));
        assert_eq!(dec(FieldType::UShort, &[0xfe, 0xff], 0), num("65534"));
        assert_eq!(
            dec(FieldType::Long, &(-70000i32).to_le_bytes(), 0),
            num("-70000")
        );
        assert_eq!(
            dec(FieldType::ULong, &u32::MAX.to_le_bytes(), 0),
            num("4294967295")
        );
        assert_eq!(dec(FieldType::SReal, &1.1f32.to_le_bytes(), 0), num("1.1"));
        assert_eq!(dec(FieldType::Real, &0.1f64.to_le_bytes(), 0), num("0.1"));
        assert_eq!(
            dec(FieldType::Real, &f64::NAN.to_le_bytes(), 0),
            Value::Text("NaN".into())
        );
    }

    #[test]
    fn mbf_floats() {
        // MBF 1.0 = 00 00 00 81 ; -2.5 = 00 00 A0 82
        assert_eq!(dec(FieldType::BFloat4, &[0, 0, 0, 0x81], 0), num("1.0"));
        assert_eq!(dec(FieldType::BFloat4, &[0, 0, 0xA0, 0x82], 0), num("-2.5"));
        assert_eq!(dec(FieldType::BFloat4, &[1, 2, 3, 0], 0), num("0.0"));
        assert_eq!(
            dec(FieldType::BFloat8, &[0, 0, 0, 0, 0, 0, 0x20, 0x83], 0),
            num("5.0")
        );
    }

    #[test]
    fn dates_times() {
        let d = (2024u32 << 16 | 2 << 8 | 29).to_le_bytes();
        assert_eq!(
            dec(FieldType::Date, &d, 0),
            Value::Date("2024-02-29".into())
        );
        assert_eq!(dec(FieldType::Date, &[0; 4], 0), Value::Null);
        let bad = (2023u32 << 16 | 2 << 8 | 29).to_le_bytes();
        assert_eq!(
            dec(FieldType::Date, &bad, 0),
            Value::Text("0x07e7021d".into())
        );
        let t = (13u32 << 24 | 45 << 16 | 30 << 8 | 12).to_le_bytes();
        assert_eq!(
            dec(FieldType::Time, &t, 0),
            Value::Time("13:45:30.12".into())
        );
        assert_eq!(dec(FieldType::Time, &[0; 4], 0), Value::Null);
    }

    #[test]
    fn decimals() {
        // DECIMAL(7,2) = 4 bytes: sign nibble + 7 digits: 0012345 -> 123.45
        assert_eq!(
            dec(FieldType::Decimal, &[0x00, 0x01, 0x23, 0x45], 2),
            num("123.45")
        );
        assert_eq!(
            dec(FieldType::Decimal, &[0xF0, 0x00, 0x01, 0x50], 2),
            num("-1.50")
        );
        assert_eq!(dec(FieldType::Decimal, &[0xF0, 0, 0, 0], 2), num("0.00"));
        assert_eq!(dec(FieldType::Decimal, &[0x00, 0x00, 0x42], 0), num("42"));
        assert!(matches!(
            dec(FieldType::Decimal, &[0x0A, 0, 0], 0),
            Value::Bytes(_)
        ));
        // PDECIMAL: digits then sign nibble: 12345D -> -123.45
        assert_eq!(
            dec(FieldType::PDecimal, &[0x12, 0x34, 0x5D], 2),
            num("-123.45")
        );
        assert_eq!(dec(FieldType::PDecimal, &[0x00, 0x7F], 1), num("0.7"));
    }

    #[test]
    fn strings() {
        assert_eq!(
            dec(FieldType::String, b"  ab  \0", 0),
            Value::Text("  ab".into())
        );
        assert_eq!(
            dec(FieldType::CString, b"ab\0cd", 0),
            Value::Text("ab".into())
        );
        assert_eq!(
            dec(FieldType::CString, b"abcd", 0),
            Value::Text("abcd".into())
        );
        assert_eq!(
            dec(FieldType::PString, b"\x02abcd", 0),
            Value::Text("ab".into())
        );
        assert_eq!(
            dec(FieldType::PString, b"\x09ab", 0),
            Value::Text("ab".into())
        );
        assert_eq!(dec(FieldType::String, &[0xE9], 0), Value::Text("é".into()));
    }

    #[test]
    fn short_payload_is_null() {
        let e = encoding::from_name("cp1252").unwrap();
        let mut w = Vec::new();
        let v = decode_element(&[1, 2], &fld(FieldType::Long, 4, 0), 0, 4, &e, &mut w);
        assert_eq!(v, Value::Null);
        assert_eq!(w.len(), 1);
    }
}
