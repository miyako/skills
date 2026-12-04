//! Serializing tables: info/schema JSON, row writers (JSON, NDJSON, CSV,
//! SQL), SQLite DDL and BLOB files.

use crate::bytes::hex;
use crate::error::{Diagnostic, Result, Severity, TpsError};
use crate::schema::{FieldType, TableDef};
use crate::sha256::sha256_hex;
use crate::tps::{TpsFile, blob_bytes, memo_text};
use crate::value::{self, Column, Value};
use serde_json::{Value as J, json};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Format {
    Json,
    Ndjson,
    Csv,
    Sql,
}

#[derive(Clone, Debug)]
pub enum Blobs {
    /// Size only: `{"bytes": N}` in JSON, empty in CSV, NULL in SQL.
    Omit,
    Hex,
    Base64,
    /// Write each value to `<dir>/<table>/<column>/<recno>.bin` and a
    /// `manifest.json` per table.
    Dir(PathBuf),
}

impl Blobs {
    pub fn parse(s: &str) -> Blobs {
        match s {
            "omit" => Blobs::Omit,
            "hex" => Blobs::Hex,
            "base64" => Blobs::Base64,
            dir => Blobs::Dir(PathBuf::from(dir)),
        }
    }
}

#[derive(Clone, Debug)]
pub struct RowOptions {
    pub blobs: Blobs,
    pub recno: bool,
    pub nested: bool,
    pub memos: bool,
    pub limit: Option<usize>,
    pub conv: Conversions,
}

/// LONG columns the user declared as Clarion standard dates/times
/// (upper-cased column names or labels).
#[derive(Clone, Debug, Default)]
pub struct Conversions {
    pub dates: Vec<String>,
    pub times: Vec<String>,
}

impl Conversions {
    pub fn new(dates: &[String], times: &[String]) -> Conversions {
        let up = |v: &[String]| v.iter().map(|s| s.trim().to_uppercase()).collect();
        Conversions {
            dates: up(dates),
            times: up(times),
        }
    }
    /// Some(true) for a time column, Some(false) for a date column.
    pub fn kind(&self, name: &str) -> Option<bool> {
        let n = name.to_uppercase();
        if self.times.contains(&n) {
            Some(true)
        } else if self.dates.contains(&n) {
            Some(false)
        } else {
            None
        }
    }
    fn apply(&self, name: &str, v: Value, warn: &mut Vec<String>) -> Value {
        match (self.kind(name), v) {
            (Some(t), v) => value::as_clarion(v, t, warn, name),
            (None, Value::Group(g)) => Value::Group(
                g.into_iter()
                    .map(|(k, x)| {
                        let x = self.apply(&k, x, warn);
                        (k, x)
                    })
                    .collect(),
            ),
            (None, Value::Array(a)) if a.iter().all(|x| matches!(x, Value::Group(_))) => {
                Value::Array(a.into_iter().map(|x| self.apply(name, x, warn)).collect())
            }
            (None, v) => v,
        }
    }
}

pub fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        s.push(if c.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    s
}

/// Makes a name safe as a single path component.
fn component(s: &str) -> String {
    let c: String = s
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "-_.".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    if c.is_empty() || c.starts_with('.') {
        format!("_{c}")
    } else {
        c
    }
}

/// A MEMO/BLOB column of the export.
#[derive(Clone, Debug)]
pub struct MemoColumn {
    pub memo: usize,
    pub name: String,
    /// BLOB, or MEMO with the BINARY attribute: exported as bytes.
    pub binary: bool,
    pub blob: bool,
}

/// The export layout of a table: value columns, then MEMO/BLOB columns.
pub struct Layout {
    pub cols: Vec<Column>,
    pub memos: Vec<MemoColumn>,
}

impl Layout {
    pub fn new(def: &TableDef) -> Layout {
        let cols = value::columns(def);
        let mut memos: Vec<MemoColumn> = Vec::new();
        for (i, m) in def.memos.iter().enumerate() {
            let mut name = m.label().to_string();
            if cols.iter().any(|c| c.name == name) || memos.iter().any(|c| c.name == name) {
                name = format!("{name}#memo{i}");
            }
            memos.push(MemoColumn {
                memo: i,
                name,
                binary: m.is_blob() || m.is_binary(),
                blob: m.is_blob(),
            });
        }
        Layout { cols, memos }
    }

    pub fn names(&self, o: &RowOptions, def: &TableDef) -> Vec<String> {
        let mut v = Vec::new();
        if o.recno {
            v.push("_recno".to_string());
        }
        if o.nested {
            v.extend(def.children(None).map(|f| f.label().to_string()));
        } else {
            v.extend(self.cols.iter().map(|c| c.name.clone()));
        }
        if o.memos {
            v.extend(self.memos.iter().map(|m| m.name.clone()));
        }
        v
    }
}

fn num(s: &str) -> J {
    serde_json::from_str::<J>(s).unwrap_or_else(|_| J::String(s.to_string()))
}

/// JSON for a field value. Raw bytes (unknown types) are hex strings.
pub fn value_json(v: &Value) -> J {
    match v {
        Value::Null => J::Null,
        Value::Number(s) => num(s),
        Value::Text(s) | Value::Date(s) | Value::Time(s) => J::String(s.clone()),
        Value::Bytes(b) => J::String(hex(b)),
        Value::Array(a) => J::Array(a.iter().map(value_json).collect()),
        Value::Group(g) => J::Object(g.iter().map(|(k, v)| (k.clone(), value_json(v))).collect()),
    }
}

/// A decoded row: (column name, value) pairs in layout order, as JSON.
pub struct RowOut {
    pub recno: u32,
    pub cells: Vec<(String, Cell)>,
}

pub enum Cell {
    Value(Value),
    /// MEMO text.
    Memo(Option<String>),
    /// BLOB / binary MEMO: bytes, or the file it was written to.
    Binary(Option<Vec<u8>>, Option<String>),
}

pub struct BlobSink {
    pub dir: PathBuf,
    pub manifest: Vec<J>,
}

/// Decodes one row; problems go to `diags`.
#[allow(clippy::too_many_arguments)]
pub fn decode_row(
    f: &mut TpsFile,
    ti: usize,
    layout: &Layout,
    o: &RowOptions,
    recno: u32,
    payload: &[u8],
    sink: &mut Option<BlobSink>,
    diags: &mut Vec<Diagnostic>,
) -> Result<RowOut> {
    let tname = f.table_name(&f.tables[ti]);
    let table_no = f.tables[ti].number;
    let def = f.tables[ti].def.clone().expect("defined table");
    let mut warn = Vec::new();
    if payload.len() != def.record_length {
        warn.push(format!(
            "record is {} bytes, the definition says {}",
            payload.len(),
            def.record_length
        ));
    }
    let mut cells: Vec<(String, Cell)> = Vec::new();
    if o.nested {
        for (k, v) in value::nested_values(&def, payload, &f.enc, &mut warn) {
            let v = o.conv.apply(&k, v, &mut warn);
            cells.push((k, Cell::Value(v)));
        }
    } else {
        for c in &layout.cols {
            let v = value::column_value(&def, c, payload, &f.enc, &mut warn);
            let v = if o.conv.kind(&c.name).is_some() {
                o.conv.apply(&c.name, v, &mut warn)
            } else {
                o.conv.apply(def.fields[c.field].label(), v, &mut warn)
            };
            cells.push((c.name.clone(), Cell::Value(v)));
        }
    }
    if o.memos {
        for m in &layout.memos {
            let raw = match f.memo_bytes(table_no, recno, m.memo as u8) {
                Ok(r) => r,
                Err(e) => {
                    warn.push(format!("{}: {}", m.name, e.msg));
                    None
                }
            };
            let cell = if !m.binary {
                Cell::Memo(raw.map(|b| memo_text(&b, &f.enc)))
            } else {
                let bytes = match raw {
                    Some(b) if m.blob => match blob_bytes(&b) {
                        Ok(x) => Some(x),
                        Err(e) => {
                            warn.push(format!("{}: {e}", m.name));
                            None
                        }
                    },
                    other => other,
                };
                let mut path = None;
                if let (Some(b), Some(s)) = (&bytes, sink.as_mut()) {
                    let d = s.dir.join(component(&tname)).join(component(&m.name));
                    std::fs::create_dir_all(&d).map_err(|e| {
                        TpsError::from(std::io::Error::new(
                            e.kind(),
                            format!("{}: {e}", d.display()),
                        ))
                    })?;
                    let p = d.join(format!("{recno}.bin"));
                    std::fs::write(&p, b).map_err(|e| {
                        TpsError::from(std::io::Error::new(
                            e.kind(),
                            format!("{}: {e}", p.display()),
                        ))
                    })?;
                    let rel = format!("{}/{}/{recno}.bin", component(&tname), component(&m.name));
                    s.manifest.push(json!({
                        "table": tname,
                        "record": recno,
                        "column": m.name,
                        "file": rel,
                        "bytes": b.len(),
                        "sha256": sha256_hex(b),
                    }));
                    path = Some(p.display().to_string());
                }
                Cell::Binary(bytes, path)
            };
            cells.push((m.name.clone(), cell));
        }
    }
    for w in warn {
        diags.push(
            Diagnostic::new(Severity::Warning, "value", w)
                .table(&tname)
                .record(recno),
        );
    }
    Ok(RowOut { recno, cells })
}

fn cell_json(c: &Cell, blobs: &Blobs) -> J {
    match c {
        Cell::Value(v) => value_json(v),
        Cell::Memo(m) => m.as_ref().map_or(J::Null, |s| J::String(s.clone())),
        Cell::Binary(None, _) => J::Null,
        Cell::Binary(Some(b), path) => match (blobs, path) {
            (_, Some(p)) => J::String(p.clone()),
            (Blobs::Hex, _) => J::String(hex(b)),
            (Blobs::Base64, _) => J::String(base64(b)),
            _ => json!({ "bytes": b.len() }),
        },
    }
}

pub fn row_json(r: &RowOut, o: &RowOptions) -> J {
    let mut m = serde_json::Map::new();
    if o.recno {
        m.insert("_recno".into(), json!(r.recno));
    }
    for (k, c) in &r.cells {
        m.insert(k.clone(), cell_json(c, &o.blobs));
    }
    J::Object(m)
}

fn csv_cell(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn csv_text(c: &Cell, blobs: &Blobs) -> String {
    match cell_json(c, blobs) {
        J::Null => String::new(),
        J::String(s) => s,
        J::Object(o) if o.contains_key("bytes") && matches!(c, Cell::Binary(..)) => String::new(),
        other => other.to_string(),
    }
}

pub fn sql_ident(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

fn sql_string(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

fn sql_value(c: &Cell, blobs: &Blobs) -> String {
    match c {
        Cell::Value(Value::Null) | Cell::Memo(None) | Cell::Binary(None, _) => "NULL".into(),
        Cell::Value(Value::Number(n)) => n.clone(),
        Cell::Value(Value::Bytes(b)) => format!("X'{}'", hex(b)),
        Cell::Value(Value::Text(s) | Value::Date(s) | Value::Time(s)) => sql_string(s),
        Cell::Value(v) => sql_string(&value_json(v).to_string()),
        Cell::Memo(Some(s)) => sql_string(s),
        Cell::Binary(Some(b), path) => match (blobs, path) {
            (_, Some(p)) => sql_string(p),
            (Blobs::Omit, _) => "NULL".into(),
            _ => format!("X'{}'", hex(b)),
        },
    }
}

/// Streams the rows of table `ti` to `out`. Returns the diagnostics raised.
pub fn write_rows(
    f: &mut TpsFile,
    ti: usize,
    format: Format,
    o: &RowOptions,
    out: &mut dyn Write,
) -> Result<Vec<Diagnostic>> {
    let def = f.tables[ti].def.clone().expect("defined table");
    let tname = f.table_name(&f.tables[ti]);
    let layout = Layout::new(&def);
    let names = layout.names(o, &def);
    let mut sink = match &o.blobs {
        Blobs::Dir(d) if o.memos && layout.memos.iter().any(|m| m.binary) => Some(BlobSink {
            dir: d.clone(),
            manifest: Vec::new(),
        }),
        _ => None,
    };
    let mut diags = Vec::new();
    for n in o.conv.dates.iter().chain(&o.conv.times) {
        let known = layout.cols.iter().any(|c| {
            c.name.eq_ignore_ascii_case(n) || def.fields[c.field].label().eq_ignore_ascii_case(n)
        });
        if !known {
            diags.push(
                Diagnostic::new(
                    Severity::Warning,
                    "conversion-column",
                    format!("--clarion-date/--clarion-time column {n} does not exist"),
                )
                .table(&tname),
            );
        }
    }
    let io = |e: std::io::Error| TpsError::from(e);
    match format {
        Format::Json => write!(out, "[").map_err(io)?,
        Format::Csv => writeln!(
            out,
            "{}",
            names
                .iter()
                .map(|n| csv_cell(n))
                .collect::<Vec<_>>()
                .join(",")
        )
        .map_err(io)?,
        _ => {}
    }
    let mut n = 0usize;
    let limit = o.limit.unwrap_or(usize::MAX);
    if limit > 0 {
        f.rows(ti, |f, recno, payload| {
            let row = decode_row(f, ti, &layout, o, recno, payload, &mut sink, &mut diags)?;
            match format {
                Format::Json => {
                    write!(
                        out,
                        "{}\n{}",
                        if n == 0 { "" } else { "," },
                        row_json(&row, o)
                    )
                    .map_err(io)?;
                }
                Format::Ndjson => writeln!(out, "{}", row_json(&row, o)).map_err(io)?,
                Format::Csv => {
                    let mut cells = Vec::new();
                    if o.recno {
                        cells.push(row.recno.to_string());
                    }
                    cells.extend(
                        row.cells
                            .iter()
                            .map(|(_, c)| csv_cell(&csv_text(c, &o.blobs))),
                    );
                    writeln!(out, "{}", cells.join(",")).map_err(io)?;
                }
                Format::Sql => {
                    let mut vals = Vec::new();
                    if o.recno {
                        vals.push(row.recno.to_string());
                    }
                    vals.extend(row.cells.iter().map(|(_, c)| sql_value(c, &o.blobs)));
                    writeln!(
                        out,
                        "INSERT INTO {} ({}) VALUES ({});",
                        sql_ident(&tname),
                        names
                            .iter()
                            .map(|c| sql_ident(c))
                            .collect::<Vec<_>>()
                            .join(", "),
                        vals.join(", ")
                    )
                    .map_err(io)?;
                }
            }
            n += 1;
            Ok(n < limit)
        })?;
    }
    if format == Format::Json {
        write!(out, "{}]", if n == 0 { "" } else { "\n" }).map_err(io)?;
    }
    if let Some(s) = sink {
        let d = s.dir.join(component(&tname));
        std::fs::create_dir_all(&d).map_err(io)?;
        let p = d.join("manifest.json");
        let body = serde_json::to_string_pretty(&J::Array(s.manifest)).unwrap_or_default();
        std::fs::write(&p, body + "\n").map_err(io)?;
    }
    Ok(diags)
}

fn type_json(def: &TableDef, i: usize) -> J {
    let f = &def.fields[i];
    let mut m = serde_json::Map::new();
    m.insert("index".into(), json!(f.index));
    m.insert("name".into(), json!(f.name));
    m.insert("label".into(), json!(f.label()));
    m.insert("prefix".into(), json!(f.prefix()));
    m.insert("type".into(), json!(f.ftype.name()));
    m.insert("typeCode".into(), json!(format!("0x{:02X}", f.type_code)));
    m.insert("offset".into(), json!(f.offset));
    m.insert("length".into(), json!(f.length));
    m.insert(
        "dim".into(),
        if f.count() > 1 {
            json!(f.count())
        } else {
            J::Null
        },
    );
    if f.ftype.is_decimal() {
        // Clarion DECIMAL(digits, places): the digit capacity follows from
        // the length (one nibble is the sign).
        m.insert(
            "digits".into(),
            json!((f.element_length() * 2).saturating_sub(1)),
        );
        m.insert("places".into(), json!(f.places));
        m.insert("storedDigits".into(), json!(f.digits));
    }
    if f.ftype.is_text() {
        m.insert("stringLength".into(), json!(f.string_length));
        m.insert("picture".into(), json!(f.picture));
    }
    m.insert(
        "group".into(),
        f.parent.map_or(J::Null, |g| json!(def.fields[g].label())),
    );
    m.insert("flags".into(), json!(format!("0x{:04X}", f.flags)));
    if f.ftype.unverified() {
        m.insert("unverified".into(), json!(true));
    }
    J::Object(m)
}

/// Key flags: 0x01 DUP, 0x02 OPT, 0x04 NOCASE, 0x10 PRIMARY (as read by
/// TpsParser; consistent with the sample files).
pub fn key_json(f: &TpsFile, ti: usize, k: usize, layout: &Layout) -> J {
    let t = &f.tables[ti];
    let def = t.def.as_ref().expect("defined");
    let key = &def.keys[k];
    let col = |fi: usize| {
        layout
            .cols
            .iter()
            .find(|c| c.field == fi)
            .map(|c| c.name.clone())
    };
    json!({
        "index": k,
        "name": key.name,
        "label": key.label(),
        "unique": key.flags & 0x01 == 0,
        "optional": key.flags & 0x02 != 0,
        "nocase": key.flags & 0x04 != 0,
        "primary": key.flags & 0x10 != 0,
        "flags": format!("0x{:02X}", key.flags),
        "external": if key.external.is_empty() { J::Null } else { json!(key.external) },
        "fields": key.parts.iter().map(|p| json!({
            "field": def.fields[p.field].name,
            "column": col(p.field),
            "descending": p.flags & 0x01 != 0,
            "flags": format!("0x{:04X}", p.flags),
        })).collect::<Vec<_>>(),
        "entries": t.key_entries.get(&(k as u8)).copied().unwrap_or(0),
    })
}

pub fn schema_json(f: &TpsFile, ti: usize) -> J {
    let t = &f.tables[ti];
    let def = t.def.as_ref().expect("defined");
    let layout = Layout::new(def);
    let fields: Vec<J> = (0..def.fields.len())
        .map(|i| {
            let mut j = type_json(def, i);
            let col = layout.cols.iter().find(|c| c.field == i);
            if let Some(o) = j.as_object_mut() {
                o.insert("column".into(), col.map_or(J::Null, |c| json!(c.name)));
            }
            j
        })
        .collect();
    let memos: Vec<J> = def
        .memos
        .iter()
        .enumerate()
        .map(|(i, m)| {
            json!({
                "index": i,
                "name": m.name,
                "label": m.label(),
                "column": layout.memos[i].name,
                "type": if m.is_blob() { "BLOB" } else { "MEMO" },
                "binary": m.is_binary(),
                "length": m.length,
                "external": if m.external.is_empty() { J::Null } else { json!(m.external) },
                "flags": format!("0x{:04X}", m.flags),
            })
        })
        .collect();
    let keys: Vec<J> = (0..def.keys.len())
        .map(|k| key_json(f, ti, k, &layout))
        .collect();
    json!({
        "table": f.table_name(t),
        "storedName": t.stored_name,
        "number": t.number,
        "driverVersion": def.driver_version,
        "recordLength": def.record_length,
        "rows": t.rows,
        "fields": fields,
        "memos": memos,
        "keys": keys,
    })
}

pub fn info_json(f: &TpsFile) -> J {
    let h = &f.src.header;
    let tables: Vec<J> = f
        .tables
        .iter()
        .map(|t| {
            let d = t.def.as_ref();
            json!({
                "name": f.table_name(t),
                "storedName": t.stored_name,
                "number": t.number,
                "rows": t.rows,
                "fields": d.map(|d| d.fields.len()),
                "memos": d.map(|d| d.memos.len()),
                "keys": d.map(|d| d.keys.iter().enumerate().map(|(k, x)| json!({
                    "name": x.name,
                    "entries": t.key_entries.get(&(k as u8)).copied().unwrap_or(0),
                })).collect::<Vec<_>>()),
                "memoBlocks": t.memo_blocks,
                "recordLength": d.map(|d| d.record_length),
                "definitionError": t.def_error,
            })
        })
        .collect();
    json!({
        "file": f.path.display().to_string(),
        "size": f.src.len,
        "format": "TopSpeed",
        "encrypted": f.src.encrypted,
        "encoding": f.enc.name,
        "recovery": f.recovery,
        "header": {
            "headerSize": h.header_size,
            "reserved": h.reserved,
            "fileLength1": h.file_length1,
            "fileLength2": h.file_length2,
            "lastRecordNumber": h.last_record,
            "changeCounter": h.changes,
            "rootPage": h.root,
            "pageRanges": h.ranges(f.src.len).len(),
        },
        "tree": {
            "depth": f.stats.depth,
            "branchPages": f.stats.branch_pages,
            "leafPages": f.stats.leaf_pages,
            "compressedPages": f.stats.compressed_pages,
            "records": f.stats.records,
        },
        "rowsCounted": "rows are counted by enumerating data records, not taken from a stored counter",
        "tables": tables,
        "warnings": f.diags.iter().map(|d| d.to_json()).collect::<Vec<_>>(),
    })
}

/// SQLite type for a field.
fn sqlite_type(def: &TableDef, i: usize) -> String {
    let f = &def.fields[i];
    if f.count() > 1 {
        return "TEXT".into(); // JSON array
    }
    match f.ftype {
        FieldType::Byte
        | FieldType::Short
        | FieldType::UShort
        | FieldType::Long
        | FieldType::ULong => "INTEGER".into(),
        FieldType::SReal | FieldType::Real | FieldType::BFloat4 | FieldType::BFloat8 => {
            "REAL".into()
        }
        FieldType::Decimal | FieldType::PDecimal => {
            format!(
                "DECIMAL({},{})",
                (f.element_length() * 2).saturating_sub(1),
                f.places
            )
        }
        FieldType::Date => "DATE".into(),
        FieldType::Time => "TIME".into(),
        FieldType::String | FieldType::CString | FieldType::PString | FieldType::Picture => {
            "TEXT".into()
        }
        FieldType::Group | FieldType::Unknown => "BLOB".into(),
    }
}

pub fn sqlite_ddl(f: &TpsFile, ti: usize, recno: bool, conv: &Conversions) -> String {
    let t = &f.tables[ti];
    let def = t.def.as_ref().expect("defined");
    let layout = Layout::new(def);
    let name = f.table_name(t);
    let mut cols = Vec::new();
    if recno {
        cols.push(format!("  {} INTEGER PRIMARY KEY", sql_ident("_recno")));
    }
    for c in &layout.cols {
        let label = def.fields[c.field].label();
        let ty = match conv.kind(&c.name).or_else(|| conv.kind(label)) {
            _ if !c.dims.is_empty() || def.fields[c.field].count() > 1 => "TEXT".into(),
            Some(true) => "TIME".into(),
            Some(false) => "DATE".into(),
            None => sqlite_type(def, c.field),
        };
        cols.push(format!("  {} {ty}", sql_ident(&c.name)));
    }
    for m in &layout.memos {
        cols.push(format!(
            "  {} {}",
            sql_ident(&m.name),
            if m.binary { "BLOB" } else { "TEXT" }
        ));
    }
    let mut s = format!(
        "CREATE TABLE {} (\n{}\n);\n",
        sql_ident(&name),
        cols.join(",\n")
    );
    for key in &def.keys {
        let parts: Vec<String> = key
            .parts
            .iter()
            .filter_map(|p| {
                let c = layout.cols.iter().find(|c| c.field == p.field)?;
                let mut s = sql_ident(&c.name);
                if key.flags & 0x04 != 0 && def.fields[p.field].ftype.is_text() {
                    s.push_str(" COLLATE NOCASE");
                }
                if p.flags & 0x01 != 0 {
                    s.push_str(" DESC");
                }
                Some(s)
            })
            .collect();
        if parts.is_empty() {
            continue;
        }
        let iname = format!("{name}_{}", key.label());
        let (dup, opt, primary) = (
            key.flags & 0x01 != 0,
            key.flags & 0x02 != 0,
            key.flags & 0x10 != 0,
        );
        if primary {
            s.push_str(&format!("-- {} is the PRIMARY key\n", key.name));
        }
        // A unique OPT key leaves blank values out of the index, so several
        // rows may hold the same blank value: not UNIQUE in SQL terms.
        let unique = !dup && (primary || !opt);
        if !dup && !unique {
            s.push_str(&format!(
                "-- {} is unique for non-blank values (OPT)\n",
                key.name
            ));
        }
        s.push_str(&format!(
            "CREATE {}INDEX {} ON {} ({});\n",
            if unique { "UNIQUE " } else { "" },
            sql_ident(&iname),
            sql_ident(&name),
            parts.join(", ")
        ));
    }
    s
}

/// Writes warnings to stderr, at most `cap` lines.
pub fn report(prog: &str, file: &Path, diags: &[Diagnostic], cap: usize) {
    for d in diags.iter().take(cap) {
        eprintln!("{prog}: warning: {}: {}", file.display(), d.line());
    }
    if diags.len() > cap {
        eprintln!(
            "{prog}: warning: {}: {} more warnings not shown",
            file.display(),
            diags.len() - cap
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b64() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn components() {
        assert_eq!(component("../x"), "_.._x");
        assert_eq!(component("a b/c"), "a_b_c");
        assert_eq!(component(""), "_");
    }

    #[test]
    fn csv_and_sql() {
        assert_eq!(csv_cell("a,b"), "\"a,b\"");
        assert_eq!(csv_cell("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(sql_string("it's"), "'it''s'");
        assert_eq!(sql_ident("a\"b"), "\"a\"\"b\"");
        assert_eq!(num("12.50").to_string(), "12.50");
    }
}
