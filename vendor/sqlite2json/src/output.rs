//! Serialization shared by both backends: schema and info JSON, row
//! writers (JSON, NDJSON, CSV, SQL), BLOB files, whole-database dumps and
//! the extraction report.

use crate::backend::{Backend, Opened, ScanStats};
use crate::detect::{self, Detection};
use crate::model::{Generated, Row, Table, TableKind, Value};
use crate::text::{base64, hex, sniff};
use serde_json::{Map, Value as J, json};
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Format {
    /// A JSON array of row objects
    Json,
    /// One JSON object per line
    #[value(alias = "jsonl")]
    Ndjson,
    /// RFC 4180 CSV with a header row
    Csv,
    /// INSERT statements
    Sql,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Format::Json => "json",
            Format::Ndjson => "ndjson",
            Format::Csv => "csv",
            Format::Sql => "sql",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Blobs {
    /// `{"bytes": N, "format": ...}` in JSON, empty in CSV, NULL in SQL.
    Omit,
    Hex,
    Base64,
    /// Write each BLOB to `<dir>/<table>/<column>/<key>.<ext>`.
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
    /// None: the format's default (JSON size only, CSV hex, SQL literal).
    pub blobs: Option<Blobs>,
    pub rowid: bool,
    pub limit: Option<u64>,
    pub delimiter: char,
    pub null: String,
}

impl Default for RowOptions {
    fn default() -> RowOptions {
        RowOptions {
            blobs: None,
            rowid: false,
            limit: None,
            delimiter: ',',
            null: String::new(),
        }
    }
}

impl RowOptions {
    fn blobs_for(&self, f: Format) -> Blobs {
        match (&self.blobs, f) {
            (Some(b), _) => b.clone(),
            (None, Format::Json | Format::Ndjson) => Blobs::Omit,
            (None, Format::Csv | Format::Sql) => Blobs::Hex,
        }
    }
}

/// Makes a database name safe as one path component, keeping it unique:
/// names that had to be changed get a short hash of the original.
pub fn component(s: &str) -> String {
    let mut c: String = s
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "-_.".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    while c.starts_with('.') {
        c.replace_range(0..1, "_");
    }
    let reserved = {
        let stem = c.split('.').next().unwrap_or("").to_ascii_uppercase();
        matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.as_bytes()[3].is_ascii_digit())
    };
    if c.is_empty() || reserved || c != s {
        // FNV-1a of the original name.
        let mut h: u32 = 0x811c_9dc5;
        for b in s.bytes() {
            h ^= b as u32;
            h = h.wrapping_mul(0x0100_0193);
        }
        c = format!("{}-{h:08x}", if c.is_empty() { "_" } else { &c });
    }
    c
}

/// Output column names of a table for a backend, with the rowid key
/// first when requested.
pub struct Layout {
    pub names: Vec<String>,
    pub cols: Vec<usize>,
    pub rowid_key: Option<String>,
}

pub fn layout(t: &Table, b: &dyn Backend, rowid: bool, width: Option<usize>) -> Layout {
    let (names, cols) = if t.columns_known {
        let cols = t.output_columns(b.computes_virtual_columns());
        (
            cols.iter()
                .map(|&i| t.columns[i].name.clone())
                .collect::<Vec<_>>(),
            cols,
        )
    } else {
        let n = width.unwrap_or(0);
        ((0..n).map(|i| format!("c{i}")).collect(), (0..n).collect())
    };
    let rowid_key = (rowid && t.has_rowid()).then(|| {
        let mut k = "_rowid".to_string();
        while names.iter().any(|n| n.eq_ignore_ascii_case(&k)) {
            k.insert(0, '_');
        }
        k
    });
    Layout {
        names,
        cols,
        rowid_key,
    }
}

pub struct BlobCtx<'a> {
    pub blobs: &'a Blobs,
    pub table: &'a str,
    pub written: u64,
    pub recno: u64,
}

impl BlobCtx<'_> {
    fn key(&self, row: &Row) -> String {
        match row.rowid {
            Some(r) => format!("{r}"),
            None => format!("n{:06}", self.recno),
        }
    }

    /// Writes a BLOB under the directory; returns the path relative to it.
    fn write(&mut self, col: &str, row: &Row, b: &[u8], ext: &str) -> Result<String, String> {
        let Blobs::Dir(dir) = self.blobs else {
            unreachable!()
        };
        let rel = Path::new(&component(self.table))
            .join(component(col))
            .join(format!("{}.{ext}", self.key(row)));
        let p = dir.join(&rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&p, b).map_err(|e| format!("{}: {e}", p.display()))?;
        self.written += 1;
        Ok(rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/"))
    }
}

fn real_json(r: f64) -> J {
    match serde_json::Number::from_f64(r) {
        Some(n) => J::Number(n),
        None => {
            json!({ "real": if r.is_nan() { "NaN" } else if r > 0.0 { "Infinity" } else { "-Infinity" } })
        }
    }
}

pub fn value_json(v: &Value, col: &str, row: &Row, ctx: &mut BlobCtx) -> Result<J, String> {
    Ok(match v {
        Value::Null => J::Null,
        Value::Integer(i) => json!(i),
        Value::Real(r) => real_json(*r),
        Value::Text(s) => J::String(s.clone()),
        Value::Invalid { reason, raw } => json!({ "invalid": reason, "raw": hex(raw) }),
        Value::Blob(b) => {
            let ext = sniff(b);
            let mut m = Map::new();
            m.insert("bytes".into(), json!(b.len()));
            if ext != "bin" {
                m.insert("format".into(), json!(ext));
            }
            match ctx.blobs {
                Blobs::Omit => {}
                Blobs::Hex => {
                    m.insert("hex".into(), json!(hex(b)));
                }
                Blobs::Base64 => {
                    m.insert("base64".into(), json!(base64(b)));
                }
                Blobs::Dir(_) => {
                    let f = ctx.write(col, row, b, ext)?;
                    m.insert("file".into(), json!(f));
                }
            }
            J::Object(m)
        }
    })
}

pub fn row_json(l: &Layout, row: &Row, ctx: &mut BlobCtx) -> Result<Map<String, J>, String> {
    let mut m = Map::new();
    if let Some(k) = &l.rowid_key {
        m.insert(k.clone(), json!(row.rowid));
    }
    for (k, v) in row.values.iter().enumerate() {
        let name = l.names.get(k).cloned().unwrap_or_else(|| format!("c{k}"));
        let j = value_json(v, &name, row, ctx)?;
        m.insert(name, j);
    }
    Ok(m)
}

fn csv_cell(s: &str, delim: char) -> String {
    if s.contains([delim, '"', '\n', '\r']) || s.starts_with(' ') || s.ends_with(' ') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn real_text(r: f64) -> String {
    if r.is_infinite() {
        if r > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        }
    } else {
        format!("{r:?}")
    }
}

pub fn sql_ident(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

pub fn sql_value(v: &Value, blobs: &Blobs) -> String {
    match v {
        Value::Null => "NULL".into(),
        Value::Integer(i) => i.to_string(),
        Value::Real(r) if r.is_infinite() => {
            if *r > 0.0 {
                "1e999".into()
            } else {
                "-1e999".into()
            }
        }
        Value::Real(r) => format!("{r:?}"),
        Value::Text(s) if s.contains('\0') => format!("CAST(X'{}' AS TEXT)", hex(s.as_bytes())),
        Value::Text(s) => format!("'{}'", s.replace('\'', "''")),
        Value::Invalid { raw, .. } => format!("CAST(X'{}' AS TEXT)", hex(raw)),
        Value::Blob(_) if *blobs == Blobs::Omit => "NULL".into(),
        Value::Blob(b) => format!("X'{}'", hex(b)),
    }
}

/// Result of exporting one table.
#[derive(Debug, Default)]
pub struct TableExport {
    pub stats: ScanStats,
    pub blobs_written: u64,
    pub warnings: Vec<String>,
}

/// Columns an INSERT may name: generated columns are computed, not set.
fn insertable(t: &Table, l: &Layout) -> Vec<bool> {
    l.cols
        .iter()
        .map(|&c| !t.columns_known || t.columns[c].generated.is_none())
        .collect()
}

/// Streams the rows of `t` to `out`.
pub fn write_rows(
    b: &mut dyn Backend,
    t: &Table,
    format: Format,
    o: &RowOptions,
    out: &mut dyn Write,
) -> Result<TableExport, String> {
    let io = |e: std::io::Error| e.to_string();
    let blobs = o.blobs_for(format);
    let mut ctx = BlobCtx {
        blobs: &blobs,
        table: &t.name,
        written: 0,
        recno: 0,
    };
    let mut lay: Option<Layout> = t.columns_known.then(|| layout(t, b, o.rowid, None));
    let mut first = true;
    let mut ins_cols: Option<String> = None;
    if format == Format::Json {
        write!(out, "[").map_err(io)?;
    }
    if format == Format::Csv
        && let Some(l) = &lay
    {
        let mut h: Vec<String> = l.rowid_key.iter().cloned().collect();
        h.extend(l.names.iter().cloned());
        let d = o.delimiter.to_string();
        writeln!(
            out,
            "{}",
            h.iter()
                .map(|s| csv_cell(s, o.delimiter))
                .collect::<Vec<_>>()
                .join(&d)
        )
        .map_err(io)?;
    }
    let delim = o.delimiter;
    let null = o.null.clone();
    let stats = {
        let mut sink = |row: Row| -> Result<(), String> {
            ctx.recno += 1;
            if lay.is_none() {
                // Unknown columns (raw backend): width of the first record.
                let l = layout(t, &NoBackend, o.rowid, Some(row.values.len()));
                if format == Format::Csv {
                    let mut h: Vec<String> = l.rowid_key.iter().cloned().collect();
                    h.extend(l.names.iter().cloned());
                    writeln!(out, "{}", h.join(&delim.to_string())).map_err(io)?;
                }
                lay = Some(l);
            }
            let l = lay.as_ref().unwrap();
            match format {
                Format::Json | Format::Ndjson => {
                    let m = row_json(l, &row, &mut ctx)?;
                    if format == Format::Json {
                        writeln!(out, "{}", if first { "" } else { "," }).map_err(io)?;
                    }
                    serde_json::to_writer(&mut *out, &J::Object(m)).map_err(|e| e.to_string())?;
                    if format == Format::Ndjson {
                        writeln!(out).map_err(io)?;
                    }
                }
                Format::Csv => {
                    let mut cells: Vec<String> = Vec::new();
                    if l.rowid_key.is_some() {
                        cells.push(
                            row.rowid
                                .map(|r| r.to_string())
                                .unwrap_or_else(|| null.clone()),
                        );
                    }
                    for (k, v) in row.values.iter().enumerate() {
                        let name = l.names.get(k).cloned().unwrap_or_default();
                        cells.push(match v {
                            Value::Null => null.clone(),
                            Value::Integer(i) => i.to_string(),
                            Value::Real(r) => real_text(*r),
                            Value::Text(s) => csv_cell(s, delim),
                            Value::Invalid { raw, .. } => hex(raw),
                            Value::Blob(bytes) => match ctx.blobs {
                                Blobs::Omit => String::new(),
                                Blobs::Hex => hex(bytes),
                                Blobs::Base64 => base64(bytes),
                                Blobs::Dir(_) => {
                                    let ext = sniff(bytes);
                                    csv_cell(&ctx.write(&name, &row, bytes, ext)?, delim)
                                }
                            },
                        });
                    }
                    writeln!(out, "{}", cells.join(&delim.to_string())).map_err(io)?;
                }
                Format::Sql => {
                    let ins = insertable(t, l);
                    let cols = ins_cols.get_or_insert_with(|| {
                        let mut c: Vec<String> = Vec::new();
                        if l.rowid_key.is_some() {
                            c.push("rowid".into());
                        }
                        c.extend(
                            l.names
                                .iter()
                                .zip(&ins)
                                .filter(|(_, ok)| **ok)
                                .map(|(n, _)| sql_ident(n)),
                        );
                        c.join(", ")
                    });
                    let mut vals: Vec<String> = Vec::new();
                    if l.rowid_key.is_some() {
                        vals.push(row.rowid.map(|r| r.to_string()).unwrap_or("NULL".into()));
                    }
                    for (k, v) in row.values.iter().enumerate() {
                        if ins.get(k).copied().unwrap_or(true) {
                            vals.push(sql_value(v, ctx.blobs));
                        }
                    }
                    writeln!(
                        out,
                        "INSERT INTO {}({cols}) VALUES({});",
                        sql_ident(&t.name),
                        vals.join(", ")
                    )
                    .map_err(io)?;
                }
            }
            first = false;
            Ok(())
        };
        b.scan(t, o.limit, &mut sink)?
    };
    if format == Format::Json {
        writeln!(out, "{}]", if first { "" } else { "\n" }).map_err(io)?;
    }
    let mut warnings = stats.text_warnings(&t.name);
    for e in &stats.errors {
        warnings.push(format!("{}: {e}", t.name));
    }
    if !stats.complete() {
        warnings.push(format!(
            "{}: OUTPUT IS INCOMPLETE ({} row(s) written, {} known to be skipped)",
            t.name, stats.rows, stats.skipped
        ));
    }
    Ok(TableExport {
        blobs_written: ctx.written,
        stats,
        warnings,
    })
}

/// Stand-in used only to build a layout for tables with unknown columns.
struct NoBackend;
impl Backend for NoBackend {
    fn kind(&self) -> &'static str {
        "none"
    }
    fn schema(&self) -> &crate::model::Schema {
        unreachable!()
    }
    fn computes_virtual_columns(&self) -> bool {
        false
    }
    fn readable(&self, _: &Table) -> Result<(), String> {
        Ok(())
    }
    fn scan(
        &mut self,
        _: &Table,
        _: Option<u64>,
        _: &mut crate::backend::RowSink,
    ) -> Result<ScanStats, String> {
        unreachable!()
    }
    fn count(&mut self, _: &Table) -> Result<u64, String> {
        unreachable!()
    }
    fn take_warnings(&mut self) -> Vec<String> {
        Vec::new()
    }
    fn describe(&self) -> J {
        J::Null
    }
    fn wal_processed(&self) -> bool {
        false
    }
}

// ---------------------------------------------------------------------
// Schema and info
// ---------------------------------------------------------------------

pub fn column_json(t: &Table, i: usize) -> J {
    let c = &t.columns[i];
    let mut m = Map::new();
    m.insert("name".into(), json!(c.name));
    m.insert("declaredType".into(), json!(c.declared_type));
    m.insert(
        "affinity".into(),
        json!(if t.strict {
            strict_type(c)
        } else {
            c.affinity()
        }),
    );
    m.insert("notNull".into(), json!(c.not_null));
    m.insert("default".into(), json!(c.default));
    m.insert("primaryKey".into(), json!(c.pk));
    if t.rowid_alias == Some(i) {
        m.insert("rowidAlias".into(), json!(true));
    }
    if let Some(col) = &c.collation {
        m.insert("collation".into(), json!(col));
    }
    if let Some(g) = c.generated {
        m.insert(
            "generated".into(),
            json!(if g == Generated::Virtual {
                "virtual"
            } else {
                "stored"
            }),
        );
    }
    if c.hidden {
        m.insert("hidden".into(), json!(true));
    }
    J::Object(m)
}

fn strict_type(c: &crate::model::Column) -> &'static str {
    // STRICT tables: INT, INTEGER, REAL, TEXT, BLOB, ANY.
    match c
        .declared_type
        .as_deref()
        .map(|s| s.to_ascii_uppercase())
        .as_deref()
    {
        Some("ANY") => "ANY",
        _ => c.affinity(),
    }
}

pub fn table_json(t: &Table) -> J {
    let mut m = Map::new();
    m.insert("name".into(), json!(t.name));
    m.insert("type".into(), json!(t.kind.name()));
    if let Some(mo) = &t.module {
        m.insert("module".into(), json!(mo));
    }
    m.insert("withoutRowid".into(), json!(t.without_rowid));
    m.insert("strict".into(), json!(t.strict));
    m.insert("rootPage".into(), json!(t.root_page));
    m.insert(
        "columns".into(),
        if t.columns_known {
            J::Array((0..t.columns.len()).map(|i| column_json(t, i)).collect())
        } else {
            J::Null
        },
    );
    m.insert("primaryKey".into(), json!(t.primary_key()));
    m.insert(
        "rowidAlias".into(),
        json!(t.rowid_alias.map(|i| t.columns[i].name.clone())),
    );
    m.insert("autoincrement".into(), json!(t.autoincrement));
    if t.sequence.is_some() {
        m.insert("sequence".into(), json!(t.sequence));
    }
    m.insert(
        "indexes".into(),
        J::Array(
            t.indexes
                .iter()
                .map(|ix| {
                    json!({
                        "name": ix.name,
                        "unique": ix.unique,
                        "origin": match ix.origin.as_str() { "pk" => "primary key", "u" => "unique constraint", _ => "create index" },
                        "partial": ix.partial,
                        "columns": ix.columns.iter().map(|c| {
                            let mut m = Map::new();
                            if let Some(n) = &c.name { m.insert("name".into(), json!(n)); }
                            if let Some(e) = &c.expression { m.insert("expression".into(), json!(e)); }
                            if c.desc { m.insert("desc".into(), json!(true)); }
                            if let Some(col) = &c.collation { m.insert("collation".into(), json!(col)); }
                            J::Object(m)
                        }).collect::<Vec<_>>(),
                        "sql": ix.sql,
                    })
                })
                .collect(),
        ),
    );
    m.insert(
        "foreignKeys".into(),
        J::Array(
            t.foreign_keys
                .iter()
                .map(|f| {
                    json!({
                        "columns": f.from,
                        "references": f.table,
                        "referencedColumns": f.to,
                        "onUpdate": f.on_update,
                        "onDelete": f.on_delete,
                        "match": f.match_,
                    })
                })
                .collect(),
        ),
    );
    m.insert("sql".into(), json!(t.sql));
    J::Object(m)
}

pub fn selected<'a>(b: &'a dyn Backend, sel: &Selection) -> Vec<&'a Table> {
    b.schema()
        .tables
        .iter()
        .filter(|t| sel.includes(t))
        .collect()
}

/// Which tables a command works on.
#[derive(Clone, Debug, Default)]
pub struct Selection {
    pub tables: Vec<String>,
    pub exclude: Vec<String>,
    pub include_internal: bool,
}

impl Selection {
    pub fn includes(&self, t: &Table) -> bool {
        let named = |list: &[String]| list.iter().any(|n| n.eq_ignore_ascii_case(&t.name));
        if named(&self.exclude) {
            return false;
        }
        if !self.tables.is_empty() {
            return named(&self.tables);
        }
        self.include_internal || matches!(t.kind, TableKind::Table | TableKind::Virtual)
    }

    /// Names given with --table that do not exist.
    pub fn missing(&self, b: &dyn Backend) -> Vec<String> {
        self.tables
            .iter()
            .filter(|n| b.schema().table(n).is_none())
            .cloned()
            .collect()
    }
}

pub fn schema_json(o: &Opened, sel: &Selection) -> J {
    let b = &*o.backend;
    let s = b.schema();
    json!({
        "file": o.detection.path.display().to_string(),
        "backend": b.kind(),
        "encoding": header_encoding(&o.detection, b),
        "tables": selected(b, sel).into_iter().map(table_json).collect::<Vec<_>>(),
        "views": s.views.iter().map(|v| json!({"name": v.name, "sql": v.sql})).collect::<Vec<_>>(),
        "triggers": s.triggers.iter().map(|t| json!({"name": t.name, "table": t.table, "sql": t.sql})).collect::<Vec<_>>(),
    })
}

fn header_encoding(d: &Detection, b: &dyn Backend) -> J {
    b.describe()
        .get("encoding")
        .cloned()
        .unwrap_or_else(|| json!(d.header.as_ref().map(|h| h.encoding().name())))
}

/// The original SQL of every object, in an order that recreates the
/// database: tables, then indexes, views and triggers.
pub fn sqlite_ddl(o: &Opened, sel: &Selection) -> String {
    let b = &*o.backend;
    let s = b.schema();
    let mut out = String::new();
    let tables: Vec<&Table> = s
        .tables
        .iter()
        .filter(|t| sel.includes(t) && t.kind != TableKind::Shadow && t.kind != TableKind::Internal)
        .collect();
    for t in &tables {
        if let Some(sql) = &t.sql {
            out.push_str(&format!("{sql};\n"));
        }
    }
    for t in &tables {
        for ix in &t.indexes {
            if let Some(sql) = &ix.sql {
                out.push_str(&format!("{sql};\n"));
            }
        }
    }
    if sel.tables.is_empty() {
        for v in &s.views {
            if let Some(sql) = &v.sql {
                out.push_str(&format!("{sql};\n"));
            }
        }
    }
    for tr in &s.triggers {
        if tables
            .iter()
            .any(|t| t.name.eq_ignore_ascii_case(&tr.table))
            && let Some(sql) = &tr.sql
        {
            out.push_str(&format!("{sql};\n"));
        }
    }
    out
}

pub fn sidecars_json(d: &Detection) -> J {
    if d.no_sidecars {
        return json!({ "searched": false });
    }
    json!({
        "wal": d.wal.as_ref().map(|w| json!({ "path": w.path.display().to_string(), "size": w.size })),
        "shm": d.shm.as_ref().map(|w| json!({ "path": w.path.display().to_string(), "size": w.size })),
        "journal": d.journal.as_ref().map(|j| json!({
            "path": j.file.path.display().to_string(),
            "size": j.file.size,
            "state": j.state_name(),
        })),
    })
}

pub fn header_json(d: &Detection) -> J {
    let Some(h) = &d.header else {
        return J::Null;
    };
    json!({
        "pageSize": h.page_size,
        "usablePageSize": h.usable_size(),
        "reservedBytes": h.reserved,
        "pageCount": h.page_count,
        "pageCountValid": h.page_count_valid(),
        "pagesInFile": d.size / h.page_size as u64,
        "fileFormat": { "write": h.write_version, "read": h.read_version },
        "journalMode": h.journal_mode(),
        "textEncoding": h.encoding().name(),
        "schemaFormat": h.schema_format,
        "schemaCookie": h.schema_cookie,
        "changeCounter": h.change_counter,
        "freelistPages": h.freelist_count,
        "firstFreelistTrunk": h.first_freelist_trunk,
        "autoVacuum": h.auto_vacuum(),
        "userVersion": h.user_version,
        "applicationId": h.application_id,
        "application": detect::application_name(h.application_id),
        "defaultCacheSize": h.default_cache_size,
        "writtenBySqlite": h.sqlite_version_string(),
        "versionValidFor": h.version_valid_for,
    })
}

pub fn info_json(o: &mut Opened, sel: &Selection, count: bool) -> J {
    let d = o.detection.clone();
    let b = &mut *o.backend;
    let tables: Vec<Table> = b
        .schema()
        .tables
        .iter()
        .filter(|t| sel.includes(t))
        .cloned()
        .collect();
    let mut list = Vec::new();
    for t in &tables {
        let rows = if count {
            match b.readable(t).and_then(|_| b.count(t)) {
                Ok(n) => json!(n),
                Err(e) => json!({ "error": e }),
            }
        } else {
            J::Null
        };
        list.push(json!({
            "name": t.name,
            "type": t.kind.name(),
            "rows": rows,
            "columns": if t.columns_known { json!(t.columns.len()) } else { J::Null },
            "withoutRowid": t.without_rowid,
            "primaryKey": t.primary_key(),
            "indexes": t.indexes.len(),
            "foreignKeys": t.foreign_keys.len(),
        }));
    }
    let mut warnings = d.warnings.clone();
    warnings.extend(o.notes.iter().cloned());
    warnings.extend(b.take_warnings());
    let s = b.schema();
    let kinds = |k: TableKind| s.tables.iter().filter(|t| t.kind == k).count();
    json!({
        "file": d.path.display().to_string(),
        "format": "SQLite 3",
        "size": d.size,
        "header": header_json(&d),
        "sidecars": sidecars_json(&d),
        "read": b.describe(),
        "objects": {
            "tables": kinds(TableKind::Table),
            "virtualTables": kinds(TableKind::Virtual),
            "shadowTables": kinds(TableKind::Shadow),
            "internalTables": kinds(TableKind::Internal),
            "indexes": s.index_count(),
            "views": s.views.len(),
            "triggers": s.triggers.len(),
        },
        "tables": list,
        "views": s.views.iter().map(|v| v.name.clone()).collect::<Vec<_>>(),
        "triggers": s.triggers.iter().map(|t| json!({"name": t.name, "table": t.table})).collect::<Vec<_>>(),
        "warnings": warnings,
    })
}

// ---------------------------------------------------------------------
// Extraction report
// ---------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct Report {
    pub tables_discovered: usize,
    pub tables_extracted: usize,
    pub skipped: Vec<(String, String)>,
    pub incomplete: Vec<String>,
    pub rows: u64,
    pub rows_skipped: u64,
    pub blobs: u64,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
    pub outputs: Vec<(String, String, u64)>,
}

impl Report {
    pub fn complete(&self) -> bool {
        self.skipped.is_empty() && self.incomplete.is_empty() && self.errors.is_empty()
    }

    pub fn add(&mut self, t: &Table, r: &TableExport) {
        self.tables_extracted += 1;
        self.rows += r.stats.rows;
        self.rows_skipped += r.stats.skipped;
        self.blobs += r.blobs_written;
        self.warnings.extend(r.warnings.iter().cloned());
        if !r.stats.complete() {
            self.incomplete.push(t.name.clone());
        }
    }

    pub fn json(&self, o: &Opened) -> J {
        let d = &o.detection;
        json!({
            "database": d.path.display().to_string(),
            "backend": o.backend.kind(),
            "tablesDiscovered": self.tables_discovered,
            "tablesExtracted": self.tables_extracted,
            "tablesSkipped": self.skipped.iter().map(|(n, r)| json!({"name": n, "reason": r})).collect::<Vec<_>>(),
            "tablesIncomplete": self.incomplete,
            "rowsExtracted": self.rows,
            "rowsSkipped": self.rows_skipped,
            "blobsExtracted": self.blobs,
            "walDetected": d.wal_present(),
            "walProcessed": o.backend.wal_processed(),
            "journalDetected": d.journal.is_some(),
            "journalHot": d.hot_journal(),
            "outputs": self.outputs.iter().map(|(t, p, n)| json!({"table": t, "file": p, "rows": n})).collect::<Vec<_>>(),
            "warnings": self.warnings,
            "errors": self.errors,
            "complete": self.complete(),
        })
    }
}

/// Tables to export: selected and readable; others are reported skipped.
pub fn plan(o: &Opened, sel: &Selection, report: &mut Report) -> Vec<Table> {
    let b = &*o.backend;
    let mut out = Vec::new();
    for t in selected(b, sel) {
        report.tables_discovered += 1;
        match b.readable(t) {
            Ok(()) => out.push(t.clone()),
            Err(e) => {
                report
                    .warnings
                    .push(format!("{}: not extracted: {e}", t.name));
                report.skipped.push((t.name.clone(), e));
            }
        }
    }
    out
}

/// Unique file names for per-table outputs.
pub fn table_file_names(tables: &[Table], ext: &str) -> Vec<String> {
    let mut used = HashSet::new();
    tables
        .iter()
        .map(|t| {
            let base = component(&t.name);
            let mut n = base.clone();
            let mut k = 2;
            while !used.insert(n.to_lowercase()) {
                n = format!("{base}_{k}");
                k += 1;
            }
            format!("{n}.{ext}")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components() {
        assert_eq!(component("customers"), "customers");
        assert_ne!(component("a/b"), component("a_b"));
        assert!(component("a/b").starts_with("a_b-"));
        assert!(!component("..").starts_with('.'));
        assert!(component("CON").starts_with("CON-"));
        assert!(component("").starts_with("_-"));
        assert_eq!(component("顧客"), "顧客");
    }

    #[test]
    fn sql_values() {
        assert_eq!(
            sql_value(&Value::Text("it's".into()), &Blobs::Hex),
            "'it''s'"
        );
        assert_eq!(sql_value(&Value::Real(1.0), &Blobs::Hex), "1.0");
        assert_eq!(sql_value(&Value::Real(f64::INFINITY), &Blobs::Hex), "1e999");
        assert_eq!(sql_value(&Value::Blob(vec![1, 2]), &Blobs::Hex), "X'0102'");
        assert_eq!(
            sql_value(&Value::Text("a\0b".into()), &Blobs::Hex),
            "CAST(X'610062' AS TEXT)"
        );
    }
}
