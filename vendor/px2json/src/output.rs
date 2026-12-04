//! Serializing tables: schema JSON, info JSON, row writers and SQLite DDL.

use crate::header::{self, FieldType};
use crate::table::{self, Row, Table, WalkOptions};
use crate::value::{Value, hex};
use serde_json::{Value as J, json};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub enum Blobs {
    /// Size only: `{"bytes": N}` in JSON, empty in CSV, NULL in SQL.
    Omit,
    Hex,
    Base64,
    /// Write each value to `<dir>/<table>/<field>/<recno>.<ext>`.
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
/// field names never reach the file system unfiltered).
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
    if c.is_empty() { "_".into() } else { c }
}

fn row_key(row: &Row) -> String {
    match row.recno {
        Some(n) if !row.recovered => format!("{n:06}"),
        _ => format!("b{:05}s{:03}", row.block, row.slot),
    }
}

/// Writes a binary value under `dir` and returns its path relative to `dir`.
fn write_blob(
    dir: &Path,
    table: &str,
    field: &str,
    row: &Row,
    b: &[u8],
    ext: &str,
) -> Result<String, String> {
    let rel = Path::new(&component(table))
        .join(component(field))
        .join(format!("{}.{ext}", row_key(row)));
    let p = dir.join(&rel);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(&p, b).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/"))
}

pub fn field_json(t: &Table, i: usize) -> J {
    let f = &t.header.fields[i];
    let mut m = serde_json::Map::new();
    m.insert("name".into(), json!(f.name));
    m.insert("type".into(), json!(f.ftype.symbol()));
    m.insert("typeName".into(), json!(f.ftype.name()));
    m.insert("typeCode".into(), json!(format!("0x{:02X}", f.code)));
    // The size as Database Desktop shows it: characters for Alpha, bytes
    // kept in the record for BLOBs, digits after the point for BCD.
    let size = match f.ftype {
        FieldType::Alpha | FieldType::Bytes => json!(f.size),
        t if t.is_blob() => json!(f.size as usize - 10),
        _ => J::Null,
    };
    m.insert("size".into(), size);
    if let Some(s) = f.scale() {
        m.insert("scale".into(), json!(s));
    }
    m.insert("width".into(), json!(f.width));
    m.insert("offset".into(), json!(f.offset));
    m.insert("key".into(), json!(i < t.header.primary_key_fields));
    if !f.raw_name.is_ascii() {
        m.insert("rawName".into(), json!(hex(&f.raw_name)));
    }
    J::Object(m)
}

pub fn schema_json(t: &Table) -> J {
    json!({
        "table": t.name(),
        "file": t.path.display().to_string(),
        "primaryKey": t.primary_key(),
        "fields": (0..t.header.fields.len()).map(|i| field_json(t, i)).collect::<Vec<_>>(),
    })
}

fn path_json(p: &Option<PathBuf>) -> J {
    p.as_ref()
        .map_or(J::Null, |p| json!(p.display().to_string()))
}

/// Header facts of the sibling index files (field names of .Xnn files are
/// decoded with the table's encoding).
pub fn indexes_json(t: &Table) -> J {
    let mut out = Vec::new();
    let mut files: Vec<&PathBuf> = t.siblings.px.iter().collect();
    files.extend(t.siblings.secondary.iter());
    for p in files {
        let mut m = serde_json::Map::new();
        m.insert("file".into(), json!(p.display().to_string()));
        match table::read_header(p) {
            Ok((h, _)) => {
                m.insert(
                    "fileType".into(),
                    json!(header::file_type_name(h.file_type)),
                );
                m.insert("records".into(), json!(h.num_records));
                if h.file_type == 1 {
                    m.insert("fields".into(), json!(t.primary_key()));
                } else if matches!(h.file_type, 3 | 5 | 6 | 8) {
                    let names: Vec<String> = h
                        .fields
                        .iter()
                        .map(|f| t.encoding.decode(&f.raw_name).0)
                        .collect();
                    m.insert("fields".into(), json!(names));
                    if h.index_field_number > 0 {
                        let n = h.index_field_number as usize;
                        m.insert(
                            "indexedField".into(),
                            json!(t.header.fields.get(n - 1).map(|f| f.name.clone())),
                        );
                    }
                    let name = t.encoding.decode(&h.table_name).0;
                    if !name.is_empty() {
                        m.insert("storedName".into(), json!(name));
                    }
                }
            }
            Err(e) => {
                m.insert("error".into(), json!(e));
            }
        }
        out.push(J::Object(m));
    }
    J::Array(out)
}

pub fn info_json(t: &Table) -> J {
    let h = &t.header;
    let s = &t.stats;
    let files = |v: &Vec<PathBuf>| {
        v.iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
    };
    let has_blobs = h.fields.iter().any(|f| f.ftype.is_blob());
    json!({
        "table": t.name(),
        "file": t.path.display().to_string(),
        "storedName": t.stored_name(),
        "format": {
            "product": "Paradox",
            "version": header::version_name(h.version_id),
            "versionId": format!("0x{:02X}", h.version_id),
            "fileType": header::file_type_name(h.file_type),
            "keyed": h.file_type == 0,
        },
        "headerSize": h.header_size,
        "blockSize": h.block_size,
        "recordSize": h.record_size,
        "blocks": {
            "declared": h.file_blocks,
            "inFile": t.physical_blocks,
            "inChain": s.walked.then_some(s.blocks_in_chain),
            "first": h.first_block,
            "last": h.last_block,
        },
        "records": {
            "declared": h.num_records,
            "read": s.walked.then_some(s.live),
            "recovered": (s.recovered > 0).then_some(s.recovered),
        },
        "fields": h.fields.len(),
        "primaryKey": t.primary_key(),
        "autoIncrement": h.fields.iter().any(|f| f.ftype == FieldType::AutoInc).then_some(h.auto_inc),
        "codePage": {
            "header": h.code_page(),
            "encoding": t.encoding.name,
            "encodingCodePage": t.encoding.code_page,
            "source": t.encoding_source,
        },
        "sortOrder": {
            "id": format!("0x{:02X}", h.sort_order),
            "name": h.sort_order_name,
        },
        "encrypted": h.encrypted(),
        "writeProtected": h.write_protected != 0,
        "files": {
            "mb": if has_blobs || t.siblings.mb.is_some() {
                json!({
                    "file": path_json(&t.siblings.mb),
                    "usable": t.mb.is_some(),
                    "problem": t.mb_problem,
                })
            } else { J::Null },
            "indexes": indexes_json(t),
            "val": path_json(&t.siblings.val),
            "other": files(&t.siblings.other),
            "locks": files(&t.siblings.locks),
        },
        "blobs": if has_blobs && s.walked {
            json!({ "read": s.blobs_read, "errors": s.blob_errors })
        } else { J::Null },
        "complete": s.walked.then_some(!t.incomplete()),
        "header": header_json(t),
        "warnings": t.warnings,
    })
}

/// Header values that matter little for an export but help diagnose a
/// damaged or unusual file, plus the raw fixed header.
fn header_json(t: &Table) -> J {
    let h = &t.header;
    let mut m = serde_json::Map::new();
    m.insert("nextBlock".into(), json!(h.next_block));
    m.insert("maxTableSize".into(), json!(h.max_table_size));
    m.insert(
        "modifiedFlags".into(),
        json!([h.modified_flags1, h.modified_flags2]),
    );
    m.insert("indexUpdateRequired".into(), json!(h.index_update_required));
    m.insert("auxiliaryPasswords".into(), json!(h.aux_passwords));
    m.insert("referentialIntegrity".into(), json!(h.ref_integrity));
    m.insert(
        "encryption1".into(),
        json!(h.encryption1 != 0 && h.encryption1 != 0xFF00_FF00),
    );
    if let Some(d) = &h.data_header {
        m.insert(
            "fileVersions".into(),
            json!([
                format!("0x{:04X}", d.file_version_3),
                format!("0x{:04X}", d.file_version_4)
            ]),
        );
        m.insert("encryption2".into(), json!(d.encryption2 != 0));
        m.insert(
            "fileUpdateTime".into(),
            json!(format!("0x{:08X}", d.file_update_time)),
        );
        m.insert("hiFieldId".into(), json!(d.hi_field_id));
        m.insert("changeCount".into(), json!(d.change_count4));
    }
    m.insert("fileSize".into(), json!(t.file_len));
    m.insert("raw".into(), json!(hex(&h.raw)));
    J::Object(m)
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

#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
pub enum Deleted {
    Exclude,
    Include,
    Only,
}

pub struct RowOptions {
    pub blobs: Blobs,
    pub deleted: Deleted,
    pub recno: bool,
    pub location: bool,
    pub recover: bool,
    pub limit: Option<usize>,
    pub delimiter: char,
    pub null: String,
}

impl RowOptions {
    fn keep(&self, row: &Row) -> bool {
        match self.deleted {
            Deleted::Exclude => !row.deleted,
            Deleted::Include => true,
            Deleted::Only => row.deleted,
        }
    }

    fn walk(&self) -> WalkOptions {
        WalkOptions {
            deleted: self.deleted != Deleted::Exclude,
            recover: self.recover,
        }
    }

    /// Meta columns in output order.
    fn meta(&self) -> Vec<&'static str> {
        let mut v = Vec::new();
        if self.recno {
            v.push("_recno");
        }
        if self.location {
            v.push("_block");
            v.push("_slot");
        }
        if self.deleted != Deleted::Exclude {
            v.push("_deleted");
        }
        if self.recover {
            v.push("_recovered");
        }
        v
    }

    fn meta_value(col: &str, row: &Row) -> J {
        match col {
            "_recno" => json!(row.recno),
            "_block" => json!(row.block),
            "_slot" => json!(row.slot),
            "_deleted" => json!(row.deleted),
            _ => json!(row.recovered),
        }
    }
}

fn binary_json(
    t: &Table,
    i: usize,
    row: &Row,
    bytes: &[u8],
    ext: &str,
    blobs: &Blobs,
) -> Result<J, String> {
    let mut m = serde_json::Map::new();
    m.insert("bytes".into(), json!(bytes.len()));
    if ext != "bin" {
        m.insert("format".into(), json!(ext));
    }
    match blobs {
        Blobs::Omit => {}
        Blobs::Hex => {
            m.insert("hex".into(), json!(hex(bytes)));
        }
        Blobs::Base64 => {
            m.insert("base64".into(), json!(base64(bytes)));
        }
        Blobs::Dir(d) => {
            let f = &t.header.fields[i].name;
            m.insert(
                "file".into(),
                json!(write_blob(d, &t.name(), f, row, bytes, ext)?),
            );
        }
    }
    Ok(J::Object(m))
}

pub fn value_json(t: &Table, i: usize, row: &Row, blobs: &Blobs) -> Result<J, String> {
    Ok(match &row.values[i] {
        Value::Null => J::Null,
        Value::Bool(b) => J::Bool(*b),
        Value::Text(s) => J::String(s.clone()),
        Value::Number(n) => serde_json::from_str::<J>(n).unwrap_or_else(|_| J::String(n.clone())),
        Value::Binary { bytes, ext } => binary_json(t, i, row, bytes, ext, blobs)?,
        Value::Invalid { raw, reason } => json!({ "invalid": reason, "raw": raw }),
    })
}

/// A row as a JSON object: optional meta columns, then fields.
pub fn row_json(t: &Table, row: &Row, o: &RowOptions) -> Result<J, String> {
    let mut m = serde_json::Map::new();
    for c in o.meta() {
        m.insert(c.into(), RowOptions::meta_value(c, row));
    }
    for (i, f) in t.header.fields.iter().enumerate() {
        m.insert(f.name.clone(), value_json(t, i, row, &o.blobs)?);
    }
    Ok(J::Object(m))
}

fn csv_cell(s: &str, delim: char) -> String {
    if s.contains([delim, '"', '\n', '\r']) {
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

/// Writes the rows of `t` to `out` in `format`.
pub fn write_rows(
    t: &mut Table,
    format: Format,
    o: &RowOptions,
    out: &mut dyn Write,
) -> Result<(), String> {
    let io = |e: std::io::Error| e.to_string();
    let meta = o.meta();
    let d = o.delimiter;
    let mut first = true;
    let mut count = 0usize;
    let mut omitted_binary = false;
    match format {
        Format::Json => out.write_all(b"[").map_err(io)?,
        Format::Csv => {
            let mut cols: Vec<String> = meta.iter().map(|c| c.to_string()).collect();
            cols.extend(t.header.fields.iter().map(|f| f.name.clone()));
            let line: Vec<String> = cols.iter().map(|c| csv_cell(c, d)).collect();
            writeln!(out, "{}", line.join(&d.to_string())).map_err(io)?;
        }
        _ => {}
    }
    let name = t.name();
    t.for_each_row(o.walk(), |t, row| {
        if !o.keep(&row) || o.limit.is_some_and(|l| count >= l) {
            return Ok(());
        }
        count += 1;
        match format {
            Format::Json | Format::Ndjson => {
                let j = row_json(t, &row, o)?;
                let s = serde_json::to_string(&j).map_err(|e| e.to_string())?;
                if format == Format::Json {
                    write!(out, "{}\n{s}", if first { "" } else { "," }).map_err(io)?;
                } else {
                    writeln!(out, "{s}").map_err(io)?;
                }
            }
            Format::Csv => {
                let mut cells: Vec<String> = meta
                    .iter()
                    .map(|c| match RowOptions::meta_value(c, &row) {
                        J::Null => o.null.clone(),
                        v => v.to_string(),
                    })
                    .collect();
                for (i, f) in t.header.fields.iter().enumerate() {
                    cells.push(match &row.values[i] {
                        Value::Null => o.null.clone(),
                        Value::Bool(b) => b.to_string(),
                        Value::Text(s) => csv_cell(s, d),
                        Value::Number(n) => n.clone(),
                        Value::Invalid { .. } => o.null.clone(),
                        Value::Binary { bytes, ext } => match &o.blobs {
                            Blobs::Omit => {
                                omitted_binary = true;
                                o.null.clone()
                            }
                            Blobs::Hex => hex(bytes),
                            Blobs::Base64 => base64(bytes),
                            Blobs::Dir(dir) => {
                                csv_cell(&write_blob(dir, &name, &f.name, &row, bytes, ext)?, d)
                            }
                        },
                    });
                }
                writeln!(out, "{}", cells.join(&d.to_string())).map_err(io)?;
            }
            Format::Sql => {
                let mut cols: Vec<String> = meta.iter().map(|c| sql_ident(c)).collect();
                let mut vals: Vec<String> = meta
                    .iter()
                    .map(|c| match RowOptions::meta_value(c, &row) {
                        J::Null => "NULL".into(),
                        J::Bool(b) => (b as u8).to_string(),
                        v => v.to_string(),
                    })
                    .collect();
                for (i, f) in t.header.fields.iter().enumerate() {
                    cols.push(sql_ident(&f.name));
                    vals.push(match &row.values[i] {
                        Value::Null | Value::Invalid { .. } => "NULL".into(),
                        Value::Bool(b) => (*b as u8).to_string(),
                        Value::Text(s) => sql_string(s),
                        Value::Number(n) => n.clone(),
                        Value::Binary { bytes, .. } => match &o.blobs {
                            Blobs::Omit => {
                                omitted_binary = true;
                                "NULL".into()
                            }
                            _ => format!("X'{}'", hex(bytes)),
                        },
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
        first = false;
        Ok(())
    })?;
    if format == Format::Json {
        out.write_all(if first { b"]\n" } else { b"\n]\n" })
            .map_err(io)?;
    }
    if omitted_binary {
        t.warnings.push(
            "binary values (Binary, Graphic, OLE, Formatted Memo, Bytes) were left empty; pass --blobs hex|base64|DIR to include them"
                .into(),
        );
    }
    Ok(())
}

/// SQLite `CREATE TABLE` for `t`, column comments carrying the Paradox type.
pub fn sqlite_ddl(t: &Table) -> String {
    let mut cols = Vec::new();
    for f in &t.header.fields {
        let ty = match f.ftype {
            FieldType::Alpha
            | FieldType::Memo
            | FieldType::Date
            | FieldType::Time
            | FieldType::Timestamp => "TEXT",
            FieldType::Short | FieldType::Long | FieldType::AutoInc | FieldType::Logical => {
                "INTEGER"
            }
            FieldType::Number | FieldType::Currency => "REAL",
            FieldType::Bcd => "NUMERIC",
            _ => "BLOB",
        };
        let size = match f.ftype {
            FieldType::Alpha | FieldType::Bytes => format!("({})", f.size),
            FieldType::Bcd => format!("(32,{})", f.size),
            t if t.is_blob() && f.size > 10 => format!("({})", f.size - 10),
            _ => String::new(),
        };
        cols.push(format!(
            "  {} {ty} -- {}{size} {}",
            sql_ident(&f.name),
            f.ftype.symbol(),
            f.ftype.name()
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
    // Comments end lines, so commas go before them.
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
    format!(
        "CREATE TABLE {} (\n{}\n);\n",
        sql_ident(&t.name()),
        body.join("\n")
    )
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
        assert_eq!(component("Währung"), "Währung");
        assert_eq!(component("a/b\\c"), "a_b_c");
        assert_eq!(component(""), "_");
    }
}
