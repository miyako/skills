//! ixf2json -- read IBM PC/IXF files (the format of Db2 `EXPORT ... OF
//! IXF`) without Db2 and export their structure and content for porting
//! (JSON, NDJSON, CSV, SQL). Read-only.

mod application;
mod decfloat;
mod encoding;
mod ixf;
mod lob;
mod output;
mod record;
mod types;
mod value;

use clap::{Args, Parser, Subcommand};
use ixf::{Ixf, Options};
use output::{BinaryText, Blobs, Format, RowOptions};
use serde_json::{Value as J, json};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use value::FloatOrder;

/// Exit code when the output was written but is known to be incomplete
/// (truncated file, incomplete rows, undecodable values, unresolved LOB or
/// XML references, files that failed in a batch), or when `verify` found
/// a problem.
const INCOMPLETE: u8 = 2;

#[derive(Parser)]
#[command(
    name = "ixf2json",
    version,
    about = "Read IBM PC/IXF files (Db2 EXPORT ... OF IXF) and export schema, indexes and rows",
    long_about = "Read IBM PC/IXF files (the PC version of the Integrated Exchange Format, written \
by Db2 EXPORT ... OF IXF and other IBM tools) without Db2, and export their table and column \
definitions, Db2 index records and rows as JSON, NDJSON, CSV or SQL. External LOB files \
(lobsinfile) and XML files are resolved from the resource directory. Read-only: source files \
are never modified."
)]
struct Cli {
    #[command(flatten)]
    read: ReadArgs,

    #[command(subcommand)]
    command: Command,
}

#[derive(Args)]
struct ReadArgs {
    /// Encoding for character data (CHAR, VARCHAR, CLOB) and names,
    /// overriding the code pages in the file (e.g. ibm-943, cp1252, utf-8,
    /// euc-jp)
    #[arg(long, short = 'e', global = true)]
    encoding: Option<String>,

    /// Encoding for graphic data (GRAPHIC, VARGRAPHIC, DBCLOB), overriding
    /// the double-byte code page (e.g. utf-16be, ibm-941)
    #[arg(long, global = true)]
    graphic_encoding: Option<String>,

    /// Byte order of FLOAT/REAL/DOUBLE values
    #[arg(long, value_enum, global = true, default_value_t = FloatOrder::Auto)]
    float_order: FloatOrder,

    /// Directory holding the LOB (lobsinfile) and XML files the IXF file
    /// refers to (default: the IXF file's directory)
    #[arg(long, global = true, value_name = "DIR")]
    resource_dir: Option<PathBuf>,

    /// Keep LOB location specifiers and XML data specifiers as references;
    /// do not open the files they name
    #[arg(long, global = true)]
    no_resolve: bool,

    /// Largest LOB or XML value read into memory, in bytes (larger BLOBs
    /// can still be copied with --blobs DIR)
    #[arg(long, global = true, default_value_t = 256 << 20)]
    max_lob_size: u64,

    /// Remove trailing blanks from CHAR and GRAPHIC values (fixed-length
    /// values are padded in the file)
    #[arg(long, global = true)]
    trim: bool,
}

impl ReadArgs {
    fn options(&self) -> Options {
        Options {
            encoding: self.encoding.clone(),
            graphic_encoding: self.graphic_encoding.clone(),
            float_order: self.float_order,
            resource_dir: self.resource_dir.clone(),
            resolve: !self.no_resolve,
            max_lob_size: self.max_lob_size,
            trim: self.trim,
        }
    }
}

#[derive(Args)]
struct RowArgs {
    /// Add "_recno", the 1-based position of the row in the file
    #[arg(long)]
    recno: bool,

    /// Add "_offset", the byte offset of the row's first D record
    #[arg(long)]
    location: bool,

    /// LOB content (BLOB, and CLOB/XML that is not valid text): omit (size
    /// and reference only), hex, base64, or a directory to write files to
    #[arg(long, default_value = "omit", value_name = "omit|hex|base64|DIR")]
    blobs: String,

    /// Short binary values (BINARY, VARBINARY, FOR BIT DATA)
    #[arg(long, value_enum, default_value_t = BinaryText::Hex)]
    binary: BinaryText,

    /// Stop after this many rows
    #[arg(long)]
    limit: Option<usize>,

    /// CSV field delimiter
    #[arg(long, default_value_t = ',')]
    delimiter: char,

    /// CSV text for NULL (the default, an empty field, is also what an
    /// empty string looks like unless it is quoted: pick a marker such as
    /// \N when the difference matters)
    #[arg(long, default_value = "")]
    null: String,

    /// CSV without the header row
    #[arg(long)]
    no_header: bool,
}

impl RowArgs {
    fn options(&self) -> RowOptions {
        RowOptions {
            blobs: Blobs::parse(&self.blobs),
            binary: self.binary,
            recno: self.recno,
            location: self.location,
            limit: self.limit,
            delimiter: self.delimiter,
            null: self.null.clone(),
            header: !self.no_header,
        }
    }
}

#[derive(Subcommand)]
enum Command {
    /// File summary: format, product, code pages, table, column count,
    /// record and row counts, LOB/XML presence, application records,
    /// warnings (reads the whole file)
    Info { file: String },

    /// Table and column definitions and Db2 indexes as JSON (or SQLite DDL
    /// with --ddl sqlite); reads only the heading records
    Schema {
        file: String,
        /// Emit CREATE TABLE / CREATE INDEX instead of JSON
        #[arg(long, value_name = "sqlite")]
        ddl: Option<String>,
    },

    /// Rows of one file ("-" = standard input), or of every .ixf file in a
    /// directory (then --output is a directory and a JSON report goes to
    /// stdout)
    Export {
        path: String,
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

    /// Every .ixf file in the given files/directories as one JSON document:
    /// {"tables": [{"table", "file", "columns", "indexes", "rows", "info"}], "summary"}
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

    /// Read-only consistency check: records, lengths, ordering, counts,
    /// column layout, row assembly, values, LOB and XML references; exits
    /// with 2 when a check fails
    Verify { file: String },

    /// Diagnostic listing of the physical records (offset, length, type,
    /// details), for reverse engineering and bug reports
    Records {
        file: String,
        /// One JSON object per record instead of a text table
        #[arg(long)]
        json: bool,
        /// Include each record's bytes as hex (JSON only)
        #[arg(long)]
        raw: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(code) => ExitCode::from(code),
        // `ixf2json ... | head`: the reader went away; not an error.
        Err(e) if e.contains("Broken pipe") || e.contains("os error 32") => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ixf2json: {e}");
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

fn warn_all(t: &Ixf) {
    for w in &t.warnings {
        eprintln!("ixf2json: warning: {}: {w}", t.path);
    }
}

/// Candidate files: every `*.ixf` file (any case) in the given paths.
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
                } else if e.extension().is_some_and(|x| x.eq_ignore_ascii_case("ixf")) {
                    out.push(e);
                }
            }
        } else {
            out.push(p.clone());
        }
    }
    Ok(out)
}

fn walk_all(t: &mut Ixf) -> Result<(), String> {
    t.for_each_row(true, |_, _| Ok(true))
}

fn run(cli: &Cli) -> Result<u8, String> {
    let opts = || cli.read.options();
    match &cli.command {
        Command::Info { file } => {
            let mut t = Ixf::open(file, opts())?;
            walk_all(&mut t)?;
            print_json(&output::info_json(&t))?;
            Ok(0)
        }
        Command::Schema { file, ddl } => {
            let t = Ixf::open(file, opts())?;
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
            if path != "-" && Path::new(path).is_dir() {
                return export_dir(cli, Path::new(path), *recursive, *format, &o, output);
            }
            let mut t = Ixf::open(path, opts())?;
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
        Command::Records { file, json, raw } => records(file, *json, *raw),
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
        let fs = f.display().to_string();
        let mut t = match Ixf::open(&fs, cli.read.options()) {
            Ok(t) => t,
            Err(e) => {
                skipped += 1;
                report.push(json!({ "file": fs, "status": "skipped", "error": e }));
                continue;
            }
        };
        // Output named after the file (two exports of one table must not
        // overwrite each other); same stem twice: keep both.
        let stem0 = f
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let base = output::component(&stem0);
        let mut stem = base.clone();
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
            "file": fs,
            "table": t.name(),
            "schema": t.table.qualifier,
            "status": status,
            "error": res.err(),
            "output": target.display().to_string(),
            "rows": t.stats.rows,
            "warnings": t.warnings,
        }));
    }
    print_json(&json!({
        "tables": report,
        "summary": { "candidates": files.len(), "exported": ok, "incomplete": incomplete,
                     "failed": failed, "notIxf": skipped },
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
        return Err("no .ixf files found".into());
    }
    let mut out = writer(output)?;
    let io = |e: std::io::Error| e.to_string();
    let (mut ok, mut skipped, mut incomplete) = (0, 0, 0);
    write!(out, "{{\"tables\": [").map_err(io)?;
    for (k, f) in files.iter().enumerate() {
        if k > 0 {
            write!(out, ",").map_err(io)?;
        }
        let fs = f.display().to_string();
        let mut t = match Ixf::open(&fs, cli.read.options()) {
            Ok(t) => t,
            Err(e) => {
                skipped += 1;
                write!(out, "\n{}", json!({ "file": fs, "error": e })).map_err(io)?;
                continue;
            }
        };
        let schema = output::schema_json(&t);
        write!(
            out,
            "\n{{\"table\": {}, \"schema\": {}, \"file\": {}, \"primaryKey\": {}, \"columns\": {}, \"indexes\": {}, \"rows\": ",
            json!(t.name()),
            schema["schema"],
            json!(fs),
            schema["primaryKey"],
            schema["columns"],
            schema["indexes"],
        )
        .map_err(io)?;
        if no_rows {
            walk_all(&mut t)?;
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
        json!({ "candidates": files.len(), "read": ok, "incomplete": incomplete, "notIxf": skipped })
    )
    .map_err(io)?;
    out.flush().map_err(io)?;
    Ok(if incomplete + skipped > 0 {
        INCOMPLETE
    } else {
        0
    })
}

fn verify(cli: &Cli, file: &str) -> Result<u8, String> {
    let mut checks = Vec::new();
    let mut check = |name: &str, ok: bool, detail: String| {
        checks.push(json!({ "check": name, "ok": ok, "detail": detail }));
        ok
    };
    let mut t = match Ixf::open(file, cli.read.options()) {
        Ok(t) => t,
        Err(e) => {
            check("header", false, e);
            print_json(&json!({ "file": file, "ok": false, "checks": checks }))?;
            return Ok(INCOMPLETE);
        }
    };
    let schema_warnings = t.warnings.clone();
    walk_all(&mut t)?;
    let s = &t.stats;
    let mut ok = check(
        "header",
        t.header.version == "0002",
        format!(
            "IXF version {}, product {:?}, created {} {}",
            t.header.version, t.header.product, t.header.date, t.header.time
        ),
    );
    ok &= check(
        "tableRecord",
        t.table.column_count.is_some()
            && t.table.machine_format.as_deref().is_none_or(|m| m == "PC"),
        format!(
            "table {:?}, schema {:?}, machine format {:?}",
            t.table.name, t.table.qualifier, t.table.machine_format
        ),
    );
    let count_ok = t
        .table
        .column_count
        .is_some_and(|c| c as usize == t.columns.len())
        && !schema_warnings.iter().any(|w| w.contains("IXFHHCNT"));
    ok &= check(
        "counts",
        count_ok,
        format!(
            "{} column record(s); declared {:?} (IXFTCCNT), heading records {:?} (IXFHHCNT)",
            t.columns.len(),
            t.table.column_count,
            t.header.heading_count
        ),
    );
    let layout: Vec<&String> = schema_warnings
        .iter()
        .filter(|w| {
            w.contains("overlap")
                || w.contains("position")
                || w.contains("D record identifier")
                || w.contains("no column is stored")
        })
        .collect();
    ok &= check(
        "columnLayout",
        layout.is_empty(),
        if layout.is_empty() {
            format!(
                "{} column(s) in {} D record(s) per row",
                t.columns.len(),
                t.max_drid
            )
        } else {
            layout
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join("; ")
        },
    );
    let unknown: Vec<String> = t
        .columns
        .iter()
        .filter(|c| c.kind == types::Kind::Unknown)
        .map(|c| format!("{} ({})", c.name, c.type_raw.trim()))
        .collect();
    ok &= check(
        "dataTypes",
        unknown.is_empty(),
        if unknown.is_empty() {
            "all data types supported".into()
        } else {
            format!("unsupported, exported as raw bytes: {}", unknown.join(", "))
        },
    );
    let enc: Vec<String> = t
        .columns
        .iter()
        .filter_map(|c| {
            let e = if c.kind.is_graphic() {
                c.graphic_enc.as_ref().err()
            } else if c.kind.is_character() {
                c.char_enc.as_ref().err()
            } else {
                None
            };
            e.map(|e| format!("{}: {e}", c.name))
        })
        .collect();
    ok &= check(
        "codePages",
        enc.is_empty(),
        if enc.is_empty() {
            format!(
                "names decoded as {}",
                t.meta_encoding
                    .as_ref()
                    .map_or("UTF-8 where valid", |e| e.name.as_str())
            )
        } else {
            enc.join("; ")
        },
    );
    ok &= check(
        "records",
        s.broken.is_none() && s.other_records == 0,
        match &s.broken {
            Some(b) => b.clone(),
            None => format!(
                "{} data and {} application record(s), {} unexpected, {} bytes, clean end",
                s.d_records, s.a_records, s.other_records, s.bytes
            ),
        },
    );
    ok &= check(
        "dataRecordSize",
        s.oversize_records == 0,
        format!(
            "{} D record(s) above the documented {}-byte data area",
            s.oversize_records,
            record::MAX_D_DATA
        ),
    );
    ok &= check(
        "rows",
        s.incomplete_rows == 0 && s.orphan_records == 0,
        format!(
            "{} row(s), {} incomplete, {} D record(s) outside a row",
            s.rows, s.incomplete_rows, s.orphan_records
        ),
    );
    ok &= check(
        "values",
        s.invalid_values == 0 && s.unsupported_values == 0,
        format!(
            "{} invalid, {} of unsupported types, {} NULL",
            s.invalid_values, s.unsupported_values, s.nulls
        ),
    );
    if t.columns.iter().any(|c| c.kind.is_location()) {
        ok &= check(
            "lobReferences",
            s.lob_errors == 0,
            format!(
                "{} reference(s), {} resolved{}, {} problem(s)",
                s.lob_references,
                s.lob_resolved,
                if t.opts.resolve {
                    ""
                } else {
                    " (--no-resolve)"
                },
                s.lob_errors
            ),
        );
    }
    if t.columns.iter().any(|c| c.kind == types::Kind::Xml) {
        ok &= check(
            "xmlReferences",
            s.xml_errors == 0,
            format!(
                "{} reference(s), {} resolved{}, {} problem(s)",
                s.xml_references,
                s.xml_resolved,
                if t.opts.resolve {
                    ""
                } else {
                    " (--no-resolve)"
                },
                s.xml_errors
            ),
        );
    }
    let bad_index = t
        .app_records
        .iter()
        .filter(|a| a.subtype == Some('I') && a.is_db2() && a.index.is_none())
        .count();
    check(
        "applicationRecords",
        true,
        format!(
            "{} A record(s), {} Db2 index record(s) decoded{}",
            s.a_records,
            t.app_records.iter().filter(|a| a.index.is_some()).count(),
            if bad_index > 0 {
                format!(", {bad_index} not decoded")
            } else {
                String::new()
            }
        ),
    );
    print_json(&json!({
        "file": file,
        "ok": ok,
        "checks": checks,
        "warnings": t.warnings,
    }))?;
    Ok(if ok { 0 } else { INCOMPLETE })
}

/// The `records` listing works on the envelope alone, so it also shows
/// files whose heading records do not parse.
fn records(file: &str, as_json: bool, raw: bool) -> Result<u8, String> {
    let src: Box<dyn std::io::Read> = if file == "-" {
        Box::new(std::io::stdin().lock())
    } else {
        Box::new(std::io::BufReader::new(
            std::fs::File::open(file).map_err(|e| format!("{file}: {e}"))?,
        ))
    };
    let mut r = record::Reader::new(src);
    let mut out = BufWriter::new(std::io::stdout().lock());
    let io = |e: std::io::Error| e.to_string();
    if !as_json {
        writeln!(
            out,
            "{:<12} {:>7} {:<4} Details",
            "Offset", "Length", "Type"
        )
        .map_err(io)?;
    }
    let mut ncol = 0usize;
    let mut code = 0;
    loop {
        let rec = match r.next()? {
            Ok(rec) => rec,
            Err(record::End::Eof) => break,
            Err(record::End::Broken(m)) => {
                if as_json {
                    writeln!(out, "{}", json!({ "offset": r.offset(), "error": m })).map_err(io)?;
                } else {
                    writeln!(
                        out,
                        "{:<12} {:>7} {:<4} ERROR: {m}",
                        format!("{:08X}", r.offset()),
                        "",
                        ""
                    )
                    .map_err(io)?;
                }
                code = INCOMPLETE;
                break;
            }
        };
        let b = &rec.body;
        let txt = |a: usize, n: usize| {
            b.get(a..(a + n).min(b.len()))
                .map(|s| String::from_utf8_lossy(ixf::trim_raw(s)).into_owned())
                .unwrap_or_default()
        };
        let named = |a: usize, w: usize| {
            let n =
                record::parse_decimal(b.get(a..a + 3).unwrap_or_default()).unwrap_or(0) as usize;
            txt(a + 3, n.min(w))
        };
        let details = match rec.rtype {
            b'H' => format!(
                "Header: {} {} {} {} {}",
                txt(0, 3),
                txt(3, 4),
                txt(7, 12),
                txt(19, 8),
                txt(27, 6)
            ),
            b'T' => format!("Table {} (schema {})", named(0, 256), named(259, 256)),
            b'C' => {
                ncol += 1;
                format!(
                    "Column {ncol}: {} type {} length {} D record {} position {}",
                    named(0, 256),
                    txt(265, 3),
                    txt(278, 5),
                    txt(283, 3),
                    txt(286, 6)
                )
            }
            b'D' => format!(
                "Data, identifier {}, {} bytes of column data",
                txt(0, 3),
                b.len().saturating_sub(7)
            ),
            b'A' => format!(
                "Application {:?}{}",
                txt(0, 12),
                b.get(12)
                    .filter(|c| c.is_ascii_alphabetic())
                    .map(|c| format!(" subtype {}", *c as char))
                    .unwrap_or_default()
            ),
            _ => "unknown record type".into(),
        };
        let t = if rec.rtype.is_ascii_graphic() {
            (rec.rtype as char).to_string()
        } else {
            format!("0x{:02X}", rec.rtype)
        };
        if as_json {
            let mut j = json!({ "offset": rec.offset, "length": rec.length, "type": t, "details": details });
            if raw {
                j["raw"] = json!(value::hex(b));
            }
            writeln!(out, "{j}").map_err(io)?;
        } else {
            writeln!(
                out,
                "{:<12} {:>7} {:<4} {details}",
                format!("{:08X}", rec.offset),
                rec.length,
                t
            )
            .map_err(io)?;
        }
    }
    out.flush().map_err(io)?;
    Ok(code)
}

#[cfg(test)]
#[path = "../tests/fixture/mod.rs"]
mod fixture;

#[cfg(test)]
mod tests {
    use super::fixture::*;
    use super::ixf::{Ixf, Options};
    use super::output::{self, Blobs, Format, RowOptions};

    fn sample() -> Vec<u8> {
        let l = Layout::new(vec![
            col("ID", 496, "").key(1),
            col("P", 484, "00902").null(),
            col("F", 480, "00008").null(),
            col("N", 448, "00012").null(),
            col("G", 464, "00004").null().drid(2),
            col("T", 392, "00026").drid(2),
            col("C", 408, "").null().drid(2),
            col("L", 964, "").null().drid(3),
            col("X", 988, "").null().drid(3),
            col("Q", 996, "00016").null().drid(3),
        ]);
        let mut f = l.heading(b"FUZZ", 1208, 1200);
        f.extend(index_record("IX", "FUZZ", b'U', "+ID-N"));
        for k in 0..4 {
            f.extend(l.row(&[
                i32le(k),
                packed("123", k % 2 == 0, 9),
                f64le(k as f64 * 1.5),
                var(b"text"),
                vargraphic(&utf16be("ab")),
                fixed(b"2024-01-31-12.34.56.123456", 26),
                lob(b"clob"),
                var(b"x.lob.0.4/"),
                var(b"<XDS FIL='x.xml' />"),
                Some(vec![0x22, 0x38, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]),
            ]));
        }
        f
    }

    fn run(bytes: Vec<u8>) {
        let opts = Options {
            resource_dir: Some(std::env::temp_dir().join("ixf2json-no-such-dir")),
            ..Options::default()
        };
        let Ok(mut t) = Ixf::from_reader("fuzz", Box::new(std::io::Cursor::new(bytes)), None, opts)
        else {
            return;
        };
        let _ = output::schema_json(&t);
        let _ = output::sqlite_ddl(&t);
        let o = RowOptions {
            blobs: Blobs::Hex,
            binary: output::BinaryText::Hex,
            recno: true,
            location: true,
            limit: None,
            delimiter: ',',
            null: String::new(),
            header: true,
        };
        let mut sink = Vec::new();
        let _ = output::write_rows(&mut t, Format::Json, &o, &mut sink);
        let _ = output::info_json(&t);
    }

    /// Mutation run: corrupted variants of a valid file must never panic.
    #[test]
    fn mutations_do_not_panic() {
        let base = sample();
        run(base.clone());
        let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..3000 {
            let mut b = base.clone();
            match next() % 4 {
                0 => {
                    for _ in 0..1 + next() % 8 {
                        let i = (next() as usize) % b.len();
                        b[i] = next() as u8;
                    }
                }
                1 => {
                    let i = (next() as usize) % b.len();
                    b[i] = b"0123456789 -+"[(next() % 13) as usize];
                }
                2 => b.truncate((next() as usize) % b.len()),
                _ => {
                    let i = (next() as usize) % b.len();
                    let n = 1 + (next() as usize) % 16;
                    for _ in 0..n {
                        b.insert(i, next() as u8);
                    }
                }
            }
            run(b);
        }
    }
}
