//! Serializing: schema JSON, info JSON, row writers (JSON, NDJSON, CSV,
//! SQL) and SQLite DDL.

use crate::ixf::{Ixf, Row};
use crate::types::Kind;
use crate::value::{Value, hex, sniff};
use serde_json::{Value as J, json};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub enum Blobs {
    /// Size (and reference) only.
    Omit,
    Hex,
    Base64,
    /// Write each value to `<dir>/<table>/<column>/<recno>.<ext>`.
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

#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
pub enum BinaryText {
    Hex,
    Base64,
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

/// Makes a name safe as a single path component (database values and
/// column names never reach the file system unfiltered).
pub fn component(s: &str) -> String {
    let c: String = s
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "-_".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    if c.is_empty() || c == "-" {
        "_".into()
    } else {
        c
    }
}

fn rel_path(table: &str, column: &str, recno: usize, ext: &str) -> PathBuf {
    Path::new(&component(table))
        .join(component(column))
        .join(format!("{recno:06}.{ext}"))
}

fn slash(p: &Path) -> String {
    p.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

fn write_file(dir: &Path, rel: &Path, b: &[u8]) -> Result<String, String> {
    let p = dir.join(rel);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(&p, b).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(slash(rel))
}

pub struct RowOptions {
    pub blobs: Blobs,
    pub binary: BinaryText,
    pub recno: bool,
    pub location: bool,
    pub limit: Option<usize>,
    pub delimiter: char,
    pub null: String,
    pub header: bool,
}

/// Renders a binary value, writing it under `--blobs DIR` when asked.
fn binary_json(
    t: &Ixf,
    column: &str,
    row: &Row,
    bytes: &[u8],
    lob: bool,
    o: &RowOptions,
) -> Result<J, String> {
    let mut m = serde_json::Map::new();
    m.insert("bytes".into(), json!(bytes.len()));
    let ext = sniff(bytes);
    if !lob {
        m.insert(
            match o.binary {
                BinaryText::Hex => "hex",
                BinaryText::Base64 => "base64",
            }
            .into(),
            json!(match o.binary {
                BinaryText::Hex => hex(bytes),
                BinaryText::Base64 => base64(bytes),
            }),
        );
        return Ok(J::Object(m));
    }
    if ext != "bin" {
        m.insert("format".into(), json!(ext));
    }
    match &o.blobs {
        Blobs::Omit => {}
        Blobs::Hex => {
            m.insert("hex".into(), json!(hex(bytes)));
        }
        Blobs::Base64 => {
            m.insert("base64".into(), json!(base64(bytes)));
        }
        Blobs::Dir(d) => {
            let rel = rel_path(&t.name(), column, row.recno, ext);
            m.insert("path".into(), json!(write_file(d, &rel, bytes)?));
        }
    }
    Ok(J::Object(m))
}

/// A BLOB stored in an external LOB file (LLS reference that was checked
/// when the row was decoded): read or copied according to `--blobs`.
fn external_blob(t: &mut Ixf, column: &str, row: &Row, r: &J, o: &RowOptions) -> J {
    let mut m = r.as_object().cloned().unwrap_or_default();
    if m.contains_key("problem") || !t.opts.resolve {
        return J::Object(m);
    }
    let file = m
        .get("file")
        .and_then(J::as_str)
        .unwrap_or_default()
        .to_string();
    let offset = m.get("offset").and_then(J::as_u64).unwrap_or(0);
    let length = m.get("length").and_then(J::as_u64);
    m.insert("bytes".into(), json!(length));
    let res: Result<(), String> = (|| {
        match &o.blobs {
            Blobs::Omit => {}
            Blobs::Hex | Blobs::Base64 => {
                let b = t.resolver.read(&file, offset, length)?;
                if let Some(e) = Some(sniff(&b)).filter(|e| *e != "bin") {
                    m.insert("format".into(), json!(e));
                }
                let (k, v) = match o.blobs {
                    Blobs::Hex => ("hex", hex(&b)),
                    _ => ("base64", base64(&b)),
                };
                m.insert(k.into(), json!(v));
            }
            Blobs::Dir(d) => {
                // Copied without holding the LOB in memory; the extension
                // is chosen after looking at the first bytes.
                let tmp = rel_path(&t.name(), column, row.recno, "part");
                let dest = d.join(&tmp);
                let (head, _) = t.resolver.copy(&file, offset, length, &dest)?;
                let ext = sniff(&head);
                let rel = rel_path(&t.name(), column, row.recno, ext);
                std::fs::rename(&dest, d.join(&rel)).map_err(|e| e.to_string())?;
                if ext != "bin" {
                    m.insert("format".into(), json!(ext));
                }
                m.insert("path".into(), json!(slash(&rel)));
            }
        }
        Ok(())
    })();
    if let Err(e) = res {
        t.stats.lob_errors += 1;
        m.insert("problem".into(), json!(e));
    }
    J::Object(m)
}

pub fn value_json(t: &mut Ixf, i: usize, row: &Row, o: &RowOptions) -> Result<J, String> {
    let (name, kind) = (t.columns[i].name.clone(), t.columns[i].kind);
    Ok(match &row.values[i] {
        Value::Null => J::Null,
        Value::Text(s) => J::String(s.clone()),
        Value::Number(n) => serde_json::from_str::<J>(n).unwrap_or_else(|_| J::String(n.clone())),
        Value::Special(s) => J::String((*s).to_string()),
        Value::Binary { bytes, lob } => binary_json(t, &name, row, bytes, *lob, o)?,
        Value::Reference(r) if kind == Kind::BlobLocation && r.get("lls").is_some() => {
            external_blob(t, &name, row, r, o)
        }
        Value::Reference(r) => r.clone(),
        Value::Unsupported { code, raw } => json!({ "unsupported": code, "raw": raw }),
        Value::Invalid { reason, raw, text } => match text {
            Some(s) => json!({ "invalid": reason, "text": s, "raw": raw }),
            None => json!({ "invalid": reason, "raw": raw }),
        },
    })
}

fn meta(o: &RowOptions) -> Vec<&'static str> {
    let mut v = Vec::new();
    if o.recno {
        v.push("_recno");
    }
    if o.location {
        v.push("_offset");
    }
    v
}

fn meta_value(c: &str, row: &Row) -> J {
    match c {
        "_recno" => json!(row.recno),
        _ => json!(row.offset),
    }
}

pub fn row_json(t: &mut Ixf, row: &Row, o: &RowOptions) -> Result<J, String> {
    let mut m = serde_json::Map::new();
    for c in meta(o) {
        m.insert(c.into(), meta_value(c, row));
    }
    if !row.complete {
        m.insert("_incomplete".into(), J::Bool(true));
    }
    for i in 0..t.columns.len() {
        let v = value_json(t, i, row, o)?;
        m.insert(t.columns[i].name.clone(), v);
    }
    Ok(J::Object(m))
}

fn csv_cell(s: &str, delim: char) -> String {
    if s.contains([delim, '"', '\n', '\r']) || s.starts_with(' ') || s.ends_with(' ') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn sql_ident(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

fn sql_string(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
pub enum Format {
    Json,
    #[value(alias = "jsonl")]
    Ndjson,
    Csv,
    Sql,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Format::Json => "json",
            Format::Ndjson => "jsonl",
            Format::Csv => "csv",
            Format::Sql => "sql",
        }
    }
}

/// A JSON value as a CSV cell / SQL literal (objects become their JSON
/// text, so nothing is silently dropped).
fn flat(j: &J) -> Option<String> {
    match j {
        J::Null => None,
        J::String(s) => Some(s.clone()),
        J::Bool(b) => Some(b.to_string()),
        J::Number(n) => Some(n.to_string()),
        other => Some(other.to_string()),
    }
}

/// Streams every row of `t` to `out` in `format`.
pub fn write_rows(
    t: &mut Ixf,
    format: Format,
    o: &RowOptions,
    out: &mut dyn Write,
) -> Result<(), String> {
    let io = |e: std::io::Error| e.to_string();
    let metas = meta(o);
    let d = o.delimiter;
    let mut count = 0usize;
    match format {
        Format::Json => out.write_all(b"[").map_err(io)?,
        Format::Csv if o.header => {
            let mut cols: Vec<String> = metas.iter().map(|c| c.to_string()).collect();
            cols.extend(t.columns.iter().map(|c| c.name.clone()));
            let line: Vec<String> = cols.iter().map(|c| csv_cell(c, d)).collect();
            write!(out, "{}\r\n", line.join(&d.to_string())).map_err(io)?;
        }
        _ => {}
    }
    let name = t.name();
    let limit = o.limit;
    let mut omitted = false;
    t.for_each_row(true, |t, row| {
        if limit.is_some_and(|l| count >= l) {
            return Ok(false);
        }
        match format {
            Format::Json | Format::Ndjson => {
                let j = row_json(t, &row, o)?;
                let s = serde_json::to_string(&j).map_err(|e| e.to_string())?;
                if format == Format::Json {
                    write!(out, "{}\n{s}", if count == 0 { "" } else { "," }).map_err(io)?;
                } else {
                    writeln!(out, "{s}").map_err(io)?;
                }
            }
            Format::Csv => {
                let mut cells: Vec<String> = metas
                    .iter()
                    .map(|c| meta_value(c, &row).to_string())
                    .collect();
                for i in 0..t.columns.len() {
                    let cell = match &row.values[i] {
                        Value::Null => o.null.clone(),
                        Value::Text(s) => csv_cell(s, d),
                        Value::Number(n) => n.clone(),
                        Value::Special(s) => s.to_string(),
                        Value::Binary { bytes, lob: false } => match o.binary {
                            BinaryText::Hex => hex(bytes),
                            BinaryText::Base64 => base64(bytes),
                        },
                        Value::Invalid { text: Some(s), .. } => csv_cell(s, d),
                        Value::Invalid { .. } => o.null.clone(),
                        _ => {
                            let j = value_json(t, i, &row, o)?;
                            if matches!(o.blobs, Blobs::Omit) && t.columns[i].kind.is_lob() {
                                omitted = true;
                            }
                            match j.get("path").filter(|_| matches!(o.blobs, Blobs::Dir(_))) {
                                Some(p) => csv_cell(&flat(p).unwrap_or_default(), d),
                                None => match (j.get("hex"), j.get("base64")) {
                                    (Some(h), _) | (None, Some(h)) => flat(h).unwrap_or_default(),
                                    _ => csv_cell(&flat(&j).unwrap_or_default(), d),
                                },
                            }
                        }
                    };
                    cells.push(cell);
                }
                write!(out, "{}\r\n", cells.join(&d.to_string())).map_err(io)?;
            }
            Format::Sql => {
                let mut cols: Vec<String> = metas.iter().map(|c| sql_ident(c)).collect();
                let mut vals: Vec<String> = metas
                    .iter()
                    .map(|c| meta_value(c, &row).to_string())
                    .collect();
                for i in 0..t.columns.len() {
                    cols.push(sql_ident(&t.columns[i].name));
                    vals.push(match &row.values[i] {
                        Value::Null | Value::Unsupported { .. } => "NULL".into(),
                        Value::Invalid { text: Some(s), .. } => sql_string(s),
                        Value::Invalid { .. } => "NULL".into(),
                        Value::Text(s) => sql_string(s),
                        Value::Number(n) => n.clone(),
                        Value::Special("Infinity") => "9e999".into(),
                        Value::Special("-Infinity") => "-9e999".into(),
                        Value::Special(_) => "NULL".into(),
                        Value::Binary { bytes, lob } => {
                            if *lob && matches!(o.blobs, Blobs::Omit) {
                                omitted = true;
                                "NULL".into()
                            } else {
                                format!("X'{}'", hex(bytes))
                            }
                        }
                        Value::Reference(_) => {
                            let j = value_json(t, i, &row, o)?;
                            match j.get("hex") {
                                Some(h) => format!("X'{}'", flat(h).unwrap_or_default()),
                                None => {
                                    if t.columns[i].kind.is_lob() {
                                        omitted = true;
                                    }
                                    "NULL".into()
                                }
                            }
                        }
                    });
                }
                writeln!(
                    out,
                    "INSERT INTO {} ({}) VALUES ({});",
                    sql_ident(&name),
                    cols.join(", "),
                    vals.join(", ")
                )
                .map_err(io)?;
            }
        }
        count += 1;
        Ok(true)
    })?;
    if format == Format::Json {
        out.write_all(if count == 0 { b"]\n" } else { b"\n]\n" })
            .map_err(io)?;
    }
    if omitted {
        t.warnings.push(
            "BLOB content was left out (CSV/SQL); pass --blobs hex|base64|DIR to include it".into(),
        );
    }
    Ok(())
}

pub fn column_json(t: &Ixf, i: usize) -> J {
    let c = &t.columns[i];
    let mut m = serde_json::Map::new();
    m.insert("name".into(), json!(c.name));
    m.insert("type".into(), json!(c.sql_type()));
    m.insert("typeName".into(), json!(c.kind.sql_name()));
    m.insert("ixfTypeCode".into(), json!(c.type_code));
    if c.type_code.is_none() {
        m.insert("ixfTypeRaw".into(), json!(c.type_raw));
    }
    m.insert("length".into(), json!(c.length()));
    if let Some((p, s)) = c.precision_scale().filter(|_| c.kind == Kind::Decimal) {
        m.insert("precision".into(), json!(p));
        m.insert("scale".into(), json!(s));
    }
    if c.kind.is_lob() {
        m.insert("lobLength".into(), json!(c.lob_length));
        m.insert(
            "storage".into(),
            json!(if c.kind.is_location() {
                "external (LLS)"
            } else {
                "inline"
            }),
        );
    }
    if c.kind == Kind::Xml {
        m.insert("storage".into(), json!("external (XDS)"));
    }
    m.insert("nullable".into(), json!(c.nullable.map(|n| n == 'Y')));
    m.insert("hasDefault".into(), json!(c.has_default.map(|n| n == 'Y')));
    if c.default_value.is_some() {
        m.insert("default".into(), json!(c.default_value));
    }
    m.insert(
        "keyPosition".into(),
        json!(c.key_position.filter(|&p| p > 0)),
    );
    let enc = if c.kind.is_graphic() {
        c.graphic_enc.as_ref().map(|e| Some(e.name.clone()))
    } else if c.kind.is_character() {
        c.char_enc
            .as_ref()
            .map(|e| e.as_ref().map(|e| e.name.clone()))
    } else {
        Ok(None)
    };
    m.insert(
        "codePage".into(),
        json!({
            "sbcs": c.sbcp,
            "dbcs": c.dbcp,
            "encoding": enc.as_ref().ok().cloned().flatten(),
            "problem": enc.err(),
        }),
    );
    if c.is_bit_data() {
        m.insert("forBitData".into(), json!(true));
    }
    if let Some(order) = t.float_order_of(c) {
        m.insert("byteOrder".into(), json!(order));
    }
    m.insert("dataRecord".into(), json!(c.drid));
    m.insert("position".into(), json!(c.position));
    m.insert("selected".into(), json!(c.selected.map(|n| n == 'Y')));
    m.insert("class".into(), json!(c.class.map(|n| n.to_string())));
    if c.description.is_some() {
        m.insert("description".into(), json!(c.description));
    }
    if c.udt_name.is_some() {
        m.insert("udt".into(), json!(c.udt_name));
    }
    if let Some(r) = c.reference {
        m.insert("reference".into(), json!(r.to_string()));
    }
    if c.dimensions.unwrap_or(0) > 0 {
        m.insert("dimensions".into(), json!(c.dimensions));
        m.insert("dimensionSizes".into(), json!(c.dimension_sizes));
    }
    if !c.name_raw.is_ascii() {
        m.insert("rawName".into(), json!(hex(&c.name_raw)));
    }
    if !c.extra.is_empty() {
        m.insert("extra".into(), json!(hex(&c.extra)));
    }
    m.insert("recordOffset".into(), json!(c.offset));
    J::Object(m)
}

pub fn indexes(t: &Ixf) -> Vec<J> {
    t.app_records
        .iter()
        .filter_map(|a| a.index.clone())
        .collect()
}

pub fn schema_json(t: &Ixf) -> J {
    json!({
        "table": t.name(),
        "schema": t.table.qualifier,
        "rawName": (!t.table.name_raw.is_ascii()).then(|| hex(&t.table.name_raw)),
        "file": t.path,
        "primaryKey": t.primary_key(),
        "primaryKeyName": t.table.primary_key_name,
        "columns": (0..t.columns.len()).map(|i| column_json(t, i)).collect::<Vec<_>>(),
        "indexes": indexes(t),
        "applicationRecords": t.app_records.iter().map(|a| a.json(false)).collect::<Vec<_>>(),
    })
}

pub fn info_json(t: &Ixf) -> J {
    let h = &t.header;
    let tb = &t.table;
    let s = &t.stats;
    let has_lob = t.columns.iter().any(|c| c.kind.is_lob());
    let has_xml = t.columns.iter().any(|c| c.kind == Kind::Xml);
    let unsupported: Vec<J> = t
        .columns
        .iter()
        .filter(|c| c.kind == Kind::Unknown)
        .map(|c| json!({ "column": c.name, "ixfType": c.type_raw.trim() }))
        .collect();
    let mut apps: Vec<J> = Vec::new();
    for a in &t.app_records {
        let key = (a.app_id.clone(), a.subtype.map(|c| c.to_string()));
        match apps
            .iter_mut()
            .find(|j| j["applicationId"] == json!(key.0) && j["subtype"] == json!(key.1))
        {
            Some(j) => j["count"] = json!(j["count"].as_u64().unwrap_or(0) + 1),
            None => apps.push(json!({
                "applicationId": key.0,
                "subtype": key.1,
                "subtypeName": a.subtype_name(),
                "count": 1,
            })),
        }
    }
    json!({
        "table": t.name(),
        "file": t.path,
        "format": {
            "id": h.id,
            "version": h.version,
            "product": h.product,
            "date": h.date,
            "time": h.time,
            "headingRecords": h.heading_count,
            "extra": (!crate::ixf::trim_raw(&h.extra).is_empty()).then(|| hex(&h.extra)),
        },
        "codePage": {
            "sbcs": h.sbcp,
            "dbcs": h.dbcp,
            "encoding": t.meta_encoding.as_ref().map(|e| e.name.clone()),
            "source": t.meta_encoding_source,
        },
        "tableRecord": {
            "name": tb.name,
            "schema": tb.qualifier,
            "dataSource": tb.source,
            "dataConvention": tb.data_convention,
            "dataFormat": tb.data_format,
            "machineFormat": tb.machine_format,
            "dataLocation": tb.location,
            "columnCount": tb.column_count,
            "description": tb.description,
            "primaryKeyName": tb.primary_key_name,
            "extra": (!tb.extra.is_empty()).then(|| hex(&tb.extra)),
        },
        "columns": t.columns.len(),
        "dataRecordsPerRow": t.max_drid,
        "primaryKey": t.primary_key(),
        "indexes": indexes(t).len(),
        "records": {
            "types": t.record_types_seen.iter().map(|(c, n)| (c.to_string(), json!(n))).collect::<serde_json::Map<_, _>>(),
            "data": s.walked.then_some(s.d_records),
            "application": s.a_records,
            "skippedData": s.walked.then_some(s.orphan_records),
            "oversizeData": s.walked.then_some(s.oversize_records),
        },
        "rows": {
            "read": s.walked.then_some(s.rows),
            "incomplete": s.walked.then_some(s.incomplete_rows),
        },
        "values": s.walked.then(|| json!({
            "nulls": s.nulls,
            "invalid": s.invalid_values,
            "unsupported": s.unsupported_values,
        })),
        "lobs": has_lob.then(|| json!({
            "columns": t.columns.iter().filter(|c| c.kind.is_lob()).map(|c| c.name.clone()).collect::<Vec<_>>(),
            "inline": s.lob_inline,
            "references": s.lob_references,
            "resolved": s.lob_resolved,
            "errors": s.lob_errors,
        })),
        "xml": has_xml.then(|| json!({
            "columns": t.columns.iter().filter(|c| c.kind == Kind::Xml).map(|c| c.name.clone()).collect::<Vec<_>>(),
            "references": s.xml_references,
            "resolved": s.xml_resolved,
            "errors": s.xml_errors,
        })),
        "resourceDir": t.resolver.dir().map(|d| d.display().to_string()),
        "unsupportedTypes": unsupported,
        "applicationRecords": apps,
        "bytesRead": s.walked.then_some(s.bytes),
        "complete": s.walked.then(|| !t.incomplete()),
        "warnings": t.warnings,
    })
}

/// SQLite `CREATE TABLE` (+ `CREATE INDEX` from Db2 index records),
/// column comments carrying the Db2 type.
pub fn sqlite_ddl(t: &Ixf) -> String {
    let mut cols = Vec::new();
    for c in &t.columns {
        let ty = match c.kind {
            Kind::SmallInt | Kind::Integer | Kind::BigInt => "INTEGER",
            Kind::Float => "REAL",
            Kind::Decimal | Kind::DecFloat => "NUMERIC",
            Kind::Binary | Kind::VarBinary | Kind::Blob | Kind::BlobLocation | Kind::Unknown => {
                "BLOB"
            }
            _ if c.is_bit_data() => "BLOB",
            _ => "TEXT",
        };
        let not_null = if c.nullable == Some('N') {
            " NOT NULL"
        } else {
            ""
        };
        cols.push(format!(
            "  {} {ty}{not_null} -- {}",
            sql_ident(&c.name),
            c.sql_type()
        ));
    }
    let pk = t.primary_key();
    if !pk.is_empty() {
        cols.push(format!(
            "  PRIMARY KEY ({})",
            pk.iter()
                .map(|k| sql_ident(k))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    let n = cols.len();
    let body: Vec<String> = cols
        .into_iter()
        .enumerate()
        .map(|(k, c)| {
            if k + 1 == n {
                c
            } else if let Some(p) = c.find(" -- ") {
                format!("{},{}", &c[..p], &c[p..])
            } else {
                format!("{c},")
            }
        })
        .collect();
    let mut s = format!(
        "CREATE TABLE {} (\n{}\n);\n",
        sql_ident(&t.name()),
        body.join("\n")
    );
    for i in indexes(t) {
        if i["primaryKey"] == json!(true) {
            continue;
        }
        let cols: Vec<String> = i["columns"]
            .as_array()
            .map(|v| {
                v.iter()
                    .map(|c| {
                        format!(
                            "{} {}",
                            sql_ident(c["name"].as_str().unwrap_or_default()),
                            c["order"].as_str().unwrap_or("ASC")
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        s.push_str(&format!(
            "CREATE {}INDEX {} ON {} ({});\n",
            if i["unique"] == json!(true) {
                "UNIQUE "
            } else {
                ""
            },
            sql_ident(i["name"].as_str().unwrap_or("idx")),
            sql_ident(&t.name()),
            cols.join(", ")
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b64() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn components() {
        assert_eq!(component("../etc"), "___etc");
        assert_eq!(component("顧客"), "顧客");
        assert_eq!(component("a/b\\c"), "a_b_c");
        assert_eq!(component(""), "_");
    }

    #[test]
    fn csv() {
        assert_eq!(csv_cell("a,b", ','), "\"a,b\"");
        assert_eq!(csv_cell("say \"x\"", ','), "\"say \"\"x\"\"\"");
        assert_eq!(csv_cell("plain", ','), "plain");
        assert_eq!(csv_cell("pad ", ','), "\"pad \"");
    }
}
