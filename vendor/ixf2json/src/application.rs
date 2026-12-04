//! A (application) records: IXFAPPID (12 bytes) then application data.
//!
//! Every A record is kept (identifier, offset, raw data). Records written
//! by Db2 have an identifier starting with `DB2` (normally `DB2    02.00`)
//! and a one-character subtype after it. Only the index subtype (`I`) is
//! decoded: Db2 writes one per index of the exported table, so the port
//! can recreate them. Its layout:
//!
//! IXFAITYP 1 (`I`), IXFADATE 8, IXFATIME 6, IXFANDXL 2, IXFANDXN 256
//! (index name), IXFANCL 2, IXFANDXC 256 (index schema), IXFATABL 2,
//! IXFATABN 256 (table name), IXFATCL 2, IXFATABC 256 (table schema),
//! IXFAUNIQ 1 (`U` unique, `D` duplicates allowed, `P` primary key),
//! IXFACCNT 2 (column count), IXFAREVS 1 (reverse scans), IXFAIDXT 1
//! (index type), IXFAPCTF 2 (PCTFREE), IXFAPCTU 2 (MINPCTUSED),
//! IXFAEXTI 1 (reserved), IXFACNML 6 (length of the column list),
//! IXFACOLN (column list, `+COL1-COL2`: `+` ascending, `-` descending).
//!
//! The layout has not been checked against a real Db2 export here, so it
//! is only trusted when the record is self-consistent: every length field
//! numeric and in range, the column list exactly filling its declared
//! length and starting with `+` or `-`, and its column count matching
//! IXFACCNT. Otherwise the record is reported with its raw data only.

use crate::encoding::TextEncoding;
use crate::ixf::trim_raw;
use crate::record::{Fields, Record, parse_decimal};
use crate::value::hex;
use serde_json::{Value as J, json};

pub struct AppRecord {
    pub offset: u64,
    pub app_id: String,
    pub subtype: Option<char>,
    pub index: Option<J>,
    pub data: Vec<u8>,
}

impl AppRecord {
    pub fn is_db2(&self) -> bool {
        self.app_id.starts_with("DB2")
    }

    pub fn subtype_name(&self) -> Option<&'static str> {
        if !self.is_db2() {
            return None;
        }
        match self.subtype? {
            'I' => Some("index"),
            _ => None,
        }
    }

    pub fn json(&self, with_raw: bool) -> J {
        let mut m = serde_json::Map::new();
        m.insert("offset".into(), json!(self.offset));
        m.insert("applicationId".into(), json!(self.app_id));
        m.insert("subtype".into(), json!(self.subtype.map(|c| c.to_string())));
        m.insert("subtypeName".into(), json!(self.subtype_name()));
        m.insert("bytes".into(), json!(self.data.len()));
        if let Some(i) = &self.index {
            m.insert("index".into(), i.clone());
        }
        if with_raw {
            m.insert("raw".into(), json!(hex(&self.data)));
        }
        J::Object(m)
    }
}

fn text(b: &[u8], enc: Option<&TextEncoding>) -> String {
    let b = trim_raw(b);
    match enc {
        Some(e) => e.decode(b).0,
        None => String::from_utf8_lossy(b).into_owned(),
    }
}

/// A length-prefixed name: `lw` digits of length, then a `width` area.
fn name(f: &mut Fields, lw: usize, width: usize, enc: Option<&TextEncoding>) -> Option<String> {
    let n = parse_decimal(f.take(lw)?)? as usize;
    let area = f.take(width)?;
    if n > width {
        return None;
    }
    Some(text(&area[..n], enc))
}

fn index(data: &[u8], enc: Option<&TextEncoding>) -> Option<J> {
    let mut f = Fields::new(data);
    if f.take(1)? != b"I" {
        return None;
    }
    let date = text(f.take(8)?, None);
    let time = text(f.take(6)?, None);
    let index_name = name(&mut f, 2, 256, enc)?;
    let index_schema = name(&mut f, 2, 256, enc)?;
    let table = name(&mut f, 2, 256, enc)?;
    let table_schema = name(&mut f, 2, 256, enc)?;
    let uniq = *f.take(1)?.first()? as char;
    let count = parse_decimal(f.take(2)?)? as usize;
    let reverse = *f.take(1)?.first()? as char;
    let itype = *f.take(1)?.first()? as char;
    let pctfree = parse_decimal(f.take(2)?);
    let minpctused = parse_decimal(f.take(2)?);
    let _reserved = f.take(1)?;
    let cnml = parse_decimal(f.take(6)?)? as usize;
    let rest = f.rest();
    if cnml == 0 || cnml > rest.len() || !trim_raw(&rest[cnml..]).is_empty() {
        return None;
    }
    let list = text(&rest[..cnml], enc);
    if !list.starts_with(['+', '-']) {
        return None;
    }
    let mut cols = Vec::new();
    let mut cur = String::new();
    let mut dir = ' ';
    for ch in list.chars() {
        if ch == '+' || ch == '-' {
            if dir != ' ' {
                cols.push((std::mem::take(&mut cur), dir));
            }
            dir = ch;
        } else {
            cur.push(ch);
        }
    }
    cols.push((cur, dir));
    if cols.len() != count || cols.iter().any(|(n, _)| n.is_empty()) {
        return None;
    }
    if !matches!(uniq, 'U' | 'D' | 'P') {
        return None;
    }
    Some(json!({
        "name": index_name,
        "schema": index_schema,
        "table": table,
        "tableSchema": table_schema,
        "unique": uniq != 'D',
        "primaryKey": uniq == 'P',
        "uniqueRule": uniq.to_string(),
        "columns": cols.iter().map(|(n, d)| json!({
            "name": n,
            "order": if *d == '-' { "DESC" } else { "ASC" },
        })).collect::<Vec<_>>(),
        "columnList": list,
        "reverseScans": reverse.to_string(),
        "indexType": itype.to_string(),
        "pctFree": pctfree,
        "minPctUsed": minpctused,
        "created": format!("{date} {time}").trim().to_string(),
    }))
}

pub fn parse(rec: &Record, enc: Option<&TextEncoding>, warnings: &mut Vec<String>) -> AppRecord {
    let mut f = Fields::new(&rec.body);
    let app_id = f.take(12).map(|b| text(b, None)).unwrap_or_default();
    let data = f.rest().to_vec();
    let db2 = app_id.starts_with("DB2");
    let subtype = if db2 {
        data.first()
            .filter(|c| c.is_ascii_alphabetic())
            .map(|&c| c as char)
    } else {
        None
    };
    let index = if subtype == Some('I') {
        let i = index(&data, enc);
        if i.is_none() {
            warnings.push(format!(
                "Db2 index record at offset {} does not have the expected layout; kept as raw data",
                rec.offset
            ));
        }
        i
    } else {
        None
    };
    AppRecord {
        offset: rec.offset,
        app_id,
        subtype,
        index,
        data,
    }
}
