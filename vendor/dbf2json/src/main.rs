//! dbf2json -- read dBase / FoxPro / Visual FoxPro tables and export their
//! structure and content for porting (JSON, NDJSON, CSV, SQL).

mod dbc;
mod encoding;
mod header;
mod index;
mod memo;
mod output;
mod table;

use clap::{Args, Parser, Subcommand};
use output::{Blobs, Deleted, Format, RowOptions};
use serde_json::{Value as J, json};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use table::Table;

#[derive(Parser)]
#[command(
    name = "dbf2json",
    version,
    about = "Read dBase / FoxPro / Visual FoxPro .dbf tables and export schema and rows",
    long_about = "Read dBase III/IV, Clipper, FoxBASE, FoxPro 2.x and Visual FoxPro tables \
(.dbf with .dbt/.fpt memo files), Visual FoxPro database containers (.dbc) and other \
DBF-format files (.scx/.vcx/.frx/.lbx/.mnx/.pjx), and export their structure and rows as \
JSON, NDJSON, CSV or SQL. Read-only."
)]
struct Cli {
    /// Text encoding for character and memo data, overriding the code page
    /// recorded in the header (e.g. cp437, cp850, cp1252, cp932, shift_jis, utf-8)
    #[arg(long, short = 'e', global = true)]
    encoding: Option<String>,

    /// Do not replace 10-character field names with the long names stored in
    /// the table's Visual FoxPro database container
    #[arg(long, global = true)]
    short_names: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Args)]
struct RowArgs {
    /// Deleted records: exclude (default), include (adds "_deleted"), or only
    #[arg(long, value_enum, default_value_t = Deleted::Exclude)]
    deleted: Deleted,

    /// Add the physical record number as "_recno" (dBase RECNO())
    #[arg(long)]
    recno: bool,

    /// Binary values (General, Picture, Blob, Varbinary, binary memos):
    /// omit (size only), hex, base64, or a directory to write them to
    #[arg(long, default_value = "omit", value_name = "omit|hex|base64|DIR")]
    blobs: String,

    /// Stop after this many exported rows per table
    #[arg(long)]
    limit: Option<usize>,
}

impl RowArgs {
    fn options(&self) -> RowOptions {
        RowOptions {
            blobs: Blobs::parse(&self.blobs),
            deleted: self.deleted,
            recno: self.recno,
            limit: self.limit,
        }
    }
}

#[derive(Subcommand)]
enum Command {
    /// Header summary: format, record counts, code page, memo and index files
    Info { file: PathBuf },

    /// Field definitions as JSON (or SQLite DDL with --ddl sqlite)
    Schema {
        file: PathBuf,
        /// Emit CREATE TABLE DDL instead of JSON
        #[arg(long, value_name = "sqlite")]
        ddl: Option<String>,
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

    /// Every table in the given files/directories as one JSON document:
    /// {"tables": [{"table", "info", "fields", "rows"}, ...]}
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

    /// Visual FoxPro database container (.dbc): tables, long field names,
    /// indexes, relations, views, connections, stored procedures
    Dbc { file: PathBuf },

    /// Index definitions (tag, key expression, FOR filter, unique,
    /// descending) from a .cdx, .idx, .ndx or .ntx file
    Index { file: PathBuf },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("dbf2json: {e}");
            ExitCode::FAILURE
        }
    }
}

fn writer(path: &Option<PathBuf>) -> Result<Box<dyn Write>, String> {
    Ok(match path {
        Some(p) => Box::new(BufWriter::new(
            std::fs::File::create(p).map_err(|e| format!("{}: {e}", p.display()))?,
        )),
        None => Box::new(BufWriter::new(std::io::stdout().lock())),
    })
}

fn print_json(v: &J) -> Result<(), String> {
    let mut out = std::io::stdout().lock();
    serde_json::to_writer_pretty(&mut out, v).map_err(|e| e.to_string())?;
    writeln!(out).map_err(|e| e.to_string())
}

/// Opens a table and, unless disabled, applies DBC long names.
/// Returns the table and the `database` block for `info`.
fn open(cli: &Cli, path: &Path) -> Result<(Table, J), String> {
    let mut t = Table::open(path, cli.encoding.as_deref())?;
    let Some(backlink) = t.header.backlink.clone() else {
        return Ok((t, J::Null));
    };
    let resolved = dbc::resolve_backlink(path, &backlink);
    let mut long_table = None;
    if let Some(dbc_path) = &resolved {
        if !cli.short_names {
            match dbc::apply_long_names(&mut t, dbc_path) {
                Ok(name) => long_table = name,
                Err(e) => t
                    .warnings
                    .push(format!("could not read the database container: {e}")),
            }
        }
    } else {
        t.warnings.push(format!(
            "table belongs to database container {backlink}, which was not found; long field names, \
             relations and validation rules live there"
        ));
    }
    let db = json!({
        "backlink": backlink,
        "file": resolved.map(|p| p.display().to_string()),
        "table": long_table,
    });
    Ok((t, db))
}

fn sibling_indexes(path: &Path) -> J {
    let found: Vec<J> = ["cdx", "mdx", "idx", "ndx", "ntx"]
        .iter()
        .filter_map(|ext| memo::find_sibling(path, ext))
        .map(|p| index::read_index_file(&p))
        .collect();
    J::Array(found)
}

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
                } else if e.extension().is_some_and(|x| x.eq_ignore_ascii_case("dbf")) {
                    out.push(e);
                }
            }
        } else {
            out.push(p.clone());
        }
    }
    Ok(out)
}

fn run(cli: &Cli) -> Result<(), String> {
    match &cli.command {
        Command::Info { file } => {
            let (t, db) = open(cli, file)?;
            print_json(&output::info_json(&t, db, sibling_indexes(file)))
        }
        Command::Schema { file, ddl } => {
            let (t, _) = open(cli, file)?;
            match ddl.as_deref() {
                None => print_json(&output::schema_json(&t)),
                Some("sqlite") => {
                    print!("{}", output::sqlite_ddl(&t, (false, false)));
                    Ok(())
                }
                Some(other) => Err(format!(
                    "unsupported --ddl dialect {other} (supported: sqlite)"
                )),
            }
        }
        Command::Export {
            file,
            format,
            rows,
            output,
        } => {
            let (mut t, _) = open(cli, file)?;
            let o = rows.options();
            let mut out = writer(output)?;
            output::write_rows(&mut t, *format, &o, &mut out)?;
            out.flush().map_err(|e| e.to_string())?;
            for w in &t.warnings {
                eprintln!("dbf2json: warning: {}: {w}", file.display());
            }
            Ok(())
        }
        Command::Dump {
            paths,
            recursive,
            no_rows,
            rows,
            output,
        } => {
            let files = collect(paths, *recursive)?;
            if files.is_empty() {
                return Err("no .dbf files found".into());
            }
            let o = rows.options();
            let mut out = writer(output)?;
            let io = |e: std::io::Error| e.to_string();
            write!(out, "{{\"tables\": [").map_err(io)?;
            for (k, f) in files.iter().enumerate() {
                if k > 0 {
                    write!(out, ",").map_err(io)?;
                }
                let (mut t, db) = match open(cli, f) {
                    Ok(x) => x,
                    Err(e) => {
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
                if *no_rows {
                    write!(out, "null").map_err(io)?;
                } else {
                    output::write_rows(&mut t, Format::Json, &o, &mut out)?;
                }
                // info last, so that warnings raised while reading rows are included.
                write!(
                    out,
                    ", \"info\": {}}}",
                    output::info_json(&t, db, sibling_indexes(f))
                )
                .map_err(io)?;
            }
            writeln!(out, "\n]}}").map_err(io)?;
            out.flush().map_err(io)
        }
        Command::Dbc { file } => print_json(&dbc::describe(file, cli.encoding.as_deref())?),
        Command::Index { file } => print_json(&index::read_index_file(file)),
    }
}
