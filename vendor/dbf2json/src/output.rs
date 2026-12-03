//! Serializing tables: schema JSON, info JSON, row writers and SQLite DDL.

use crate::header::{self, Field};
use crate::table::{Row, Table, Value};
use serde_json::{Value as J, json};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub enum Blobs {
    /// Size only: `{"bytes": N}` in JSON, empty in CSV.
    Omit,
    Hex,
    Base64,
    /// Write each value to `<dir>/<table>/<column>/<recno>.bin`.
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

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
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

fn write_blob(
    dir: &Path,
    table: &str,
    column: &str,
    recno: usize,
    b: &[u8],
) -> Result<String, String> {
    let d = dir.join(component(table)).join(component(column));
    std::fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    let p = d.join(format!("{recno}.bin"));
    std::fs::write(&p, b).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(p.display().to_string())
}

pub fn field_json(t: &Table, i: usize, f: &Field) -> J {
    let vfp = t.header.is_vfp();
    let mut m = serde_json::Map::new();
    m.insert("name".into(), json!(f.name));
    if let Some(l) = t.long_names.get(&i) {
        m.insert("longName".into(), json!(l));
    }
    m.insert("type".into(), json!(f.type_char().to_string()));
    m.insert("typeName".into(), json!(header::type_name(f, vfp)));
    m.insert("length".into(), json!(f.length));
    m.insert("decimals".into(), json!(f.decimals));
    m.insert("offset".into(), json!(f.offset));
    m.insert("nullable".into(), json!(f.null_bit.is_some()));
    m.insert("binary".into(), json!(f.flags & header::FLAG_BINARY != 0));
    m.insert("system".into(), json!(f.is_system() || f.ftype == b'0'));
    let autoinc = f.flags & header::FLAG_AUTOINC != 0 || f.ftype == b'+';
    m.insert(
        "autoIncrement".into(),
        if autoinc {
            json!({ "next": f.autoinc_next, "step": f.autoinc_step })
        } else {
            J::Null
        },
    );
    m.insert("flags".into(), json!(format!("0x{:02X}", f.flags)));
    if f.name.as_bytes() != f.raw_name.as_slice() && !f.raw_name.is_ascii() {
        m.insert("rawName".into(), json!(hex(&f.raw_name)));
    }
    J::Object(m)
}

pub fn schema_json(t: &Table) -> J {
    json!({
        "table": t.name(),
        "file": t.path.display().to_string(),
        "fields": t.header.fields.iter().enumerate().map(|(i, f)| field_json(t, i, f)).collect::<Vec<_>>(),
    })
}

pub fn info_json(t: &Table, database: J, indexes: J) -> J {
    let h = &t.header;
    let (y, m, d) = h.last_update;
    json!({
        "table": t.name(),
        "file": t.path.display().to_string(),
        "format": { "version": format!("0x{:02X}", h.version), "name": header::version_name(h.version) },
        "lastUpdate": format!("{y:04}-{m:02}-{d:02}"),
        "records": { "total": t.records, "active": t.records - t.deleted, "deleted": t.deleted },
        "headerLength": h.header_length,
        "recordLength": h.record_length,
        "fields": t.data_fields().count(),
        "codePage": {
            "languageDriver": format!("0x{:02X}", h.ldid),
            "headerCodePage": crate::encoding::code_page_for_ldid(h.ldid),
            "encoding": t.encoding.name,
            "encodingCodePage": t.encoding.code_page,
            "source": t.encoding_source,
        },
        "flags": {
            "structuralIndex": h.has_structural_index(),
            "memo": h.has_memo_flag(),
            "databaseContainer": h.is_database_container(),
            "encrypted": h.encrypted,
            "incompleteTransaction": h.incomplete_transaction,
        },
        "memo": match (&t.memo, &t.missing_memo) {
            (Some(m), _) => json!({
                "file": m.path.display().to_string(),
                "type": format!("{:?}", m.kind).to_ascii_lowercase(),
                "blockSize": m.block_size,
            }),
            (None, Some(name)) => json!({ "missing": name }),
            _ => J::Null,
        },
        "database": database,
        "indexes": indexes,
        "warnings": t.warnings,
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
pub enum Format {
    Json,
    Ndjson,
    Csv,
    Sql,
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
    pub limit: Option<usize>,
}

impl RowOptions {
    pub fn keep(&self, row: &Row) -> bool {
        match self.deleted {
            Deleted::Exclude => !row.deleted,
            Deleted::Include => true,
            Deleted::Only => row.deleted,
        }
    }

    fn meta_columns(&self) -> (bool, bool) {
        (self.recno, self.deleted != Deleted::Exclude)
    }
}

pub fn value_json(
    t: &Table,
    col: &str,
    recno: usize,
    v: &Value,
    blobs: &Blobs,
) -> Result<J, String> {
    Ok(match v {
        Value::Null => J::Null,
        Value::Bool(b) => J::Bool(*b),
        Value::Text(s) => J::String(s.clone()),
        Value::Number(n) => serde_json::from_str::<J>(n).unwrap_or_else(|_| J::String(n.clone())),
        Value::Blob(b) => match blobs {
            Blobs::Omit => json!({ "bytes": b.len() }),
            Blobs::Hex => json!({ "bytes": b.len(), "hex": hex(b) }),
            Blobs::Base64 => json!({ "bytes": b.len(), "base64": base64(b) }),
            Blobs::Dir(d) => {
                json!({ "bytes": b.len(), "file": write_blob(d, &t.name(), col, recno, b)? })
            }
        },
    })
}

/// A row as a JSON object: optional `_recno` / `_deleted`, then columns.
pub fn row_json(t: &Table, row: &Row, o: &RowOptions) -> Result<J, String> {
    let mut m = serde_json::Map::new();
    let (rn, del) = o.meta_columns();
    if rn {
        m.insert("_recno".into(), json!(row.recno));
    }
    if del {
        m.insert("_deleted".into(), json!(row.deleted));
    }
    for ((i, _), v) in t.data_fields().zip(&row.values) {
        let col = t.column_name(i).to_string();
        let jv = value_json(t, &col, row.recno, v, &o.blobs)?;
        m.insert(col, jv);
    }
    Ok(J::Object(m))
}

fn csv_cell(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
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
    let (rn, del) = o.meta_columns();
    let mut first = true;
    let mut count = 0usize;
    match format {
        Format::Json => out.write_all(b"[").map_err(io)?,
        Format::Csv => {
            let mut cols: Vec<String> = Vec::new();
            if rn {
                cols.push("_recno".into());
            }
            if del {
                cols.push("_deleted".into());
            }
            cols.extend(t.data_fields().map(|(i, _)| t.column_name(i).to_string()));
            writeln!(
                out,
                "{}",
                cols.iter()
                    .map(|c| csv_cell(c))
                    .collect::<Vec<_>>()
                    .join(",")
            )
            .map_err(io)?;
        }
        _ => {}
    }
    let name = t.name();
    t.for_each_row(|t, row| {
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
                let mut cells: Vec<String> = Vec::new();
                if rn {
                    cells.push(row.recno.to_string());
                }
                if del {
                    cells.push(row.deleted.to_string());
                }
                for ((i, _), v) in t.data_fields().zip(&row.values) {
                    cells.push(match v {
                        Value::Null => String::new(),
                        Value::Bool(b) => b.to_string(),
                        Value::Text(s) => csv_cell(s),
                        Value::Number(n) => n.clone(),
                        Value::Blob(b) => match &o.blobs {
                            Blobs::Omit => String::new(),
                            Blobs::Hex => hex(b),
                            Blobs::Base64 => base64(b),
                            Blobs::Dir(d) => {
                                csv_cell(&write_blob(d, &name, t.column_name(i), row.recno, b)?)
                            }
                        },
                    });
                }
                writeln!(out, "{}", cells.join(",")).map_err(io)?;
            }
            Format::Sql => {
                let mut cols: Vec<String> = Vec::new();
                let mut vals: Vec<String> = Vec::new();
                if rn {
                    cols.push(sql_ident("_recno"));
                    vals.push(row.recno.to_string());
                }
                if del {
                    cols.push(sql_ident("_deleted"));
                    vals.push((row.deleted as u8).to_string());
                }
                for ((i, _), v) in t.data_fields().zip(&row.values) {
                    cols.push(sql_ident(t.column_name(i)));
                    vals.push(match v {
                        Value::Null => "NULL".into(),
                        Value::Bool(b) => (*b as u8).to_string(),
                        Value::Text(s) => sql_string(s),
                        Value::Number(n) => n.clone(),
                        Value::Blob(b) => match &o.blobs {
                            Blobs::Omit => "NULL".into(),
                            _ => format!("X'{}'", hex(b)),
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
    Ok(())
}

/// SQLite `CREATE TABLE` for `t`, column comments carrying the original
/// dBase type.
pub fn sqlite_ddl(t: &Table, with_meta: (bool, bool)) -> String {
    let vfp = t.header.is_vfp();
    let mut cols = Vec::new();
    if with_meta.0 {
        cols.push("  \"_recno\" INTEGER PRIMARY KEY".to_string());
    }
    if with_meta.1 {
        cols.push("  \"_deleted\" INTEGER".to_string());
    }
    for (i, f) in t.data_fields() {
        let ty = match f.ftype {
            b'C' | b'V' | b'D' | b'T' | b'@' => "TEXT",
            b'M' if f.flags & header::FLAG_BINARY == 0 => "TEXT",
            b'N' if f.decimals == 0 && f.length <= 18 => "INTEGER",
            b'N' | b'Y' => "NUMERIC",
            b'F' | b'O' => "REAL",
            b'B' if vfp => "REAL",
            b'I' | b'+' | b'L' => "INTEGER",
            _ => "BLOB",
        };
        let dec = if f.decimals > 0 {
            format!(",{}", f.decimals)
        } else {
            String::new()
        };
        cols.push(format!(
            "  {} {ty} -- {}({}{dec}) {}",
            sql_ident(t.column_name(i)),
            f.type_char(),
            f.length,
            header::type_name(f, vfp)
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
}
