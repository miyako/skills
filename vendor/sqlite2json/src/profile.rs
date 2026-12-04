//! Column profiles: what each column actually stores. SQLite types are
//! per value, not per column, so the declared type alone does not tell
//! which 4D field type fits; the profile does.

use crate::backend::Backend;
use crate::model::{Table, Value};
use crate::output::layout;
use serde_json::{Value as J, json};

#[derive(Default, Clone)]
struct Col {
    null: u64,
    integer: u64,
    real: u64,
    text: u64,
    blob: u64,
    invalid_text: u64,
    min_int: Option<i64>,
    max_int: Option<i64>,
    min_real: Option<f64>,
    max_real: Option<f64>,
    fractional: u64,
    max_text_chars: usize,
    max_text_bytes: usize,
    multiline: u64,
    max_blob: usize,
    text_dates: u64,
    text_datetimes: u64,
    text_times: u64,
    text_integers: u64,
    text_reals: u64,
    blob_formats: std::collections::BTreeMap<&'static str, u64>,
    beyond_2_53: u64,
}

fn digits(s: &[u8]) -> bool {
    !s.is_empty() && s.iter().all(|b| b.is_ascii_digit())
}

/// YYYY-MM-DD
fn is_date(s: &[u8]) -> bool {
    s.len() == 10
        && digits(&s[0..4])
        && s[4] == b'-'
        && digits(&s[5..7])
        && s[7] == b'-'
        && digits(&s[8..10])
}

/// HH:MM[:SS[.fff]]
fn is_time(s: &[u8]) -> bool {
    s.len() >= 5
        && digits(&s[0..2])
        && s[2] == b':'
        && digits(&s[3..5])
        && (s.len() == 5
            || (s.len() >= 8
                && s[5] == b':'
                && digits(&s[6..8])
                && (s.len() == 8 || (s[8] == b'.' && digits(&s[9..])))))
}

/// YYYY-MM-DD[ T]HH:MM[:SS[.fff]][Z|±HH:MM]
fn is_datetime(s: &[u8]) -> bool {
    if s.len() < 16 || !is_date(&s[..10]) || !(s[10] == b' ' || s[10] == b'T') {
        return false;
    }
    let mut rest = &s[11..];
    if rest.ends_with(b"Z") {
        rest = &rest[..rest.len() - 1];
    } else if rest.len() > 6
        && matches!(rest[rest.len() - 6], b'+' | b'-')
        && rest[rest.len() - 3] == b':'
    {
        rest = &rest[..rest.len() - 6];
    }
    is_time(rest)
}

impl Col {
    fn add(&mut self, v: &Value) {
        match v {
            Value::Null => self.null += 1,
            Value::Integer(i) => {
                self.integer += 1;
                self.min_int = Some(self.min_int.map_or(*i, |m| m.min(*i)));
                self.max_int = Some(self.max_int.map_or(*i, |m| m.max(*i)));
                if i.unsigned_abs() > (1u64 << 53) {
                    self.beyond_2_53 += 1;
                }
            }
            Value::Real(r) => {
                self.real += 1;
                self.min_real = Some(self.min_real.map_or(*r, |m| m.min(*r)));
                self.max_real = Some(self.max_real.map_or(*r, |m| m.max(*r)));
                if r.fract() != 0.0 {
                    self.fractional += 1;
                }
            }
            Value::Text(s) => {
                self.text += 1;
                self.max_text_chars = self.max_text_chars.max(s.chars().count());
                self.max_text_bytes = self.max_text_bytes.max(s.len());
                if s.contains('\n') {
                    self.multiline += 1;
                }
                let b = s.trim().as_bytes();
                if is_date(b) {
                    self.text_dates += 1;
                } else if is_datetime(b) {
                    self.text_datetimes += 1;
                } else if is_time(b) {
                    self.text_times += 1;
                } else if s.trim().parse::<i64>().is_ok() {
                    self.text_integers += 1;
                } else if !b.is_empty() && s.trim().parse::<f64>().is_ok_and(|f| f.is_finite()) {
                    self.text_reals += 1;
                }
            }
            Value::Invalid { raw, .. } => {
                self.text += 1;
                self.invalid_text += 1;
                self.max_text_bytes = self.max_text_bytes.max(raw.len());
            }
            Value::Blob(b) => {
                self.blob += 1;
                self.max_blob = self.max_blob.max(b.len());
                *self.blob_formats.entry(crate::text::sniff(b)).or_default() += 1;
            }
        }
    }

    fn storage(&self) -> &'static str {
        let kinds = [self.integer, self.real, self.text, self.blob]
            .iter()
            .filter(|&&n| n > 0)
            .count();
        match kinds {
            0 => "null",
            1 if self.integer > 0 => "integer",
            1 if self.real > 0 => "real",
            1 if self.text > 0 => "text",
            1 => "blob",
            2 if self.blob == 0 && self.text == 0 => "numeric",
            _ => "mixed",
        }
    }

    fn json(&self, name: &str, declared: Option<&str>, affinity: &str) -> J {
        let non_null = self.integer + self.real + self.text + self.blob;
        json!({
            "name": name,
            "declaredType": declared,
            "affinity": affinity,
            "storage": self.storage(),
            "counts": {
                "null": self.null, "integer": self.integer, "real": self.real,
                "text": self.text, "blob": self.blob,
            },
            "integer": (self.integer > 0).then(|| json!({
                "min": self.min_int, "max": self.max_int,
                "only0and1": self.min_int >= Some(0) && self.max_int <= Some(1),
                "fits32bit": self.min_int >= Some(i32::MIN as i64) && self.max_int <= Some(i32::MAX as i64),
                "beyond2pow53": self.beyond_2_53,
            })),
            "real": (self.real > 0).then(|| json!({
                "min": self.min_real, "max": self.max_real, "withFraction": self.fractional,
            })),
            "text": (self.text > 0).then(|| json!({
                "maxChars": self.max_text_chars,
                "maxBytes": self.max_text_bytes,
                "multiline": self.multiline,
                "invalidEncoding": self.invalid_text,
                "looksLike": {
                    "date": self.text_dates, "datetime": self.text_datetimes, "time": self.text_times,
                    "integer": self.text_integers, "real": self.text_reals,
                },
            })),
            "blob": (self.blob > 0).then(|| json!({
                "maxBytes": self.max_blob,
                "formats": self.blob_formats,
            })),
            "nullable": self.null > 0,
            "allNull": non_null == 0 && self.null > 0,
        })
    }
}

pub fn profile_table(
    b: &mut dyn Backend,
    t: &Table,
    limit: Option<u64>,
) -> Result<(J, Vec<String>), String> {
    b.readable(t)?;
    let lay = layout(t, b, false, None);
    let mut cols: Vec<Col> = vec![Col::default(); lay.names.len()];
    let stats = b.scan(t, limit, &mut |row| {
        if cols.len() < row.values.len() {
            cols.resize(row.values.len(), Col::default());
        }
        for (k, v) in row.values.iter().enumerate() {
            cols[k].add(v);
        }
        Ok(())
    })?;
    let mut out = Vec::new();
    for (k, c) in cols.iter().enumerate() {
        let (name, declared, aff) = match lay.cols.get(k).filter(|_| t.columns_known) {
            Some(&i) => (
                t.columns[i].name.clone(),
                t.columns[i].declared_type.clone(),
                t.columns[i].affinity(),
            ),
            None => (format!("c{k}"), None, "BLOB"),
        };
        out.push(c.json(&name, declared.as_deref(), aff));
    }
    let mut warnings = stats.text_warnings(&t.name);
    warnings.extend(stats.errors.iter().map(|e| format!("{}: {e}", t.name)));
    Ok((
        json!({
            "table": t.name,
            "rows": stats.rows,
            "sampled": stats.limited,
            "complete": stats.complete(),
            "columns": out,
        }),
        warnings,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes() {
        assert!(is_date(b"2024-01-31"));
        assert!(!is_date(b"2024-1-31"));
        assert!(is_datetime(b"2024-01-31 12:30:00"));
        assert!(is_datetime(b"2024-01-31T12:30:00.123Z"));
        assert!(is_datetime(b"2024-01-31T12:30+09:00"));
        assert!(!is_datetime(b"2024-01-31"));
        assert!(is_time(b"12:30"));
        assert!(is_time(b"12:30:59.5"));
        assert!(!is_time(b"12:3"));
    }
}
