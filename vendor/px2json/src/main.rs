//! px2json -- read Borland Paradox tables and export their structure and
//! content for porting (JSON, NDJSON, CSV, SQL). Read-only.

mod blob;
mod crypt;
mod encoding;
mod header;
mod output;
mod table;
mod value;

use clap::{Args, Parser, Subcommand};
use output::{Blobs, Deleted, Format, RowOptions};
use serde_json::{Value as J, json};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use table::{Table, WalkOptions};

/// Exit code when the output was written but is known to be incomplete
/// (broken block chain, unreadable BLOBs, tables that failed in a batch),
/// or when `verify` found errors.
const INCOMPLETE: u8 = 2;

#[derive(Parser)]
#[command(
    name = "px2json",
    version,
    about = "Read Borland Paradox .DB tables (with .MB memo/BLOB files) and export schema and rows",
    long_about = "Read Borland Paradox tables (Paradox 3.0 to 7 and the BDE: .DB data files with \
their .MB memo/BLOB files, encrypted tables included) and export their structure and rows as \
JSON, NDJSON, CSV or SQL. Files are recognised by their binary structure, not their extension. \
Read-only: source files are never modified."
)]
struct Cli {
    /// Text encoding for Alpha and Memo data and field names, overriding the
    /// code page recorded in the header (e.g. cp437, cp850, cp866, cp1252,
    /// cp932, shift_jis, utf-8)
    #[arg(long, short = 'e', global = true)]
    encoding: Option<String>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Args)]
struct RowArgs {
    /// Records in the slack space of data blocks (deleted or moved records,
    /// not reliable): exclude (default), include (adds "_deleted"), or only
    #[arg(long, value_enum, default_value_t = Deleted::Exclude)]
    deleted: Deleted,

    /// Add "_recno", the 1-based position in table order (key order for
    /// keyed tables)
    #[arg(long)]
    recno: bool,

    /// Add "_block" and "_slot", the physical location of each record
    #[arg(long)]
    location: bool,

    /// When the block chain is broken, also read the blocks outside it in
    /// file order (rows are marked "_recovered")
    #[arg(long)]
    recover: bool,

    /// Binary values (Binary, Graphic, OLE, Formatted Memo, Bytes): omit
    /// (size only), hex, base64, or a directory to write them to
    #[arg(long, default_value = "omit", value_name = "omit|hex|base64|DIR")]
    blobs: String,

    /// Stop after this many exported rows per table
    #[arg(long)]
    limit: Option<usize>,

    /// CSV field delimiter
    #[arg(long, default_value_t = ',')]
    delimiter: char,

    /// CSV text for blank values
    #[arg(long, default_value = "")]
    null: String,
}

impl RowArgs {
    fn options(&self) -> RowOptions {
        RowOptions {
            blobs: Blobs::parse(&self.blobs),
            deleted: self.deleted,
            recno: self.recno,
            location: self.location,
            recover: self.recover,
            limit: self.limit,
            delimiter: self.delimiter,
            null: self.null.clone(),
        }
    }
}

#[derive(Subcommand)]
enum Command {
    /// Header summary: version, record counts, primary key, code page,
    /// encryption, associated files (.MB, .PX, .Xnn/.Ynn, .VAL, locks)
    Info { file: PathBuf },

    /// Field definitions as JSON (or SQLite DDL with --ddl sqlite)
    Schema {
        file: PathBuf,
        /// Emit CREATE TABLE DDL instead of JSON
        #[arg(long, value_name = "sqlite")]
        ddl: Option<String>,
    },

    /// Rows of one table, or of every table in a directory (then --output
    /// is a directory and a JSON report goes to stdout)
    Export {
        path: PathBuf,
        /// Output format; sql writes INSERT statements (pair with `schema --ddl sqlite`)
        #[arg(long, short = 'f', value_enum, default_value_t = Format::Json)]
        format: Format,
        #[command(flatten)]
        rows: RowArgs,
        /// Output file, or directory for a directory export (default: stdout; "-" too)
        #[arg(long, short = 'o')]
        output: Option<PathBuf>,
        /// Descend into subdirectories (directory export)
        #[arg(long, short = 'r')]
        recursive: bool,
    },

    /// Every table in the given files/directories as one JSON document:
    /// {"tables": [{"table", "file", "fields", "rows", "info"}], "summary"}
    Dump {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Descend into subdirectories
        #[arg(long, short = 'r')]
        recursive: bool,
        /// Schema and info only, no rows
        #[arg(long)]
        no_rows: bool,
        #[command(flatten)]
        rows: RowArgs,
        /// Output file (default: stdout)
        #[arg(long, short = 'o')]
        output: Option<PathBuf>,
    },

    /// Read-only integrity check: header, schema, block chain, record count,
    /// BLOB references, values; exits with 2 when a check fails
    Verify { file: PathBuf },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("px2json: {e}");
            ExitCode::FAILURE
        }
    }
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

fn open(cli: &Cli, path: &Path) -> Result<Table, String> {
    Table::open(path, cli.encoding.as_deref())
}

fn warn_all(t: &Table) {
    for w in &t.warnings {
        eprintln!("px2json: warning: {}: {w}", t.path.display());
    }
}

/// Candidate tables: every `*.db` file (any case) in the given paths.
/// Whether each one is a Paradox table is decided by its content.
fn collect(paths: &[PathBuf], recursive: bool) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    for p in paths {
        if p.is_dir() {
            let mut entries: Vec<PathBuf> = std::fs::read_dir(p)
                .map_err(|e| format!("{}: {e}", p.display()))?
                .flatten()
                .map(|e| e.path())
                .collect();
            entries.sort();
            for e in entries {
                if e.is_dir() {
                    if recursive {
                        out.extend(collect(&[e], true)?);
                    }
                } else if e.extension().is_some_and(|x| x.eq_ignore_ascii_case("db")) {
                    out.push(e);
                }
            }
        } else {
            out.push(p.clone());
        }
    }
    Ok(out)
}

fn run(cli: &Cli) -> Result<u8, String> {
    match &cli.command {
        Command::Info { file } => {
            let mut t = open(cli, file)?;
            t.for_each_row(WalkOptions::default(), |_, _| Ok(()))?;
            print_json(&output::info_json(&t))?;
            Ok(0)
        }
        Command::Schema { file, ddl } => {
            let t = open(cli, file)?;
            match ddl.as_deref() {
                None => print_json(&output::schema_json(&t))?,
                Some("sqlite") => print!("{}", output::sqlite_ddl(&t)),
                Some(other) => {
                    return Err(format!(
                        "unsupported --ddl dialect {other} (supported: sqlite)"
                    ));
                }
            }
            Ok(0)
        }
        Command::Export {
            path,
            format,
            rows,
            output,
            recursive,
        } => {
            let o = rows.options();
            if path.is_dir() {
                return export_dir(cli, path, *recursive, *format, &o, output);
            }
            let mut t = open(cli, path)?;
            let mut out = writer(output)?;
            output::write_rows(&mut t, *format, &o, &mut out)?;
            out.flush().map_err(|e| e.to_string())?;
            warn_all(&t);
            Ok(if t.incomplete() { INCOMPLETE } else { 0 })
        }
        Command::Dump {
            paths,
            recursive,
            no_rows,
            rows,
            output,
        } => dump(cli, paths, *recursive, *no_rows, &rows.options(), output),
        Command::Verify { file } => verify(cli, file),
    }
}

fn export_dir(
    cli: &Cli,
    dir: &Path,
    recursive: bool,
    format: Format,
    o: &RowOptions,
    output: &Option<PathBuf>,
) -> Result<u8, String> {
    let Some(outdir) = output.as_ref().filter(|p| p.as_os_str() != "-") else {
        return Err("exporting a directory needs --output DIR".into());
    };
    std::fs::create_dir_all(outdir).map_err(|e| format!("{}: {e}", outdir.display()))?;
    let files = collect(&[dir.to_path_buf()], recursive)?;
    let mut report = Vec::new();
    let (mut ok, mut skipped, mut failed, mut incomplete) = (0, 0, 0, 0);
    let mut used = std::collections::HashSet::new();
    for f in &files {
        let mut t = match open(cli, f) {
            Ok(t) => t,
            Err(e) => {
                skipped += 1;
                report.push(
                    json!({ "file": f.display().to_string(), "status": "skipped", "error": e }),
                );
                continue;
            }
        };
        // Same stem in two subdirectories: keep both.
        let mut stem = output::component(&t.name());
        let base = stem.clone();
        let mut k = 2;
        while !used.insert(stem.to_lowercase()) {
            stem = format!("{base}_{k}");
            k += 1;
        }
        let target = outdir.join(format!("{stem}.{}", format.extension()));
        let res = (|| {
            let mut out = writer(&Some(target.clone()))?;
            output::write_rows(&mut t, format, o, &mut out)?;
            out.flush().map_err(|e| e.to_string())
        })();
        let status = match &res {
            Err(_) => {
                failed += 1;
                "failed"
            }
            Ok(()) if t.incomplete() => {
                incomplete += 1;
                "incomplete"
            }
            Ok(()) => {
                ok += 1;
                "ok"
            }
        };
        report.push(json!({
            "file": f.display().to_string(),
            "status": status,
            "error": res.err(),
            "output": target.display().to_string(),
            "records": t.stats.live,
            "missingFiles": t.mb_problem.as_ref().map(|_| "MB"),
            "warnings": t.warnings,
        }));
    }
    print_json(&json!({
        "tables": report,
        "summary": { "candidates": files.len(), "exported": ok, "incomplete": incomplete,
                     "failed": failed, "notParadox": skipped },
    }))?;
    Ok(if failed + incomplete > 0 {
        INCOMPLETE
    } else {
        0
    })
}

fn dump(
    cli: &Cli,
    paths: &[PathBuf],
    recursive: bool,
    no_rows: bool,
    o: &RowOptions,
    output: &Option<PathBuf>,
) -> Result<u8, String> {
    let files = collect(paths, recursive)?;
    if files.is_empty() {
        return Err("no .db files found".into());
    }
    let mut out = writer(output)?;
    let io = |e: std::io::Error| e.to_string();
    let (mut ok, mut skipped, mut incomplete) = (0, 0, 0);
    write!(out, "{{\"tables\": [").map_err(io)?;
    for (k, f) in files.iter().enumerate() {
        if k > 0 {
            write!(out, ",").map_err(io)?;
        }
        let mut t = match open(cli, f) {
            Ok(t) => t,
            Err(e) => {
                skipped += 1;
                write!(
                    out,
                    "\n{}",
                    json!({ "file": f.display().to_string(), "error": e })
                )
                .map_err(io)?;
                continue;
            }
        };
        let fields = output::schema_json(&t)["fields"].clone();
        write!(
            out,
            "\n{{\"table\": {}, \"file\": {}, \"fields\": {}, \"rows\": ",
            json!(t.name()),
            json!(f.display().to_string()),
            fields
        )
        .map_err(io)?;
        if no_rows {
            t.for_each_row(WalkOptions::default(), |_, _| Ok(()))?;
            write!(out, "null").map_err(io)?;
        } else {
            output::write_rows(&mut t, Format::Json, o, &mut out)?;
        }
        if t.incomplete() {
            incomplete += 1;
        } else {
            ok += 1;
        }
        // info last, so that warnings raised while reading rows are included.
        write!(out, ", \"info\": {}}}", output::info_json(&t)).map_err(io)?;
    }
    writeln!(
        out,
        "\n], \"summary\": {}}}",
        json!({ "candidates": files.len(), "read": ok, "incomplete": incomplete, "notParadox": skipped })
    )
    .map_err(io)?;
    out.flush().map_err(io)?;
    Ok(if incomplete > 0 { INCOMPLETE } else { 0 })
}

fn verify(cli: &Cli, file: &Path) -> Result<u8, String> {
    let mut checks = Vec::new();
    let mut check = |name: &str, ok: bool, detail: String| {
        checks.push(json!({ "check": name, "ok": ok, "detail": detail }));
        ok
    };
    let mut t = match open(cli, file) {
        Ok(t) => t,
        Err(e) => {
            check("header", false, e);
            print_json(
                &json!({ "file": file.display().to_string(), "ok": false, "checks": checks }),
            )?;
            return Ok(INCOMPLETE);
        }
    };
    let h = &t.header;
    let mut ok = check(
        "header",
        true,
        format!(
            "Paradox {} {}, {} fields, record size {}, block size {}",
            header::version_name(h.version_id),
            header::file_type_name(h.file_type),
            h.fields.len(),
            h.record_size,
            h.block_size
        ),
    );
    let unknown: Vec<String> = h
        .fields
        .iter()
        .filter(|f| matches!(f.ftype, header::FieldType::Unknown(_)))
        .map(|f| format!("{} (0x{:02X})", f.name, f.code))
        .collect();
    ok &= check(
        "fieldTypes",
        unknown.is_empty(),
        if unknown.is_empty() {
            "all field types known".into()
        } else {
            format!(
                "unknown types, exported as raw bytes: {}",
                unknown.join(", ")
            )
        },
    );
    let mut invalid = 0usize;
    t.for_each_row(WalkOptions::default(), |_, row| {
        invalid += row
            .values
            .iter()
            .filter(|v| matches!(v, value::Value::Invalid { .. }))
            .count();
        Ok(())
    })?;
    let s = &t.stats;
    ok &= check(
        "blockChain",
        s.chain_error.is_none(),
        match &s.chain_error {
            None => format!(
                "{} block(s) linked from block {}",
                s.blocks_in_chain, t.header.first_block
            ),
            Some(e) => e.clone(),
        },
    );
    let declared = t.header.num_records as usize;
    ok &= check(
        "recordCount",
        declared == s.live,
        format!("declared {declared}, read {}", s.live),
    );
    let has_blobs = t.header.fields.iter().any(|f| f.ftype.is_blob());
    if has_blobs {
        ok &= check(
            "blobs",
            s.blob_errors == 0,
            format!(
                "{} read from the .MB file, {} unreadable{}",
                s.blobs_read,
                s.blob_errors,
                t.mb_problem
                    .as_ref()
                    .map(|p| format!(" ({p})"))
                    .unwrap_or_default()
            ),
        );
    }
    ok &= check(
        "values",
        invalid == 0,
        format!("{invalid} value(s) could not be decoded"),
    );
    check(
        "encryption",
        true,
        if t.header.encrypted() {
            "encrypted; decrypted with the key in the header".into()
        } else {
            "not encrypted".into()
        },
    );
    ok &= check(
        "locks",
        t.siblings.locks.is_empty(),
        if t.siblings.locks.is_empty() {
            "no lock files".into()
        } else {
            "lock files present: the table may be in use".into()
        },
    );
    print_json(&json!({
        "file": file.display().to_string(),
        "ok": ok,
        "checks": checks,
        "warnings": t.warnings,
    }))?;
    Ok(if ok { 0 } else { INCOMPLETE })
}
