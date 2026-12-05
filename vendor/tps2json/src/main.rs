//! tps2json -- read Clarion TopSpeed (.tps) files and export their tables,
//! schemas, keys and MEMO/BLOB values for porting (JSON, NDJSON, CSV, SQL).
//! Read-only.

mod bytes;
mod crypt;
mod encoding;
mod error;
mod output;
mod page;
mod schema;
mod sha256;
mod source;
mod tps;
mod value;
mod verify;

use clap::{Args, Parser, Subcommand};
use error::{Kind, TpsError};
use output::{Blobs, Conversions, Format, RowOptions};
use serde_json::{Value as J, json};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use tps::TpsFile;

const PROG: &str = "tps2json";

#[derive(Parser)]
#[command(
    name = "tps2json",
    version,
    about = "Read Clarion TopSpeed .tps files and export tables, schemas, keys and MEMO/BLOB values",
    long_about = "Read Clarion TopSpeed (.tps) database files -- every table in the file, field, \
MEMO/BLOB and key definitions, rows and MEMO/BLOB values -- and export them as JSON, NDJSON, CSV \
or SQL, without Clarion, TopScan or an ODBC driver. Files protected with a legacy OWNER password \
are read with the password. Read-only: the input file is never modified.\n\n\
Exit status: 0 success, 1 the file could not be read, 2 usage error, 3 verify found errors."
)]
struct Cli {
    /// Text encoding of strings, names and MEMOs (cp1252, cp850, cp437,
    /// cp932/shift_jis, cp1250..cp1258, utf-8, or any WHATWG label).
    /// TopSpeed files do not record it
    #[arg(long, short = 'e', global = true, default_value = "cp1252")]
    encoding: String,

    /// File holding the OWNER password of an encrypted file (first line).
    /// The TPS_PASSWORD environment variable is used when not given
    #[arg(long, global = true, value_name = "FILE")]
    password_file: Option<PathBuf>,

    /// Scan every page instead of walking the page tree (for damaged
    /// files). Results may be incomplete or contain stale rows
    #[arg(long, global = true)]
    recovery: bool,

    /// Columns (comma-separated names or labels) whose LONG values are
    /// Clarion standard dates (days since 1800-12-28): exported as
    /// YYYY-MM-DD, 0 as null. Never applied automatically
    #[arg(long, global = true, value_delimiter = ',', value_name = "COLUMNS")]
    clarion_date: Vec<String>,

    /// Columns whose LONG values are Clarion standard times (hundredths of
    /// a second since midnight + 1): exported as HH:MM:SS.cc, 0 as null
    #[arg(long, global = true, value_delimiter = ',', value_name = "COLUMNS")]
    clarion_time: Vec<String>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Args)]
struct RowArgs {
    /// Table to export when the file holds several (name or number)
    #[arg(long, short = 't')]
    table: Option<String>,

    /// Add the record number as "_recno" (Clarion POSITION; stable row id)
    #[arg(long)]
    recno: bool,

    /// Keep GROUPs as nested objects (DIM'd GROUPs as arrays of objects)
    /// instead of one column per field
    #[arg(long)]
    nested: bool,

    /// Leave out MEMO and BLOB columns (faster)
    #[arg(long)]
    no_memos: bool,

    /// BLOB values: omit (size only), hex, base64, or a directory to write
    /// them to (with a manifest.json per table: record, file, bytes, sha256)
    #[arg(long, default_value = "omit", value_name = "omit|hex|base64|DIR")]
    blobs: String,

    /// Stop after this many rows per table
    #[arg(long)]
    limit: Option<usize>,
}

impl RowArgs {
    fn options(&self, cli: &Cli) -> RowOptions {
        RowOptions {
            blobs: Blobs::parse(&self.blobs),
            recno: self.recno,
            nested: self.nested,
            memos: !self.no_memos,
            limit: self.limit,
            conv: conversions(cli),
        }
    }
}

fn conversions(cli: &Cli) -> Conversions {
    Conversions::new(&cli.clarion_date, &cli.clarion_time)
}

#[derive(Subcommand)]
enum Command {
    /// File summary: encryption, page tree, tables with row counts and key
    /// entry counts, warnings
    Info { file: PathBuf },

    /// Tables in the file: name, number, rows, fields, memos, keys
    Tables { file: PathBuf },

    /// Field, MEMO/BLOB and key definitions as JSON (every table, or
    /// --table), or SQLite DDL with --ddl sqlite
    Schema {
        file: PathBuf,
        /// Only this table (name or number)
        #[arg(long, short = 't')]
        table: Option<String>,
        /// Emit CREATE TABLE / CREATE INDEX DDL instead of JSON
        #[arg(long, value_name = "sqlite")]
        ddl: Option<String>,
        /// With --ddl: add an "_recno" INTEGER PRIMARY KEY column
        #[arg(long)]
        recno: bool,
    },

    /// Rows of one table
    Export {
        file: PathBuf,
        /// Output format; sql writes INSERT statements (pair with `schema --ddl sqlite`)
        #[arg(long, short = 'f', value_enum, default_value_t = Format::Json)]
        format: Format,
        #[command(flatten)]
        rows: RowArgs,
        /// Output file (default: stdout)
        #[arg(long, short = 'o')]
        output: Option<PathBuf>,
    },

    /// Every table of the given files/directories as one JSON document:
    /// {"tables": [{"table", "file", "number", "schema", "rows"}]}
    Dump {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Descend into subdirectories
        #[arg(long, short = 'r')]
        recursive: bool,
        /// Schemas and counts only, no rows
        #[arg(long)]
        no_rows: bool,
        #[command(flatten)]
        rows: RowArgs,
        /// Output file (default: stdout)
        #[arg(long, short = 'o')]
        output: Option<PathBuf>,
    },

    /// Structural check (header, pages, page tree order, keys vs rows,
    /// MEMO/BLOB completeness, value decoding) as a JSON report; exit 3 on errors
    Verify { file: PathBuf },

    /// Low-level view of one page, or of one row with its raw bytes
    Inspect {
        file: PathBuf,
        /// Page number
        #[arg(long, conflicts_with_all = ["offset", "record"])]
        page: Option<u32>,
        /// Absolute file offset of a page (decimal or 0x hex)
        #[arg(long, conflicts_with = "record")]
        offset: Option<String>,
        /// Record number of a row (with --table when the file has several)
        #[arg(long)]
        record: Option<u32>,
        #[arg(long, short = 't')]
        table: Option<String>,
        /// Show complete record bytes instead of the first 64
        #[arg(long)]
        full: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{PROG}: {e}");
            ExitCode::from(if e.kind == Kind::Usage { 2 } else { 1 })
        }
    }
}

fn io_err(e: std::io::Error) -> TpsError {
    TpsError::from(e)
}

fn writer(path: &Option<PathBuf>) -> Result<Box<dyn Write>, TpsError> {
    Ok(match path {
        Some(p) => {
            Box::new(BufWriter::new(std::fs::File::create(p).map_err(|e| {
                TpsError::new(Kind::Io, format!("{}: {e}", p.display()))
            })?))
        }
        None => Box::new(BufWriter::new(std::io::stdout().lock())),
    })
}

fn print_json(v: &J) -> Result<(), TpsError> {
    let mut out = std::io::stdout().lock();
    serde_json::to_writer_pretty(&mut out, v)
        .map_err(|e| TpsError::new(Kind::Io, e.to_string()))?;
    writeln!(out).map_err(io_err)
}

fn password(cli: &Cli, enc: &encoding::TextEncoding) -> Result<Option<Vec<u8>>, TpsError> {
    let text = match &cli.password_file {
        Some(p) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Ok(m) = std::fs::metadata(p)
                    && m.permissions().mode() & 0o077 != 0
                {
                    eprintln!(
                        "{PROG}: warning: {} is readable by other users; restrict it (chmod 600)",
                        p.display()
                    );
                }
            }
            let s = std::fs::read(p)
                .map_err(|e| TpsError::new(Kind::Io, format!("{}: {e}", p.display())))?;
            let s = String::from_utf8_lossy(&s).into_owned();
            Some(s.lines().next().unwrap_or("").to_string())
        }
        None => std::env::var("TPS_PASSWORD").ok(),
    };
    Ok(text.map(|t| enc.encode(&t)))
}

fn open(cli: &Cli, path: &Path) -> Result<TpsFile, TpsError> {
    let enc = encoding::from_name(&cli.encoding).ok_or_else(|| {
        TpsError::new(
            Kind::Usage,
            format!(
                "unknown encoding {} (try cp1252, cp850, cp437, cp932, utf-8)",
                cli.encoding
            ),
        )
    })?;
    let pw = password(cli, &enc)?;
    TpsFile::open(path, enc, pw.as_deref(), cli.recovery)
        .map_err(|e| TpsError::new(e.kind, format!("{}: {}", path.display(), e.msg)))
}

fn collect(paths: &[PathBuf], recursive: bool) -> Result<Vec<PathBuf>, TpsError> {
    let mut out = Vec::new();
    for p in paths {
        if p.is_dir() {
            let mut entries: Vec<PathBuf> = std::fs::read_dir(p)
                .map_err(|e| TpsError::new(Kind::Io, format!("{}: {e}", p.display())))?
                .flatten()
                .map(|e| e.path())
                .collect();
            entries.sort();
            for e in entries {
                if e.is_dir() {
                    if recursive {
                        out.extend(collect(&[e], true)?);
                    }
                } else if e.extension().is_some_and(|x| x.eq_ignore_ascii_case("tps")) {
                    out.push(e);
                }
            }
        } else {
            out.push(p.clone());
        }
    }
    Ok(out)
}

fn parse_offset(s: &str) -> Result<u64, TpsError> {
    let r = match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(h) => u64::from_str_radix(h, 16),
        None => s.parse(),
    };
    r.map_err(|_| TpsError::new(Kind::Usage, format!("bad offset {s}")))
}

fn shown(b: &[u8], full: bool) -> J {
    if full || b.len() <= 64 {
        json!(bytes::hex(b))
    } else {
        json!(format!("{}...", bytes::hex(&b[..64])))
    }
}

fn kind_json(k: page::RecKind) -> J {
    use page::RecKind::*;
    match k {
        Empty => json!({"type": "empty"}),
        TableName { table } => json!({"type": "tableName", "table": table}),
        Data { table, recno } => json!({"type": "data", "table": table, "record": recno}),
        Metadata { table, about } => {
            json!({"type": "metadata", "table": table, "about": format!("0x{about:02X}")})
        }
        TableDef { table, block } => {
            json!({"type": "tableDefinition", "table": table, "block": block})
        }
        Locale { table } => json!({"type": "locale", "table": table}),
        Memo {
            table,
            recno,
            memo,
            seq,
        } => {
            json!({"type": "memo", "table": table, "record": recno, "memo": memo, "sequence": seq})
        }
        Index {
            table,
            index,
            recno,
        } => json!({"type": "key", "table": table, "key": index, "record": recno}),
        Unknown { typ } => {
            json!({"type": "unknown", "typeByte": typ.map(|t| format!("0x{t:02X}"))})
        }
    }
}

fn inspect_page(f: &mut TpsFile, n: u32, full: bool) -> Result<J, TpsError> {
    let p = page::read_page(&mut f.src, n)?;
    let h = &p.hdr;
    Ok(json!({
        "page": n,
        "offset": format!("0x{:x}", h.offset),
        "storedSize": h.size,
        "unpackedSize": h.unpacked,
        "expandedSize": h.expanded,
        "compressed": h.compressed(),
        "level": h.level,
        "recordCount": h.count,
        "inTree": if f.recovery { J::Null } else { json!(f.reachable.contains(&n)) },
        "children": if h.level > 0 { json!(p.children) } else { J::Null },
        "trailingBytes": p.trailing,
        "records": p.records.iter().enumerate().map(|(i, r)| json!({
            "index": i,
            "length": r.bytes.len(),
            "keyLength": r.header_len,
            "kind": kind_json(r.kind()),
            "key": shown(r.key(), full),
            "payload": shown(r.payload(), full),
        })).collect::<Vec<_>>(),
    }))
}

fn run(cli: &Cli) -> Result<ExitCode, TpsError> {
    match &cli.command {
        Command::Info { file } => {
            let f = open(cli, file)?;
            print_json(&output::info_json(&f))?;
        }
        Command::Tables { file } => {
            let f = open(cli, file)?;
            let v: Vec<J> = f
                .tables
                .iter()
                .map(|t| {
                    let d = t.def.as_ref();
                    json!({
                        "name": f.table_name(t),
                        "number": t.number,
                        "rows": t.rows,
                        "fields": d.map(|d| d.fields.len()),
                        "memos": d.map(|d| d.memos.len()),
                        "keys": d.map(|d| d.keys.len()),
                        "readable": d.is_some(),
                    })
                })
                .collect();
            print_json(&J::Array(v))?;
            output::report(PROG, file, &f.diags, 20);
        }
        Command::Schema {
            file,
            table,
            ddl,
            recno,
        } => {
            let f = open(cli, file)?;
            let tables = match table {
                Some(_) => vec![f.find_table(table.as_deref())?],
                None => f.defined_tables(),
            };
            match ddl.as_deref() {
                None if table.is_some() => print_json(&output::schema_json(&f, tables[0]))?,
                None => print_json(&json!({
                    "file": file.display().to_string(),
                    "tables": tables.iter().map(|&i| output::schema_json(&f, i)).collect::<Vec<_>>(),
                }))?,
                Some("sqlite") => {
                    for &i in &tables {
                        print!("{}", output::sqlite_ddl(&f, i, *recno, &conversions(cli)));
                    }
                }
                Some(other) => {
                    return Err(TpsError::new(
                        Kind::Usage,
                        format!("unsupported --ddl dialect {other} (supported: sqlite)"),
                    ));
                }
            }
            output::report(PROG, file, &f.diags, 20);
        }
        Command::Export {
            file,
            format,
            rows,
            output: out_path,
        } => {
            let mut f = open(cli, file)?;
            let ti = f.find_table(rows.table.as_deref())?;
            let o = rows.options(cli);
            let mut out = writer(out_path)?;
            let diags = output::write_rows(&mut f, ti, *format, &o, &mut out)?;
            if *format == Format::Json {
                writeln!(out).map_err(io_err)?;
            }
            out.flush().map_err(io_err)?;
            let mut all = f.diags.clone();
            all.extend(diags);
            output::report(PROG, file, &all, 50);
        }
        Command::Dump {
            paths,
            recursive,
            no_rows,
            rows,
            output: out_path,
        } => {
            let files = collect(paths, *recursive)?;
            if files.is_empty() {
                return Err(TpsError::new(Kind::Usage, "no .tps files found"));
            }
            let o = rows.options(cli);
            let mut out = writer(out_path)?;
            write!(out, "{{\"tables\": [").map_err(io_err)?;
            let mut first = true;
            for p in &files {
                let mut f = match open(cli, p) {
                    Ok(f) => f,
                    Err(e) => {
                        write!(
                            out,
                            "{}\n{}",
                            if first { "" } else { "," },
                            json!({ "file": p.display().to_string(), "error": e.msg, "code": e.kind.code() })
                        )
                        .map_err(io_err)?;
                        first = false;
                        continue;
                    }
                };
                let wanted = match &rows.table {
                    Some(t) => match f.find_table(Some(t)) {
                        Ok(i) => vec![i],
                        Err(_) => vec![],
                    },
                    None => f.defined_tables(),
                };
                let mut diags = Vec::new();
                for ti in wanted {
                    let schema = output::schema_json(&f, ti);
                    write!(
                        out,
                        "{}\n{{\"table\": {}, \"file\": {}, \"number\": {}, \"schema\": {}, \"rows\": ",
                        if first { "" } else { "," },
                        json!(f.table_name(&f.tables[ti])),
                        json!(p.display().to_string()),
                        f.tables[ti].number,
                        schema
                    )
                    .map_err(io_err)?;
                    first = false;
                    if *no_rows {
                        write!(out, "null").map_err(io_err)?;
                    } else {
                        diags.extend(output::write_rows(&mut f, ti, Format::Json, &o, &mut out)?);
                    }
                    write!(out, "}}").map_err(io_err)?;
                }
                let mut all = f.diags.clone();
                all.extend(diags);
                output::report(PROG, p, &all, 20);
            }
            writeln!(out, "\n]}}").map_err(io_err)?;
            out.flush().map_err(io_err)?;
        }
        Command::Verify { file } => {
            let mut f = open(cli, file)?;
            let report = verify::verify(&mut f)?;
            let ok = report["ok"].as_bool().unwrap_or(false);
            print_json(&report)?;
            if !ok {
                return Ok(ExitCode::from(3));
            }
        }
        Command::Inspect {
            file,
            page,
            offset,
            record,
            table,
            full,
        } => {
            let mut f = open(cli, file)?;
            if let Some(off) = offset {
                let o = parse_offset(off)?;
                let n = source::page_number(o).ok_or_else(|| {
                    TpsError::new(
                        Kind::Usage,
                        format!("0x{o:x} is not a page boundary (0x200 + n * 0x100)"),
                    )
                })?;
                print_json(&inspect_page(&mut f, n, *full)?)?;
            } else if let Some(n) = page {
                print_json(&inspect_page(&mut f, *n, *full)?)?;
            } else if let Some(want) = record {
                let ti = f.find_table(table.as_deref())?;
                let def = f.tables[ti].def.clone().expect("defined");
                let layout = output::Layout::new(&def);
                let o = RowOptions {
                    blobs: Blobs::Base64,
                    recno: true,
                    nested: true,
                    memos: true,
                    limit: None,
                    conv: conversions(cli),
                };
                let mut found = None;
                let mut diags = Vec::new();
                f.rows(ti, |f, recno, payload| {
                    if recno != *want {
                        return Ok(true);
                    }
                    let row = output::decode_row(
                        f, ti, &layout, &o, recno, payload, &mut None, &mut diags,
                    )?;
                    found = Some(json!({
                        "table": f.table_name(&f.tables[ti]),
                        "record": recno,
                        "payloadLength": payload.len(),
                        "payload": shown(payload, true),
                        "values": output::row_json(&row, &o),
                        "warnings": diags.iter().map(|d| d.to_json()).collect::<Vec<_>>(),
                    }));
                    Ok(false)
                })?;
                match found {
                    Some(j) => print_json(&j)?,
                    None => {
                        return Err(TpsError::new(
                            Kind::Usage,
                            format!("no row with record number {want}"),
                        ));
                    }
                }
            } else {
                return Err(TpsError::new(
                    Kind::Usage,
                    "inspect needs --page, --offset or --record",
                ));
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}
