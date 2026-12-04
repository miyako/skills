//! Opening a table and iterating its records.
//!
//! Row decoding is split between the `dbase` crate and this module:
//!
//! * The crate decodes Character (up to 255 bytes), Logical, Integer and
//!   Visual FoxPro Double columns. It is given a *normalized* in-memory copy
//!   of the table holding only those columns, with every deletion flag
//!   cleared, so that it reads every record (deleted ones included; their
//!   status is tracked here) and never meets a column type it rejects.
//! * Everything else is decoded here, because the crate either does not
//!   support the type (Varchar, Varbinary, General, Picture, Blob,
//!   `_NullFlags`, dBase 7) or loses information (Numeric/Float are parsed
//!   to f64/f32, VFP Currency is an int64 read as f64, invalid dates abort
//!   the record, memo pointers of 0 and multi-block dBase III memos are
//!   mis-read). Numbers are therefore exported as the exact text stored.

use crate::encoding::{self, TextEncoding};
use crate::header::{Field, Header, MemoKind, ParseError};
use crate::memo::{self, MemoFile, MemoValue};
use dbase::{FieldIterator, FieldValue, ReadableRecord, ReaderBuilder, ReadingOptions, TrimOption};
use std::collections::BTreeMap;
use std::io::{Cursor, Read, Seek};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Text(String),
    /// A valid JSON number literal, preserving the stored digits.
    Number(String),
    Blob(Vec<u8>),
}

pub struct Row {
    /// 1-based physical record number (dBase `RECNO()`).
    pub recno: usize,
    pub deleted: bool,
    /// One value per exported (non-system) field, in field order.
    pub values: Vec<Value>,
}

pub struct Table {
    pub path: PathBuf,
    pub header: Header,
    pub encoding: TextEncoding,
    /// `"header"`, `"option"` or `"default"`.
    pub encoding_source: &'static str,
    pub memo: Option<MemoFile>,
    /// Expected memo file name when memo columns exist but no file was found.
    pub missing_memo: Option<String>,
    pub records: usize,
    pub deleted: usize,
    pub stride: usize,
    pub warnings: Vec<String>,
    /// Long names from the owning `.dbc`, by field index.
    pub long_names: BTreeMap<usize, String>,
    data: Vec<u8>,
}

/// Columns decoded by the `dbase` crate (see module docs).
fn crate_decodes(f: &Field, h: &Header, enc: &TextEncoding) -> bool {
    if h.is_level7() {
        return false;
    }
    match f.ftype {
        b'C' => f.length <= 255 && enc.inner.is_some(),
        b'L' => true,
        b'I' => f.length == 4,
        b'B' => h.is_vfp() && f.length == 8,
        _ => false,
    }
}

impl Table {
    pub fn open(path: &Path, encoding_override: Option<&str>) -> Result<Table, String> {
        let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut header =
            Header::parse(&data).map_err(|ParseError(e)| format!("{}: {e}", path.display()))?;
        let mut warnings = Vec::new();

        let (encoding, encoding_source) = match encoding_override {
            Some(name) => (
                encoding::from_name(name).ok_or_else(|| format!("unknown encoding: {name}"))?,
                "option",
            ),
            None => match encoding::code_page_for_ldid(header.ldid).and_then(|cp| {
                encoding::for_code_page(cp).ok_or(cp).map_err(|cp| {
                    warnings.push(format!(
                        "code page {cp} (language driver 0x{:02X}) is not supported; decoded as cp1252 -- pass --encoding",
                        header.ldid
                    ));
                })
                .ok()
            }) {
                Some(e) => (e, "header"),
                None => {
                    if header.ldid == 0 {
                        warnings.push(
                            "no code page recorded in the header (language driver 0x00); text decoded as cp1252 -- check for mojibake and pass --encoding (e.g. cp437, cp850, cp932)".into(),
                        );
                    } else if encoding::code_page_for_ldid(header.ldid).is_none() {
                        warnings.push(format!(
                            "unknown language driver 0x{:02X}; text decoded as cp1252 -- pass --encoding",
                            header.ldid
                        ));
                    }
                    (encoding::for_code_page(1252).unwrap(), "default")
                }
            },
        };
        for f in header.fields.iter_mut() {
            f.name = encoding.decode(&f.raw_name);
        }

        if header.encrypted {
            warnings.push("the table is flagged as encrypted; values are likely unreadable".into());
        }
        if header.incomplete_transaction {
            warnings.push("the table is flagged with an incomplete transaction".into());
        }
        if header.is_level7() {
            warnings.push(
                "dBase 7 table: Timestamp (@) columns are exported as raw bytes; verify other values".into(),
            );
        }

        let computed = header.computed_record_length();
        let stride = if header.record_length >= computed {
            if header.record_length > computed {
                warnings.push(format!(
                    "record length in header ({}) exceeds the field widths ({computed}); trailing bytes ignored",
                    header.record_length
                ));
            }
            header.record_length
        } else {
            warnings.push(format!(
                "record length in header ({}) is smaller than the field widths ({computed}); using {computed}",
                header.record_length
            ));
            computed
        };
        let available = data.len().saturating_sub(header.header_length) / stride;
        let records = if (header.num_records as usize) > available {
            warnings.push(format!(
                "header claims {} records but the file holds {available}; the file is truncated",
                header.num_records
            ));
            available
        } else {
            header.num_records as usize
        };
        let deleted = (0..records)
            .filter(|i| data[header.header_length + i * stride] == b'*')
            .count();

        let vfp = header.is_vfp();
        let needs_memo = header.fields.iter().any(|f| f.is_memo_pointer(vfp));
        let mut memo = None;
        let mut missing_memo = None;
        if needs_memo {
            let ext = path
                .extension()
                .map(|e| e.to_string_lossy().to_string())
                .unwrap_or_default();
            let kind = header.memo_kind();
            let mext = memo::memo_extension(&ext, kind);
            // Some writers pair a dBase-versioned table with an .fpt and
            // vice versa: fall back to the other extension.
            let found = memo::find_sibling(path, mext)
                .map(|p| (p, kind))
                .or_else(|| {
                    if mext == "fpt" {
                        memo::find_sibling(path, "dbt").map(|p| (p, MemoKind::Dbt4))
                    } else if mext == "dbt" {
                        memo::find_sibling(path, "fpt").map(|p| (p, MemoKind::Fpt))
                    } else {
                        None
                    }
                });
            match found {
                Some((p, k)) => {
                    memo = Some(
                        MemoFile::open(p.clone(), k)
                            .map_err(|e| format!("{}: {e}", p.display()))?,
                    )
                }
                None => {
                    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
                    let name = format!("{stem}.{mext}");
                    warnings.push(format!(
                        "memo file {name} not found beside the table; memo columns export as null"
                    ));
                    missing_memo = Some(name);
                }
            }
        }

        Ok(Table {
            path: path.to_path_buf(),
            header,
            encoding,
            encoding_source,
            memo,
            missing_memo,
            records,
            deleted,
            stride,
            warnings,
            long_names: BTreeMap::new(),
            data,
        })
    }

    pub fn name(&self) -> String {
        self.path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string()
    }

    /// Fields that carry user data (everything but `_NullFlags`).
    pub fn data_fields(&self) -> impl Iterator<Item = (usize, &Field)> {
        self.header
            .fields
            .iter()
            .enumerate()
            .filter(|(_, f)| f.ftype != b'0')
    }

    /// Exported column name: the DBC long name when known.
    pub fn column_name(&self, idx: usize) -> &str {
        self.long_names
            .get(&idx)
            .map(String::as_str)
            .unwrap_or(&self.header.fields[idx].name)
    }

    fn record(&self, i: usize) -> &[u8] {
        let start = self.header.header_length + i * self.stride;
        &self.data[start..start + self.stride]
    }

    /// Builds the normalized table handed to the `dbase` crate.
    fn normalized(&self, cols: &[usize]) -> Vec<u8> {
        let nf = cols.len();
        let header_len = 32 + 32 * nf + 1;
        let rec_len = 1 + cols
            .iter()
            .map(|&i| self.header.fields[i].length)
            .sum::<usize>();
        let mut out = Vec::with_capacity(header_len + rec_len * self.records + 1);
        out.push(0x03);
        out.extend_from_slice(&[0, 1, 1]);
        out.extend_from_slice(&(self.records as u32).to_le_bytes());
        out.extend_from_slice(&(header_len as u16).to_le_bytes());
        out.extend_from_slice(&(rec_len as u16).to_le_bytes());
        out.resize(32, 0);
        for (n, &i) in cols.iter().enumerate() {
            let f = &self.header.fields[i];
            let mut d = [0u8; 32];
            let name = format!("F{n}");
            d[..name.len()].copy_from_slice(name.as_bytes());
            d[11] = f.ftype;
            d[16] = f.length as u8;
            d[17] = f.decimals;
            out.extend_from_slice(&d);
        }
        out.push(0x0D);
        for r in 0..self.records {
            let rec = self.record(r);
            out.push(b' ');
            for &i in cols {
                let f = &self.header.fields[i];
                out.extend_from_slice(&rec[f.offset..f.offset + f.length]);
            }
        }
        out.push(0x1A);
        out
    }

    /// Calls `each` for every record in physical order.
    pub fn for_each_row(
        &mut self,
        mut each: impl FnMut(&Table, Row) -> Result<(), String>,
    ) -> Result<(), String> {
        let cols: Vec<usize> = self
            .data_fields()
            .filter(|(_, f)| crate_decodes(f, &self.header, &self.encoding))
            .map(|(i, _)| i)
            .collect();

        // The crate decodes the normalized copy in one pass; its rows line up
        // 1:1 with the physical records because every deletion flag was cleared.
        let crate_rows: Vec<CrateRow> = if cols.is_empty() {
            Vec::new()
        } else {
            let mut reader = ReaderBuilder::new()
                .with_encoding(
                    self.encoding
                        .inner
                        .clone()
                        .unwrap_or_else(|| dbase::encoding::UnicodeLossy.into()),
                )
                .with_options(ReadingOptions::default().character_trim(TrimOption::End))
                .build(Cursor::new(self.normalized(&cols)))
                .map_err(|e| format!("{}: dbase: {e}", self.path.display()))?;
            reader
                .iter_records_as::<CrateRow>()
                .enumerate()
                .map(|(r, row)| {
                    row.map_err(|e| {
                        format!("{}: record {}: dbase: {e}", self.path.display(), r + 1)
                    })
                })
                .collect::<Result<_, _>>()?
        };
        if !cols.is_empty() && crate_rows.len() != self.records {
            return Err(format!(
                "{}: dbase returned {} records, expected {}",
                self.path.display(),
                crate_rows.len(),
                self.records
            ));
        }
        let mut crate_rows = crate_rows.into_iter();

        let mut warn = Warnings::default();
        for r in 0..self.records {
            let mut crate_vals = crate_rows
                .next()
                .map(|c| c.0)
                .unwrap_or_default()
                .into_iter();
            let rec = self.record(r);
            let mut values = Vec::new();
            for (_, f) in self.data_fields() {
                let raw = &rec[f.offset..f.offset + f.length];
                let mut v = if crate_decodes(f, &self.header, &self.encoding) {
                    from_crate(crate_vals.next())
                } else {
                    self.decode_own(f, raw, rec, r + 1, &mut warn)
                };
                if let (Some(bit), Some((off, len))) = (f.null_bit, self.header.null_flags) {
                    if flag_bit(&rec[off..off + len], bit) {
                        v = Value::Null;
                    }
                }
                values.push(v);
            }
            each(
                self,
                Row {
                    recno: r + 1,
                    deleted: rec[0] == b'*',
                    values,
                },
            )?;
        }
        self.warnings.extend(warn.finish());
        Ok(())
    }

    fn decode_own(
        &self,
        f: &Field,
        raw: &[u8],
        rec: &[u8],
        recno: usize,
        w: &mut Warnings,
    ) -> Value {
        let vfp = self.header.is_vfp();
        let l7 = self.header.is_level7();
        match f.ftype {
            b'C' => {
                let t = trim_end(raw);
                Value::Text(self.encoding.decode(t))
            }
            b'L' => match raw.first() {
                Some(b'T' | b't' | b'Y' | b'y') => Value::Bool(true),
                Some(b'F' | b'f' | b'N' | b'n') => Value::Bool(false),
                _ => Value::Null,
            },
            b'N' | b'F' => {
                let s = String::from_utf8_lossy(raw);
                let t = s.trim_matches(|c: char| c == ' ' || c == '\0');
                if t.is_empty() {
                    Value::Null
                } else if t.bytes().all(|b| b == b'*') {
                    w.add(
                        &f.name,
                        "numeric overflow (stored as asterisks) exported as null",
                        recno,
                    );
                    Value::Null
                } else {
                    match normalize_number(t) {
                        Some(n) => Value::Number(n),
                        None => {
                            w.add(
                                &f.name,
                                "non-numeric text in a numeric column exported as a string",
                                recno,
                            );
                            Value::Text(t.to_string())
                        }
                    }
                }
            }
            b'D' => decode_date(raw).unwrap_or_else(|| {
                let t = String::from_utf8_lossy(raw).trim().to_string();
                w.add(&f.name, "invalid date exported as the stored text", recno);
                Value::Text(t)
            }),
            b'T' if raw.len() == 8 => decode_datetime(raw).unwrap_or_else(|| {
                w.add(&f.name, "invalid datetime exported as raw bytes", recno);
                Value::Blob(raw.to_vec())
            }),
            b'Y' if raw.len() == 8 => {
                let v = i64::from_le_bytes(raw.try_into().unwrap());
                Value::Number(format_scaled(v as i128, 4))
            }
            b'I' | b'+' if l7 && raw.len() == 4 => {
                let u = u32::from_be_bytes(raw.try_into().unwrap()) ^ 0x8000_0000;
                Value::Number((u as i32).to_string())
            }
            b'I' if raw.len() == 8 => {
                Value::Number(i64::from_le_bytes(raw.try_into().unwrap()).to_string())
            }
            b'O' if l7 && raw.len() == 8 => {
                let mut bits = u64::from_be_bytes(raw.try_into().unwrap());
                bits = if bits & (1 << 63) != 0 {
                    bits ^ (1 << 63)
                } else {
                    !bits
                };
                number_f64(f64::from_bits(bits))
            }
            b'B' if vfp && raw.len() == 8 => {
                number_f64(f64::from_le_bytes(raw.try_into().unwrap()))
            }
            // VFP sets the "binary" flag on Varchar to mean NOCPTRANS: still text.
            b'V' | b'Q' => {
                let mut bytes = raw;
                if let (Some(bit), Some((off, len))) = (f.varlen_bit, self.header.null_flags) {
                    if flag_bit(&rec[off..off + len], bit) {
                        let n = (*raw.last().unwrap_or(&0) as usize).min(raw.len());
                        bytes = &raw[..n];
                    }
                }
                if f.ftype == b'Q' {
                    Value::Blob(bytes.to_vec())
                } else {
                    Value::Text(self.encoding.decode(bytes))
                }
            }
            _ if f.is_memo_pointer(vfp) => {
                let text = f.ftype == b'M' && !f.is_binary();
                let Some(memo) = &self.memo else {
                    return Value::Null;
                };
                let Some(block) = memo::pointer(raw) else {
                    w.add(&f.name, "unreadable memo pointer exported as null", recno);
                    return Value::Null;
                };
                match memo.read(block) {
                    Ok(MemoValue::Empty) if text => Value::Text(String::new()),
                    Ok(MemoValue::Empty) => Value::Null,
                    Ok(MemoValue::Data(d)) if text => Value::Text(self.encoding.decode(&d)),
                    Ok(MemoValue::Data(d)) => Value::Blob(d),
                    Err(e) => {
                        w.add(&f.name, &format!("{e}; exported as null"), recno);
                        Value::Null
                    }
                }
            }
            _ => {
                w.add(
                    &f.name,
                    &format!(
                        "column type '{}' is not decoded; exported as raw bytes",
                        f.type_char()
                    ),
                    recno,
                );
                Value::Blob(raw.to_vec())
            }
        }
    }
}

struct CrateRow(Vec<FieldValue>);

impl ReadableRecord for CrateRow {
    fn read_using<S: Read + Seek, M: Read + Seek>(
        it: &mut FieldIterator<S, M>,
    ) -> Result<Self, dbase::FieldError> {
        let mut v = Vec::new();
        for f in it {
            v.push(f?.value);
        }
        Ok(CrateRow(v))
    }
}

fn from_crate(v: Option<FieldValue>) -> Value {
    match v {
        Some(FieldValue::Character(Some(s))) => Value::Text(s),
        Some(FieldValue::Character(None)) => Value::Text(String::new()),
        Some(FieldValue::Logical(Some(b))) => Value::Bool(b),
        Some(FieldValue::Logical(None)) => Value::Null,
        Some(FieldValue::Integer(i)) => Value::Number(i.to_string()),
        Some(FieldValue::Double(d)) => number_f64(d),
        _ => Value::Null,
    }
}

fn number_f64(d: f64) -> Value {
    if d.is_finite() {
        // Shortest round-trip representation, always a valid JSON number.
        let s = format!("{d:?}");
        Value::Number(s.strip_suffix(".0").unwrap_or(&s).to_string())
    } else {
        Value::Null
    }
}

fn flag_bit(flags: &[u8], bit: usize) -> bool {
    flags
        .get(bit / 8)
        .is_some_and(|b| b & (1 << (bit % 8)) != 0)
}

fn trim_end(b: &[u8]) -> &[u8] {
    let end = b
        .iter()
        .rposition(|&c| c != b' ' && c != 0)
        .map_or(0, |p| p + 1);
    &b[..end]
}

/// Normalizes stored numeric text to a JSON number literal without
/// changing its value or scale: `  +007.50` → `7.50`, `-.5` → `-0.5`,
/// `1,25` → `1.25`. `None` if it is not a number.
pub fn normalize_number(t: &str) -> Option<String> {
    let t = t.replace(',', ".");
    let (sign, rest) = match t.as_bytes().first()? {
        b'-' => ("-", &t[1..]),
        b'+' => ("", &t[1..]),
        _ => ("", &t[..]),
    };
    let (mant, exp) = match rest.find(['e', 'E']) {
        Some(p) => (&rest[..p], Some(&rest[p + 1..])),
        None => (rest, None),
    };
    let (int, frac) = match mant.find('.') {
        Some(p) => (&mant[..p], Some(&mant[p + 1..])),
        None => (mant, None),
    };
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if !digits(int)
        || !frac.is_none_or(digits)
        || (int.is_empty() && frac.is_none_or(str::is_empty))
    {
        return None;
    }
    let int = int.trim_start_matches('0');
    let mut out = format!("{sign}{}", if int.is_empty() { "0" } else { int });
    if let Some(fr) = frac.filter(|f| !f.is_empty()) {
        out.push('.');
        out.push_str(fr);
    }
    if let Some(e) = exp {
        let (es, ed) = match e.as_bytes().first() {
            Some(b'-') => ("-", &e[1..]),
            Some(b'+') => ("", &e[1..]),
            _ => ("", e),
        };
        if ed.is_empty() || !digits(ed) {
            return None;
        }
        out.push_str(&format!("e{es}{ed}"));
    }
    Some(out)
}

fn format_scaled(v: i128, scale: u32) -> String {
    let p = 10i128.pow(scale);
    let sign = if v < 0 { "-" } else { "" };
    let a = v.abs();
    format!("{sign}{}.{:0width$}", a / p, a % p, width = scale as usize)
}

/// `YYYYMMDD` → `YYYY-MM-DD`; blank / zero dates → null; `None` if invalid.
pub fn decode_date(raw: &[u8]) -> Option<Value> {
    let t = trim_end(raw);
    let t = &t[t.iter().position(|&c| c != b' ').unwrap_or(t.len())..];
    if t.is_empty() || t.iter().all(|&c| c == b'0') {
        return Some(Value::Null);
    }
    if t.len() != 8 || !t.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let s = std::str::from_utf8(t).ok()?;
    let (y, m, d) = (
        &s[0..4],
        s[4..6].parse::<u32>().ok()?,
        s[6..8].parse::<u32>().ok()?,
    );
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(Value::Text(format!("{y}-{m:02}-{d:02}")))
}

/// VFP DateTime: Julian day number + milliseconds since midnight (both
/// little-endian int32). Zero/zero is an empty value.
pub fn decode_datetime(raw: &[u8]) -> Option<Value> {
    let jd = i32::from_le_bytes(raw[0..4].try_into().unwrap()) as i64;
    let ms = i32::from_le_bytes(raw[4..8].try_into().unwrap()) as i64;
    if jd == 0 && ms == 0 {
        return Some(Value::Null);
    }
    if jd <= 0 || !(0..86_400_000).contains(&ms) {
        return None;
    }
    let a = jd + 32044;
    let b = (4 * a + 3) / 146_097;
    let c = a - 146_097 * b / 4;
    let d = (4 * c + 3) / 1461;
    let e = c - 1461 * d / 4;
    let m = (5 * e + 2) / 153;
    let day = e - (153 * m + 2) / 5 + 1;
    let month = m + 3 - 12 * (m / 10);
    let year = 100 * b + d - 4800 + m / 10;
    let (h, mi, s, frac) = (ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000);
    let mut out = format!("{year:04}-{month:02}-{day:02}T{h:02}:{mi:02}:{s:02}");
    if frac != 0 {
        out.push_str(&format!(".{frac:03}"));
    }
    Some(Value::Text(out))
}

/// Collapses per-record decoding problems into one warning per
/// (column, problem) with a count and the first record number.
#[derive(Default)]
struct Warnings(BTreeMap<(String, String), (usize, usize)>);

impl Warnings {
    fn add(&mut self, field: &str, msg: &str, recno: usize) {
        let e = self
            .0
            .entry((field.to_string(), msg.to_string()))
            .or_insert((0, recno));
        e.0 += 1;
    }

    fn finish(self) -> Vec<String> {
        self.0
            .into_iter()
            .map(|((f, m), (n, first))| {
                format!("{f}: {m} ({n} record(s), first at record {first})")
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(normalize_number("007.50").as_deref(), Some("7.50"));
        assert_eq!(normalize_number("-.5").as_deref(), Some("-0.5"));
        assert_eq!(normalize_number("+12").as_deref(), Some("12"));
        assert_eq!(normalize_number("1,25").as_deref(), Some("1.25"));
        assert_eq!(normalize_number("5.").as_deref(), Some("5"));
        assert_eq!(normalize_number("1.5E+03").as_deref(), Some("1.5e03"));
        assert_eq!(
            normalize_number("12345678901234567890.12").as_deref(),
            Some("12345678901234567890.12")
        );
        assert_eq!(normalize_number("."), None);
        assert_eq!(normalize_number("1-2"), None);
        assert_eq!(normalize_number("abc"), None);
    }

    #[test]
    fn currency() {
        assert_eq!(format_scaled(12345, 4), "1.2345");
        assert_eq!(format_scaled(-5, 4), "-0.0005");
    }

    #[test]
    fn datetime() {
        // 2451545 = 2000-01-01; 13:45:30.250
        let mut raw = 2_451_545i32.to_le_bytes().to_vec();
        raw.extend_from_slice(&(49_530_250i32).to_le_bytes());
        assert_eq!(
            decode_datetime(&raw),
            Some(Value::Text("2000-01-01T13:45:30.250".into()))
        );
        assert_eq!(decode_datetime(&[0; 8]), Some(Value::Null));
    }

    #[test]
    fn dates() {
        assert_eq!(
            decode_date(b"19991231"),
            Some(Value::Text("1999-12-31".into()))
        );
        assert_eq!(decode_date(b"        "), Some(Value::Null));
        assert_eq!(decode_date(b"00000000"), Some(Value::Null));
        assert_eq!(decode_date(b"19991340"), None);
    }
}
