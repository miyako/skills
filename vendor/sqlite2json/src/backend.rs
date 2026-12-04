//! The interface both backends implement, the options that select and
//! configure them, and opening a database (including stdin and the
//! automatic engine-to-raw fallback).

use crate::detect::{self, Detection};
use crate::model::{Row, Schema, Table};
use crate::raw::btree::Limits;
use crate::text::TextPolicy;
use serde_json::Value as J;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum BackendChoice {
    /// The embedded SQLite engine; the raw parser when the engine cannot
    /// open the file
    Auto,
    /// The embedded SQLite engine (bundled, read-only)
    Engine,
    /// The independent Rust parser of the file format
    Raw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum WalMode {
    /// Apply the committed transactions of a -wal file when there is one
    Auto,
    /// Read the main database file only (stale if a WAL holds changes)
    Ignore,
    /// Fail unless a valid -wal file is present
    Require,
}

#[derive(Clone, Debug)]
pub struct Options {
    pub backend: BackendChoice,
    pub wal: WalMode,
    pub in_place: bool,
    pub recover_journal: bool,
    pub text: TextPolicy,
    pub fallback: Option<&'static encoding_rs::Encoding>,
    pub limits: Limits,
    pub strict: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            backend: BackendChoice::Auto,
            wal: WalMode::Auto,
            in_place: false,
            recover_journal: false,
            text: TextPolicy::Lossy,
            fallback: None,
            limits: Limits::default(),
            strict: false,
        }
    }
}

/// Per-column counts of text values that needed attention.
#[derive(Clone, Debug, Default)]
pub struct TextCounts {
    pub lossy: u64,
    pub fallback: u64,
    pub preserved: u64,
}

#[derive(Clone, Debug, Default)]
pub struct ScanStats {
    pub rows: u64,
    /// Rows known to be lost (raw backend: unreadable cells or records).
    pub skipped: u64,
    /// Structural errors met while scanning; non-empty means incomplete.
    pub errors: Vec<String>,
    pub text: BTreeMap<String, TextCounts>,
    /// Stopped at --limit.
    pub limited: bool,
}

impl ScanStats {
    pub fn complete(&self) -> bool {
        self.errors.is_empty() && self.skipped == 0
    }
    /// Warnings describing text values that were not decoded verbatim.
    pub fn text_warnings(&self, table: &str) -> Vec<String> {
        let mut w = Vec::new();
        for (col, c) in &self.text {
            if c.lossy > 0 {
                w.push(format!(
                    "{table}.{col}: {} text value(s) were not valid in the database encoding; \
                     invalid bytes were replaced with U+FFFD (use --text preserve or \
                     --fallback-encoding to keep them)",
                    c.lossy
                ));
            }
            if c.fallback > 0 {
                w.push(format!(
                    "{table}.{col}: {} text value(s) were not valid UTF-8 and were decoded with \
                     the fallback encoding",
                    c.fallback
                ));
            }
            if c.preserved > 0 {
                w.push(format!(
                    "{table}.{col}: {} text value(s) were not valid in the database encoding and \
                     are exported as {{\"invalid\", \"raw\"}}",
                    c.preserved
                ));
            }
        }
        w
    }
}

pub type RowSink<'a> = dyn FnMut(Row) -> Result<(), String> + 'a;

pub trait Backend {
    fn kind(&self) -> &'static str;
    fn schema(&self) -> &Schema;
    /// Whether VIRTUAL generated columns are computed (engine) or omitted.
    fn computes_virtual_columns(&self) -> bool;
    /// Err(reason) when the table's rows cannot be read by this backend.
    fn readable(&self, t: &Table) -> Result<(), String>;
    fn scan(
        &mut self,
        t: &Table,
        limit: Option<u64>,
        sink: &mut RowSink,
    ) -> Result<ScanStats, String>;
    fn count(&mut self, t: &Table) -> Result<u64, String>;
    /// Warnings raised since the last call.
    fn take_warnings(&mut self) -> Vec<String>;
    /// Backend-specific state: snapshot method, WAL and journal handling,
    /// effective page count and encoding.
    fn describe(&self) -> J;
    fn wal_processed(&self) -> bool;
    /// The SQLite engine, for engine-only operations (integrity checks).
    fn as_engine(&self) -> Option<&crate::engine::Engine> {
        None
    }
}

/// A temporary directory removed on drop.
pub struct TempDir(pub PathBuf);

impl TempDir {
    /// Creates a new, empty, private directory. The name combines the
    /// process id, a per-process counter and the clock, and the directory
    /// is created exclusively (never an existing one reused), so threads and
    /// processes cannot share one even where the clock is coarse.
    pub fn new(tag: &str) -> Result<TempDir, String> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let base = std::env::temp_dir();
        let mut last = String::new();
        for _ in 0..100 {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let p = base.join(format!(
                "sqlite2json-{tag}-{}-{n}-{nanos}",
                std::process::id()
            ));
            match std::fs::create_dir(&p) {
                Ok(()) => return Ok(TempDir(p)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    last = format!("{}: {e}", p.display());
                }
                Err(e) => return Err(format!("{}: {e}", p.display())),
            }
        }
        Err(format!("could not create a temporary directory ({last})"))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub struct Opened {
    pub detection: Detection,
    pub backend: Box<dyn Backend>,
    /// Notes about how the database was opened (fallbacks, stdin).
    pub notes: Vec<String>,
    // Declared last: dropped after the backend has closed its files.
    _stdin: Option<TempDir>,
}

/// Opens `path` ("-" reads the database from stdin).
pub fn open(path: &Path, o: &Options) -> Result<Opened, String> {
    let mut notes = Vec::new();
    let mut stdin_tmp = None;
    let detection = if path.as_os_str() == "-" {
        let tmp = TempDir::new("stdin")?;
        let file = tmp.0.join("stdin.sqlite");
        let mut out = std::fs::File::create(&file).map_err(|e| e.to_string())?;
        std::io::copy(&mut std::io::stdin().lock(), &mut out)
            .map_err(|e| format!("reading stdin: {e}"))?;
        drop(out);
        notes.push(
            "database read from stdin: -wal and -journal sidecars cannot be found, so changes \
             still in a write-ahead log are not included"
                .into(),
        );
        let mut d = detect::detect(&file, false)?;
        d.path = PathBuf::from("-");
        stdin_tmp = Some(tmp);
        d
    } else {
        detect::detect(path, true)?
    };
    let real_path = match &stdin_tmp {
        Some(t) => t.0.join("stdin.sqlite"),
        None => path.to_path_buf(),
    };
    if o.wal == WalMode::Require && !detection.wal_present() {
        return Err(format!(
            "--wal require: no write-ahead log beside {}",
            path.display()
        ));
    }
    let backend: Box<dyn Backend> = match o.backend {
        BackendChoice::Engine => Box::new(crate::engine::Engine::open(&real_path, &detection, o)?),
        BackendChoice::Raw => Box::new(crate::raw::RawBackend::open(&real_path, &detection, o)?),
        BackendChoice::Auto => match crate::engine::Engine::open(&real_path, &detection, o) {
            Ok(e) => Box::new(e),
            Err(e) => {
                notes.push(format!(
                    "the SQLite engine could not read the database ({e}); using the raw parser"
                ));
                Box::new(crate::raw::RawBackend::open(&real_path, &detection, o)?)
            }
        },
    };
    Ok(Opened {
        detection,
        backend,
        notes,
        _stdin: stdin_tmp,
    })
}

#[cfg(test)]
mod tests {
    use super::TempDir;

    #[test]
    fn temp_dirs_are_distinct() {
        let dirs: Vec<TempDir> = std::thread::scope(|s| {
            let h: Vec<_> = (0..8)
                .map(|_| {
                    s.spawn(|| {
                        (0..16)
                            .map(|_| TempDir::new("t").unwrap())
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            h.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        let mut names: Vec<_> = dirs.iter().map(|d| d.0.clone()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 128);
        let p = dirs[0].0.clone();
        drop(dirs);
        assert!(!p.exists());
    }
}
