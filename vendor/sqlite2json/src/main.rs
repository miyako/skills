//! sqlite2json -- read SQLite databases and export their structure and
//! content for porting (JSON, NDJSON, CSV, SQL). Read-only.

use clap::{Args, Parser, Subcommand};
use serde_json::{Value as J, json};
use sqlite2json::backend::{self, BackendChoice, Opened, Options, WalMode};
use sqlite2json::model::Table;
use sqlite2json::output::{self, Blobs, Format, Report, RowOptions, Selection};
use sqlite2json::raw::btree::Limits;
use sqlite2json::text::{self, TextPolicy};
use sqlite2json::{detect, profile};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Exit code when the output was written but is known to be incomplete
/// (tables skipped, damaged B-trees, unreadable records), or when
/// `verify` found a problem.
const INCOMPLETE: u8 = 2;

#[derive(Parser)]
#[command(
    name = "sqlite2json",
    version,
    about = "Read SQLite databases (with -wal / -journal sidecars) and export schema and rows",
    long_about = "Read SQLite 3 database files and export their schema (tables, columns, keys, \
indexes, foreign keys, views, triggers, original SQL) and rows as JSON, NDJSON, CSV or SQL. \
Files are recognised by their header, not their extension. Two backends: the SQLite engine \
bundled into this binary (default) and an independent parser of the file format (--backend raw). \
Committed transactions in a -wal file are included. Read-only: source files are never modified."
)]
struct Cli {
    #[command(flatten)]
    global: Global,

    #[command(subcommand)]
    command: Command,
}

#[derive(Args)]
struct Global {
    /// Reader: auto (engine, raw parser if the engine cannot open the
    /// file), engine, or raw
    #[arg(long, short = 'b', value_enum, default_value_t = BackendChoice::Auto, global = true)]
    backend: BackendChoice,

    /// Write-ahead log handling: auto (apply committed transactions),
    /// ignore (main file only), require (fail without a valid WAL)
    #[arg(long, value_enum, default_value_t = WalMode::Auto, global = true)]
    wal: WalMode,

    /// Engine: read a WAL database in place instead of from a private copy
    /// (SQLite may then create a -shm file beside it)
    #[arg(long, global = true)]
    in_place: bool,

    /// Engine: apply a possibly hot rollback journal to a private copy
    /// before reading (never to the original)
    #[arg(long, global = true)]
    recover_journal: bool,

    /// Text that is not valid in the database encoding: lossy (U+FFFD),
    /// strict (error), preserve ({"invalid", "raw"})
    #[arg(long, value_enum, default_value_t = TextPolicy::Lossy, global = true)]
    text: TextPolicy,

    /// Decode TEXT values that are not valid UTF-8 with this encoding
    /// (legacy data: cp932/shift_jis, cp1252, gbk, big5, euc-kr ...)
    #[arg(long, value_name = "NAME", global = true)]
    fallback_encoding: Option<String>,

    /// Raw backend: stop at the first structural error instead of
    /// skipping the damaged part
    #[arg(long, global = true)]
    strict: bool,

    /// Raw backend: maximum B-tree depth
    #[arg(long, default_value_t = 64, global = true)]
    max_depth: u32,

    /// Raw backend: maximum number of B-tree pages read
    #[arg(long, global = true)]
    max_pages: Option<u64>,

    /// Raw backend: maximum size of one record payload in bytes
    #[arg(long, default_value_t = 2_147_483_647, global = true)]
    max_payload: u64,

    /// Do not print warnings on stderr
    #[arg(long, short = 'q', global = true)]
    quiet: bool,
}

#[derive(Args, Clone)]
struct SelectArgs {
    /// Only this table (repeatable; case-insensitive)
    #[arg(long = "table", short = 't', value_name = "NAME")]
    tables: Vec<String>,

    /// Skip this table (repeatable)
    #[arg(long = "exclude-table", short = 'x', value_name = "NAME")]
    exclude: Vec<String>,

    /// Also include sqlite_sequence, sqlite_stat* and the shadow tables of
    /// virtual tables
    #[arg(long)]
    include_internal: bool,
}

impl SelectArgs {
    fn selection(&self) -> Selection {
        Selection {
            tables: self.tables.clone(),
            exclude: self.exclude.clone(),
            include_internal: self.include_internal,
        }
    }
}

#[derive(Args, Clone)]
struct RowArgs {
    /// BLOB values: omit (size only), hex, base64, or a directory to write
    /// them to (default: omit in JSON, hex in CSV, literals in SQL)
    #[arg(long, value_name = "omit|hex|base64|DIR")]
    blobs: Option<String>,

    /// Add "_rowid", the rowid of each row (rowid tables)
    #[arg(long)]
    rowid: bool,

    /// Stop after this many rows per table
    #[arg(long)]
    limit: Option<u64>,

    /// CSV field delimiter
    #[arg(long, default_value_t = ',')]
    delimiter: char,

    /// CSV text for NULL
    #[arg(long, default_value = "")]
    null: String,
}

impl RowArgs {
    fn options(&self) -> RowOptions {
        RowOptions {
            blobs: self.blobs.as_deref().map(Blobs::parse),
            rowid: self.rowid,
            limit: self.limit,
            delimiter: self.delimiter,
            null: self.null.clone(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum DumpFormat {
    /// One JSON document
    Json,
    /// One JSON object per line ("record": database, table, row, view, trigger, report)
    #[value(alias = "jsonl")]
    Ndjson,
    /// An SQL script that recreates the database
    Sql,
}

#[derive(Subcommand)]
enum Command {
    /// Header, sidecars (-wal, -shm, -journal), how the database was read,
    /// object counts, tables with row counts, warnings
    #[command(visible_alias = "inspect")]
    Info {
        /// Database file ("-" for stdin)
        file: PathBuf,
        #[command(flatten)]
        select: SelectArgs,
        /// Do not count rows (faster on large databases)
        #[arg(long)]
        no_count: bool,
    },

    /// Tables, columns, keys, indexes, foreign keys, views and triggers as
    /// JSON, or the original SQL with --ddl sqlite
    Schema {
        file: PathBuf,
        #[command(flatten)]
        select: SelectArgs,
        /// Emit the original CREATE statements instead of JSON
        #[arg(long, value_name = "sqlite")]
        ddl: Option<String>,
    },

    /// Rows of one table to a file or stdout, or of several tables to a
    /// directory (one file per table; a JSON report goes to stdout)
    #[command(visible_alias = "extract")]
    Export {
        file: PathBuf,
        #[command(flatten)]
        select: SelectArgs,
        /// Output format
        #[arg(long, short = 'f', value_enum, default_value_t = Format::Json)]
        format: Format,
        #[command(flatten)]
        rows: RowArgs,
        /// Output file ("-" or none: stdout), or a directory for several tables
        #[arg(long, short = 'o')]
        output: Option<PathBuf>,
        /// Also write the extraction report (JSON) to this file
        #[arg(long)]
        report: Option<PathBuf>,
    },

    /// The whole database as one document: schema, rows, views, triggers
    /// and the extraction report (JSON, NDJSON, or an SQL script)
    Dump {
        file: PathBuf,
        #[command(flatten)]
        select: SelectArgs,
        #[arg(long, short = 'f', value_enum, default_value_t = DumpFormat::Json)]
        format: DumpFormat,
        /// Schema and counts only, no rows
        #[arg(long)]
        no_rows: bool,
        #[command(flatten)]
        rows: RowArgs,
        /// Output file (default: stdout)
        #[arg(long, short = 'o')]
        output: Option<PathBuf>,
    },

    /// What each column actually stores: storage classes, ranges, text
    /// lengths, date-like text, BLOB formats (to choose 4D field types)
    Profile {
        file: PathBuf,
        #[command(flatten)]
        select: SelectArgs,
        /// Read at most this many rows per table
        #[arg(long)]
        limit: Option<u64>,
    },

    /// Read-only integrity check with both readers (or --backend engine /
    /// raw): SQLite integrity_check and foreign_key_check, and the raw
    /// parser's B-tree, record, freelist, WAL and page checks; exit 2 on
    /// a problem
    Verify { file: PathBuf },

    /// Find SQLite databases in directories by their header (any
    /// extension) and summarise each
    Scan {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Descend into subdirectories
        #[arg(long, short = 'r')]
        recursive: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(code) => ExitCode::from(code),
        // The reader of stdout went away (`| head`): stop quietly.
        Err(e) if e.contains("Broken pipe") || e.contains("os error 32") => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("sqlite2json: {e}");
            ExitCode::FAILURE
        }
    }
}

fn options(g: &Global) -> Result<Options, String> {
    Ok(Options {
        backend: g.backend,
        wal: g.wal,
        in_place: g.in_place,
        recover_journal: g.recover_journal,
        text: g.text,
        fallback: g
            .fallback_encoding
            .as_deref()
            .map(text::lookup_encoding)
            .transpose()?,
        limits: Limits {
            max_depth: g.max_depth,
            max_pages: g.max_pages.unwrap_or(u64::MAX),
            max_payload: g.max_payload,
        },
        strict: g.strict,
    })
}

fn writer(path: &Option<PathBuf>) -> Result<Box<dyn Write>, String> {
    Ok(match path {
        Some(p) if p.as_os_str() != "-" => Box::new(BufWriter::new(
            std::fs::File::create(p).map_err(|e| format!("{}: {e}", p.display()))?,
        )),
        _ => Box::new(BufWriter::new(std::io::stdout().lock())),
    })
}

fn print_json(v: &J) -> Result<(), String> {
    let mut out = std::io::stdout().lock();
    serde_json::to_writer_pretty(&mut out, v).map_err(|e| e.to_string())?;
    writeln!(out).map_err(|e| e.to_string())
}

struct Ctx {
    quiet: bool,
}

impl Ctx {
    fn warn(&self, file: &Path, w: &str) {
        if !self.quiet {
            eprintln!("sqlite2json: warning: {}: {w}", file.display());
        }
    }
}

/// Refuses outputs that would overwrite the database or its sidecars.
fn guard_output(db: &Path, out: &Option<PathBuf>) -> Result<(), String> {
    let Some(o) = out.as_ref().filter(|p| p.as_os_str() != "-") else {
        return Ok(());
    };
    if db.as_os_str() == "-" {
        return Ok(());
    }
    let canon = |p: &Path| std::fs::canonicalize(p).ok();
    let target = canon(o);
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let mut s = db.as_os_str().to_os_string();
        s.push(suffix);
        let p = PathBuf::from(s);
        if target.is_some() && canon(&p) == target {
            return Err(format!(
                "refusing to write to {}: it is the database or one of its sidecars",
                o.display()
            ));
        }
    }
    Ok(())
}

fn open(g: &Global, ctx: &Ctx, file: &Path) -> Result<Opened, String> {
    let o = backend::open(file, &options(g)?)?;
    for n in &o.notes {
        ctx.warn(file, n);
    }
    Ok(o)
}

fn run(cli: &Cli) -> Result<u8, String> {
    let g = &cli.global;
    let ctx = Ctx { quiet: g.quiet };
    match &cli.command {
        Command::Info {
            file,
            select,
            no_count,
        } => {
            let mut o = open(g, &ctx, file)?;
            let sel = select.selection();
            check_missing(&o, &sel)?;
            print_json(&output::info_json(&mut o, &sel, !no_count))?;
            Ok(0)
        }
        Command::Schema { file, select, ddl } => {
            let mut o = open(g, &ctx, file)?;
            let sel = select.selection();
            check_missing(&o, &sel)?;
            match ddl.as_deref() {
                None => print_json(&output::schema_json(&o, &sel))?,
                Some("sqlite") => print!("{}", output::sqlite_ddl(&o, &sel)),
                Some(other) => {
                    return Err(format!(
                        "unsupported --ddl dialect {other} (supported: sqlite)"
                    ));
                }
            }
            for w in o.backend.take_warnings() {
                ctx.warn(file, &w);
            }
            Ok(0)
        }
        Command::Export {
            file,
            select,
            format,
            rows,
            output,
            report,
        } => export(
            g,
            &ctx,
            file,
            &select.selection(),
            *format,
            &rows.options(),
            output,
            report,
        ),
        Command::Dump {
            file,
            select,
            format,
            no_rows,
            rows,
            output,
        } => {
            guard_output(file, output)?;
            let mut o = open(g, &ctx, file)?;
            let sel = select.selection();
            check_missing(&o, &sel)?;
            let mut out = writer(output)?;
            let report = match format {
                DumpFormat::Json => dump_json(&mut o, &sel, *no_rows, &rows.options(), &mut out)?,
                DumpFormat::Ndjson => {
                    dump_ndjson(&mut o, &sel, *no_rows, &rows.options(), &mut out)?
                }
                DumpFormat::Sql => dump_sql(&mut o, &sel, *no_rows, &rows.options(), &mut out)?,
            };
            out.flush().map_err(|e| e.to_string())?;
            for w in &report.warnings {
                ctx.warn(file, w);
            }
            Ok(if report.complete() { 0 } else { INCOMPLETE })
        }
        Command::Profile {
            file,
            select,
            limit,
        } => {
            let mut o = open(g, &ctx, file)?;
            let sel = select.selection();
            check_missing(&o, &sel)?;
            let mut report = Report::default();
            let tables = output::plan(&o, &sel, &mut report);
            let mut list = Vec::new();
            for t in &tables {
                let (j, w) = profile::profile_table(&mut *o.backend, t, *limit)?;
                if j["complete"] == false {
                    report.incomplete.push(t.name.clone());
                }
                report.warnings.extend(w);
                list.push(j);
            }
            report.warnings.extend(o.backend.take_warnings());
            for w in &report.warnings {
                ctx.warn(file, w);
            }
            print_json(&json!({
                "file": o.detection.path.display().to_string(),
                "backend": o.backend.kind(),
                "tables": list,
                "skipped": report.skipped.iter().map(|(n, r)| json!({"name": n, "reason": r})).collect::<Vec<_>>(),
            }))?;
            Ok(if report.complete() { 0 } else { INCOMPLETE })
        }
        Command::Verify { file } => verify(g, &ctx, file),
        Command::Scan { paths, recursive } => scan(g, paths, *recursive),
    }
}

fn check_missing(o: &Opened, sel: &Selection) -> Result<(), String> {
    let missing = sel.missing(&*o.backend);
    if missing.is_empty() {
        return Ok(());
    }
    let names: Vec<&str> = o
        .backend
        .schema()
        .tables
        .iter()
        .map(|t| t.name.as_str())
        .collect();
    Err(format!(
        "no table named {} (tables: {})",
        missing.join(", "),
        names.join(", ")
    ))
}

#[allow(clippy::too_many_arguments)]
fn export(
    g: &Global,
    ctx: &Ctx,
    file: &Path,
    sel: &Selection,
    format: Format,
    ro: &RowOptions,
    output: &Option<PathBuf>,
    report_path: &Option<PathBuf>,
) -> Result<u8, String> {
    guard_output(file, output)?;
    let mut o = open(g, ctx, file)?;
    check_missing(&o, sel)?;
    let mut report = Report::default();
    let tables = output::plan(&o, sel, &mut report);
    let to_dir = output.as_ref().is_some_and(|p| {
        p.as_os_str() != "-"
            && (p.is_dir()
                || p.to_string_lossy().ends_with(['/', '\\'])
                || tables.len() + report.skipped.len() > 1)
    });
    if !to_dir {
        if tables.len() + report.skipped.len() > 1 {
            let names: Vec<&str> = tables.iter().map(|t| t.name.as_str()).collect();
            return Err(format!(
                "{} tables ({}): name one with --table, give --output DIR for one file per \
                 table, or use `dump` for one document",
                names.len(),
                names.join(", ")
            ));
        }
        let Some(t) = tables.first() else {
            if let Some((n, r)) = report.skipped.first() {
                return Err(format!("{n}: {r}"));
            }
            return Err("the database has no tables".into());
        };
        let mut out = writer(output)?;
        let r = output::write_rows(&mut *o.backend, t, format, ro, &mut out)?;
        out.flush().map_err(|e| e.to_string())?;
        report.add(t, &r);
        report.outputs.push((
            t.name.clone(),
            output
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or("-".into()),
            r.stats.rows,
        ));
    } else {
        let dir = output.as_ref().unwrap();
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let names = output::table_file_names(&tables, format.extension());
        for (t, name) in tables.iter().zip(names) {
            let target = dir.join(&name);
            let res = (|| {
                let mut out = writer(&Some(target.clone()))?;
                let r = output::write_rows(&mut *o.backend, t, format, ro, &mut out)?;
                out.flush().map_err(|e| e.to_string())?;
                Ok::<_, String>(r)
            })();
            match res {
                Ok(r) => {
                    report.add(t, &r);
                    report.outputs.push((
                        t.name.clone(),
                        target.display().to_string(),
                        r.stats.rows,
                    ));
                }
                Err(e) => {
                    report.errors.push(format!("{}: {e}", t.name));
                    report.incomplete.push(t.name.clone());
                }
            }
        }
    }
    report.warnings.extend(o.detection.warnings.iter().cloned());
    report.warnings.extend(o.backend.take_warnings());
    for w in report.warnings.iter().chain(&report.errors) {
        ctx.warn(file, w);
    }
    let rj = report.json(&o);
    if let Some(p) = report_path {
        std::fs::write(p, serde_json::to_string_pretty(&rj).unwrap() + "\n")
            .map_err(|e| format!("{}: {e}", p.display()))?;
    }
    if to_dir {
        print_json(&rj)?;
    }
    Ok(if report.complete() { 0 } else { INCOMPLETE })
}

fn dump_tables(o: &Opened, sel: &Selection, report: &mut Report) -> Vec<Table> {
    output::plan(o, sel, report)
}

fn dump_json(
    o: &mut Opened,
    sel: &Selection,
    no_rows: bool,
    ro: &RowOptions,
    out: &mut dyn Write,
) -> Result<Report, String> {
    let io = |e: std::io::Error| e.to_string();
    let mut report = Report::default();
    let tables = dump_tables(o, sel, &mut report);
    let info = output::info_json(o, sel, no_rows);
    let mut warnings: Vec<String> = info["warnings"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|w| w.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let mut info = info;
    if let Some(m) = info.as_object_mut() {
        m.remove("warnings");
        m.remove("tables");
    }
    write!(out, "{{\"database\": {info},\n\"tables\": [").map_err(io)?;
    for (k, t) in tables.iter().enumerate() {
        write!(
            out,
            "{}\n{{\"name\": {}, \"schema\": {}, \"rows\": ",
            if k > 0 { "," } else { "" },
            json!(t.name),
            output::table_json(t)
        )
        .map_err(io)?;
        if no_rows {
            let n = o.backend.count(t).map(|n| json!(n)).unwrap_or(J::Null);
            write!(out, "null, \"rowCount\": {n}}}").map_err(io)?;
            report.tables_extracted += 1;
        } else {
            let r = output::write_rows(&mut *o.backend, t, Format::Json, ro, out)?;
            write!(
                out,
                ", \"rowCount\": {}, \"complete\": {}}}",
                r.stats.rows,
                r.stats.complete()
            )
            .map_err(io)?;
            report.add(t, &r);
        }
    }
    let s = o.backend.schema();
    let views = json!(
        s.views
            .iter()
            .map(|v| json!({"name": v.name, "sql": v.sql}))
            .collect::<Vec<_>>()
    );
    let triggers = json!(
        s.triggers
            .iter()
            .map(|t| json!({"name": t.name, "table": t.table, "sql": t.sql}))
            .collect::<Vec<_>>()
    );
    warnings.append(&mut report.warnings);
    warnings.extend(o.backend.take_warnings());
    report.warnings = warnings;
    writeln!(
        out,
        "\n],\n\"views\": {views},\n\"triggers\": {triggers},\n\"report\": {}}}",
        report.json(o)
    )
    .map_err(io)?;
    Ok(report)
}

/// Wraps each line written by the NDJSON row writer as a "row" record.
struct RowLines<'a> {
    out: &'a mut dyn Write,
    prefix: String,
    buf: Vec<u8>,
}

impl Write for RowLines<'_> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        for &c in b {
            if c == b'\n' {
                self.out.write_all(self.prefix.as_bytes())?;
                self.out.write_all(&self.buf)?;
                self.out.write_all(b"}\n")?;
                self.buf.clear();
            } else {
                self.buf.push(c);
            }
        }
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.out.flush()
    }
}

fn dump_ndjson(
    o: &mut Opened,
    sel: &Selection,
    no_rows: bool,
    ro: &RowOptions,
    out: &mut dyn Write,
) -> Result<Report, String> {
    let io = |e: std::io::Error| e.to_string();
    let mut report = Report::default();
    let tables = dump_tables(o, sel, &mut report);
    let mut info = output::info_json(o, sel, false);
    let mut warnings: Vec<String> = info["warnings"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|w| w.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    if let Some(m) = info.as_object_mut() {
        m.remove("warnings");
        m.remove("tables");
    }
    writeln!(out, "{}", json!({"record": "database", "database": info})).map_err(io)?;
    for t in &tables {
        writeln!(
            out,
            "{}",
            json!({"record": "table", "table": output::table_json(t)})
        )
        .map_err(io)?;
        if !no_rows {
            let mut w = RowLines {
                out: &mut *out,
                prefix: format!("{{\"record\":\"row\",\"table\":{},\"row\":", json!(t.name)),
                buf: Vec::new(),
            };
            let r = output::write_rows(&mut *o.backend, t, Format::Ndjson, ro, &mut w)?;
            report.add(t, &r);
        } else {
            report.tables_extracted += 1;
        }
    }
    let s = o.backend.schema();
    for v in &s.views {
        writeln!(
            out,
            "{}",
            json!({"record": "view", "name": v.name, "sql": v.sql})
        )
        .map_err(io)?;
    }
    for t in &s.triggers {
        writeln!(
            out,
            "{}",
            json!({"record": "trigger", "name": t.name, "table": t.table, "sql": t.sql})
        )
        .map_err(io)?;
    }
    warnings.append(&mut report.warnings);
    warnings.extend(o.backend.take_warnings());
    report.warnings = warnings;
    writeln!(
        out,
        "{}",
        json!({"record": "report", "report": report.json(o)})
    )
    .map_err(io)?;
    Ok(report)
}

fn dump_sql(
    o: &mut Opened,
    sel: &Selection,
    no_rows: bool,
    ro: &RowOptions,
    out: &mut dyn Write,
) -> Result<Report, String> {
    let io = |e: std::io::Error| e.to_string();
    let mut report = Report::default();
    // Shadow tables are recreated by CREATE VIRTUAL TABLE and filled by
    // inserting into the virtual table; internal tables are SQLite's own.
    let sel_core = Selection {
        include_internal: false,
        ..sel.clone()
    };
    let tables = dump_tables(o, &sel_core, &mut report);
    writeln!(
        out,
        "-- sqlite2json {} dump of {} ({} backend)\nPRAGMA foreign_keys=OFF;\nBEGIN TRANSACTION;",
        env!("CARGO_PKG_VERSION"),
        o.detection.path.display(),
        o.backend.kind()
    )
    .map_err(io)?;
    let schema = o.backend.schema().clone();
    for t in &tables {
        if let Some(sql) = &t.sql {
            writeln!(out, "{sql};").map_err(io)?;
        }
        if !no_rows {
            let r = output::write_rows(&mut *o.backend, t, Format::Sql, ro, out)?;
            report.add(t, &r);
        }
    }
    for (name, reason) in &report.skipped {
        if let Some(t) = schema.table(name)
            && let Some(sql) = &t.sql
        {
            writeln!(out, "-- rows not extracted ({reason})\n{sql};").map_err(io)?;
        }
    }
    let seq: Vec<&Table> = tables.iter().filter(|t| t.sequence.is_some()).collect();
    if !seq.is_empty() {
        writeln!(out, "DELETE FROM sqlite_sequence;").map_err(io)?;
        for t in seq {
            writeln!(
                out,
                "INSERT INTO sqlite_sequence(name, seq) VALUES({}, {});",
                output::sql_value(
                    &sqlite2json::model::Value::Text(t.name.clone()),
                    &Blobs::Hex
                ),
                t.sequence.unwrap_or(0)
            )
            .map_err(io)?;
        }
    }
    for t in &tables {
        for ix in &t.indexes {
            if let Some(sql) = &ix.sql {
                writeln!(out, "{sql};").map_err(io)?;
            }
        }
    }
    if sel.tables.is_empty() {
        for v in &schema.views {
            if let Some(sql) = &v.sql {
                writeln!(out, "{sql};").map_err(io)?;
            }
        }
    }
    for tr in &schema.triggers {
        if tables
            .iter()
            .any(|t| t.name.eq_ignore_ascii_case(&tr.table))
            && let Some(sql) = &tr.sql
        {
            writeln!(out, "{sql};").map_err(io)?;
        }
    }
    writeln!(out, "COMMIT;").map_err(io)?;
    report.warnings.extend(o.backend.take_warnings());
    Ok(report)
}

fn verify(g: &Global, ctx: &Ctx, file: &Path) -> Result<u8, String> {
    let mut opts = options(g)?;
    let which = g.backend;
    let mut result = serde_json::Map::new();
    result.insert("file".into(), json!(file.display().to_string()));
    let mut ok = true;
    let mut warnings: Vec<String> = Vec::new();
    let mut counts_engine = std::collections::BTreeMap::new();
    let mut counts_raw = std::collections::BTreeMap::new();
    if which != BackendChoice::Raw {
        opts.backend = BackendChoice::Engine;
        match backend::open(file, &opts) {
            Ok(mut o) => {
                // integrity_check and foreign_key_check through the engine.
                let mut checks = Vec::new();
                if let Some(engine) = o.backend.as_engine() {
                    let ic = engine.pragma_lines("PRAGMA integrity_check(100)");
                    let (iok, detail) = match &ic {
                        Ok(rows)
                            if rows.len() == 1
                                && rows[0].first().map(String::as_str) == Some("ok") =>
                        {
                            (true, "ok".to_string())
                        }
                        Ok(rows) => (
                            false,
                            rows.iter()
                                .map(|r| r.join(" "))
                                .collect::<Vec<_>>()
                                .join("; "),
                        ),
                        Err(e) => (false, e.clone()),
                    };
                    ok &= iok;
                    checks.push(json!({"check": "integrity_check", "ok": iok, "detail": detail}));
                    let fk = engine.pragma_lines("PRAGMA foreign_key_check");
                    let (fok, detail) = match &fk {
                        Ok(rows) if rows.is_empty() => {
                            (true, "no foreign key violations".to_string())
                        }
                        Ok(rows) => (
                            false,
                            format!(
                                "{} row(s) violate a foreign key (child table, rowid, parent table, constraint): {}",
                                rows.len(),
                                rows.iter()
                                    .take(20)
                                    .map(|r| r.join(" "))
                                    .collect::<Vec<_>>()
                                    .join("; ")
                            ),
                        ),
                        Err(e) => (false, e.clone()),
                    };
                    ok &= fok;
                    checks.push(json!({"check": "foreign_key_check", "ok": fok, "detail": detail}));
                }
                let tables: Vec<Table> = o.backend.schema().tables.clone();
                for t in &tables {
                    if o.backend.readable(t).is_ok() {
                        match o.backend.count(t) {
                            Ok(n) => {
                                counts_engine.insert(t.name.clone(), n);
                            }
                            Err(e) => {
                                ok = false;
                                checks.push(json!({"check": format!("read {}", t.name), "ok": false, "detail": e}));
                            }
                        }
                    }
                }
                warnings.extend(o.backend.take_warnings());
                result.insert(
                    "engine".into(),
                    json!({ "checks": checks, "read": o.backend.describe() }),
                );
            }
            Err(e) => {
                ok = false;
                result.insert("engine".into(), json!({ "error": e }));
            }
        }
    }
    if which != BackendChoice::Engine {
        opts.backend = BackendChoice::Raw;
        match sqlite2json::detect::detect(file, true)
            .and_then(|d| sqlite2json::raw::RawBackend::open(file, &d, &opts).map(|r| (d, r)))
        {
            Ok((d, mut rb)) => {
                let mut checks: Vec<J> = Vec::new();
                checks.push(json!({
                    "check": "header",
                    "ok": d.warnings.is_empty(),
                    "detail": if d.warnings.is_empty() { "valid".to_string() } else { d.warnings.join("; ") },
                }));
                if let Some(j) = &d.journal {
                    let hot = j.hot();
                    ok &= !hot;
                    checks.push(json!({"check": "journal", "ok": !hot, "detail": format!("rollback journal {}", j.state_name())}));
                }
                let sok = rb.schema_errors.is_empty();
                checks.push(json!({"check": "schema", "ok": sok, "detail": if sok {
                    format!("{} table(s), {} index(es), {} view(s), {} trigger(s)", rb.schema.tables.len(), rb.schema.index_count(), rb.schema.views.len(), rb.schema.triggers.len())
                } else { rb.schema_errors.join("; ") }}));
                ok &= sok;
                for c in sqlite2json::raw::verify::verify(&rb) {
                    ok &= c.ok;
                    checks.push(c.json());
                }
                use sqlite2json::backend::Backend;
                let tables: Vec<Table> = rb.schema.tables.clone();
                for t in &tables {
                    if rb.readable(t).is_ok()
                        && let Ok(n) = rb.count(t)
                    {
                        counts_raw.insert(t.name.clone(), n);
                    }
                }
                warnings.extend(rb.take_warnings());
                result.insert(
                    "raw".into(),
                    json!({ "checks": checks, "read": rb.describe() }),
                );
            }
            Err(e) => {
                ok = false;
                result.insert("raw".into(), json!({ "error": e }));
            }
        }
    }
    if which == BackendChoice::Auto && !counts_engine.is_empty() && !counts_raw.is_empty() {
        let mut diff = Vec::new();
        for (t, n) in &counts_engine {
            if let Some(r) = counts_raw.get(t)
                && r != n
            {
                diff.push(format!("{t}: engine {n}, raw {r}"));
            }
        }
        ok &= diff.is_empty();
        result.insert(
            "crossCheck".into(),
            json!({
                "ok": diff.is_empty(),
                "detail": if diff.is_empty() {
                    format!("row counts of {} table(s) agree between the engine and the raw parser", counts_raw.len())
                } else { diff.join("; ") },
            }),
        );
    }
    for w in &warnings {
        ctx.warn(file, w);
    }
    result.insert("warnings".into(), json!(warnings));
    result.insert("ok".into(), json!(ok));
    print_json(&J::Object(result))?;
    Ok(if ok { 0 } else { INCOMPLETE })
}

fn scan(g: &Global, paths: &[PathBuf], recursive: bool) -> Result<u8, String> {
    fn walk(p: &Path, rec: bool, out: &mut Vec<PathBuf>) -> Result<(), String> {
        if p.is_dir() {
            let mut entries: Vec<PathBuf> = std::fs::read_dir(p)
                .map_err(|e| format!("{}: {e}", p.display()))?
                .flatten()
                .map(|e| e.path())
                .collect();
            entries.sort();
            for e in entries {
                if e.is_dir() {
                    if rec {
                        walk(&e, true, out)?;
                    }
                } else {
                    out.push(e);
                }
            }
        } else {
            out.push(p.to_path_buf());
        }
        Ok(())
    }
    let mut files = Vec::new();
    for p in paths {
        walk(p, recursive, &mut files)?;
    }
    let mut found = Vec::new();
    let mut not = Vec::new();
    let mut opts = options(g)?;
    if opts.backend == BackendChoice::Auto {
        // Listing tables does not need the engine; the raw parser opens
        // nothing but the files themselves.
        opts.backend = BackendChoice::Raw;
    }
    for f in files {
        let name = f
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if name.ends_with("-wal") || name.ends_with("-shm") || name.ends_with("-journal") {
            continue;
        }
        if detect::has_signature(&f) {
            match backend::open(&f, &opts) {
                Ok(mut o) => {
                    let d = &o.detection;
                    let h = d.header.as_ref();
                    let s = o.backend.schema();
                    let tables: Vec<&str> = s
                        .tables
                        .iter()
                        .filter(|t| {
                            matches!(
                                t.kind,
                                sqlite2json::model::TableKind::Table
                                    | sqlite2json::model::TableKind::Virtual
                            )
                        })
                        .map(|t| t.name.as_str())
                        .collect();
                    found.push(json!({
                        "file": f.display().to_string(),
                        "size": d.size,
                        "pageSize": h.map(|h| h.page_size),
                        "encoding": h.map(|h| h.encoding().name()),
                        "journalMode": h.map(|h| h.journal_mode()),
                        "userVersion": h.map(|h| h.user_version),
                        "application": h.and_then(|h| detect::application_name(h.application_id)),
                        "walPresent": d.wal_present(),
                        "hotJournal": d.hot_journal(),
                        "tables": tables,
                        "views": s.views.len(),
                        "warnings": o.backend.take_warnings(),
                    }));
                }
                Err(e) => found.push(json!({ "file": f.display().to_string(), "error": e })),
            }
        } else if [
            ".db",
            ".sqlite",
            ".sqlite3",
            ".db3",
            ".s3db",
            ".sl3",
            ".sqlitedb",
        ]
        .iter()
        .any(|x| name.ends_with(x))
        {
            let reason = match detect::detect(&f, false) {
                Ok(_) => "empty file (SQLite treats it as an empty database)".to_string(),
                Err(e) => e,
            };
            not.push(json!({ "file": f.display().to_string(), "reason": reason }));
        }
    }
    print_json(&json!({ "databases": found, "notSqlite": not }))?;
    Ok(0)
}
