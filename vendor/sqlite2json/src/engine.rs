//! The engine backend: the SQLite library bundled into the binary, opened
//! read-only, schema from sqlite_schema and table-valued PRAGMAs, rows
//! streamed from prepared statements inside one read transaction.
//!
//! The source files are never written. A database with a -wal file is
//! read from a private copy of the database and its WAL (SQLite would
//! otherwise create a -shm file beside the source); --in-place opens it
//! where it is instead. Without a WAL the file is opened with
//! `immutable=1`, which creates no files. A possibly hot rollback journal
//! is not applied unless --recover-journal is given, and then only to a
//! copy.

use crate::backend::{Backend, Options, RowSink, ScanStats, TempDir, WalMode};
use crate::detect::Detection;
use crate::model::{
    Column, ForeignKey, Generated, Index, IndexColumn, Row, Schema, Table, TableKind, Trigger,
    Value, View,
};
use crate::text::{DbEncoding, TextDecoder, TextIssue};
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags, params};
use serde_json::{Value as J, json};
use std::path::{Path, PathBuf};

/// type, name, tbl_name, rootpage, sql
type SchemaRow = (String, String, String, Option<i64>, Option<String>);

pub struct Engine {
    // Field order matters: the connection closes before the copy is removed.
    conn: Connection,
    _copy: Option<TempDir>,
    schema: Schema,
    warnings: Vec<String>,
    decoder: TextDecoder,
    snapshot: String,
    wal_processed: bool,
    journal_applied: bool,
    page_count: i64,
    encoding: String,
    journal_mode: String,
}

/// `file:` URI for a path, percent-encoded (SQLite URI rules).
fn file_uri(p: &Path, params: &str) -> Result<String, String> {
    let abs = std::path::absolute(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let s = abs
        .to_str()
        .ok_or_else(|| format!("{}: path is not valid Unicode", p.display()))?;
    let mut s = s.replace('\\', "/");
    if !s.starts_with('/') {
        s.insert(0, '/'); // C:/x -> /C:/x
    }
    // Empty authority ("file://" + absolute path): "/C:/x" on Windows,
    // "//server/share/x" for a UNC path.
    let mut out = String::from("file://");
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/:".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out.push('?');
    out.push_str(params);
    Ok(out)
}

fn copy_into(dir: &Path, src: &Path, name: &str) -> Result<PathBuf, String> {
    let dst = dir.join(name);
    std::fs::copy(src, &dst).map_err(|e| format!("copying {}: {e}", src.display()))?;
    Ok(dst)
}

fn sql_quote(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

impl Engine {
    pub fn open(path: &Path, d: &Detection, o: &Options) -> Result<Engine, String> {
        let mut warnings = Vec::new();
        let mut copy = None;
        let mut wal_processed = false;
        let mut journal_applied = false;
        let ro = OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_URI
            | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let use_wal = d.wal_present() && o.wal != WalMode::Ignore;
        let (conn, snapshot) = if d.hot_journal() && o.recover_journal {
            // Roll back the interrupted transaction in a private copy.
            let tmp = TempDir::new("journal")?;
            let db = copy_into(&tmp.0, path, "db.sqlite")?;
            if let Some(j) = &d.journal {
                copy_into(&tmp.0, &j.file.path, "db.sqlite-journal")?;
            }
            if use_wal && let Some(w) = &d.wal {
                copy_into(&tmp.0, &w.path, "db.sqlite-wal")?;
            }
            let c = Connection::open_with_flags(
                &db,
                OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )
            .map_err(err)?;
            // Any read triggers the rollback.
            c.query_row("SELECT count(*) FROM sqlite_schema", [], |_| Ok(()))
                .map_err(err)?;
            journal_applied = true;
            copy = Some(tmp);
            (
                c,
                "private copy with the rollback journal applied (--recover-journal)",
            )
        } else if use_wal && !o.in_place {
            let tmp = TempDir::new("wal")?;
            let db = copy_into(&tmp.0, path, "db.sqlite")?;
            if let Some(w) = &d.wal {
                copy_into(&tmp.0, &w.path, "db.sqlite-wal")?;
            }
            // Read-write on the private copy so that SQLite can build its
            // WAL index; query_only below forbids any change.
            let c = Connection::open_with_flags(
                &db,
                OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )
            .map_err(err)?;
            wal_processed = true;
            copy = Some(tmp);
            (c, "private copy of the database and its write-ahead log")
        } else if use_wal {
            let c = Connection::open_with_flags(file_uri(path, "mode=ro")?, ro).map_err(err)?;
            warnings.push(
                "--in-place: SQLite may create a -shm file beside the database to read its \
                 write-ahead log"
                    .into(),
            );
            wal_processed = true;
            (c, "database and write-ahead log in place, read-only")
        } else {
            if d.hot_journal() {
                warnings.push(
                    "the possibly hot rollback journal was not applied (the database is read as \
                     it is on disk; --recover-journal applies it to a copy)"
                        .into(),
                );
            }
            if d.wal_present() {
                warnings.push(
                    "--wal ignore: committed changes in the write-ahead log are not included"
                        .into(),
                );
            }
            let c = Connection::open_with_flags(file_uri(path, "mode=ro&immutable=1")?, ro)
                .map_err(err)?;
            (c, "main file, immutable read-only")
        };
        conn.busy_timeout(std::time::Duration::from_secs(5))
            .map_err(err)?;
        use rusqlite::config::DbConfig;
        let _ = conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true);
        let _ = conn.set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false);
        conn.pragma_update(None, "query_only", true).map_err(err)?;
        // One read transaction for schema and data: a consistent snapshot.
        conn.execute_batch("BEGIN").map_err(err)?;
        let encoding: String = conn
            .query_row("PRAGMA encoding", [], |r| r.get(0))
            .map_err(err)?;
        let page_count: i64 = conn
            .query_row("PRAGMA page_count", [], |r| r.get(0))
            .map_err(err)?;
        let journal_mode: String = conn
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .unwrap_or_default();
        let decoder = TextDecoder {
            // SQLite converts UTF-16 text to UTF-8 for us.
            encoding: DbEncoding::Utf8,
            policy: o.text,
            fallback: o.fallback,
        };
        let mut e = Engine {
            conn,
            _copy: copy,
            schema: Schema::default(),
            warnings,
            decoder,
            snapshot: snapshot.into(),
            wal_processed,
            journal_applied,
            page_count,
            encoding,
            journal_mode,
        };
        e.schema = e.read_schema()?;
        Ok(e)
    }

    fn read_schema(&mut self) -> Result<Schema, String> {
        let c = &self.conn;
        let mut s = Schema::default();
        let mut st = c
            .prepare("SELECT type, name, tbl_name, rootpage, sql FROM sqlite_schema ORDER BY rowid")
            .map_err(err)?;
        let rows: Vec<SchemaRow> = st
            .query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })
            .map_err(err)?
            .collect::<Result<_, _>>()
            .map_err(err)?;
        drop(st);
        // PRAGMA table_list: table type (table/virtual/shadow), WITHOUT ROWID, STRICT.
        let mut list = std::collections::HashMap::new();
        if let Ok(mut st) =
            c.prepare("SELECT name, type, wr, strict FROM pragma_table_list WHERE schema = 'main'")
        {
            let it = st
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, i64>(3)?,
                    ))
                })
                .map_err(err)?;
            for x in it.flatten() {
                list.insert(x.0.to_ascii_lowercase(), (x.1, x.2 != 0, x.3 != 0));
            }
        }
        let seqs: std::collections::HashMap<String, i64> = if rows
            .iter()
            .any(|r| r.0 == "table" && r.1.eq_ignore_ascii_case("sqlite_sequence"))
        {
            let mut st = c
                .prepare("SELECT name, seq FROM sqlite_sequence")
                .map_err(err)?;
            st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
                .map_err(err)?
                .flatten()
                .map(|(n, v)| (n.to_ascii_lowercase(), v))
                .collect()
        } else {
            Default::default()
        };
        for (ty, name, tbl, root, sql) in &rows {
            s.objects
                .push((ty.clone(), name.clone(), tbl.clone(), sql.clone()));
            match ty.as_str() {
                "table" => {
                    let (lt, wr, strict) = list
                        .get(&name.to_ascii_lowercase())
                        .cloned()
                        .unwrap_or_else(|| ("table".into(), false, false));
                    let kind = if name.to_ascii_lowercase().starts_with("sqlite_") {
                        TableKind::Internal
                    } else {
                        match lt.as_str() {
                            "virtual" => TableKind::Virtual,
                            "shadow" => TableKind::Shadow,
                            _ => TableKind::Table,
                        }
                    };
                    let mut t = Table::new(name, kind);
                    t.root_page = root.filter(|&r| r > 0).map(|r| r as u32);
                    t.sql = sql.clone();
                    t.without_rowid = wr;
                    t.strict = strict;
                    t.sequence = seqs.get(&name.to_ascii_lowercase()).copied();
                    if kind == TableKind::Virtual
                        && let Some(sql) = sql
                        && let Ok((m, _)) = crate::sqlparse::parse_create_virtual(sql)
                    {
                        t.module = Some(m);
                    }
                    if let Err(e) = self.read_table(&mut t) {
                        self.warnings.push(format!(
                            "{name}: columns could not be read ({e}); the table cannot be exported \
                             by the engine"
                        ));
                    }
                    s.tables.push(t);
                }
                "view" => s.views.push(View {
                    name: name.clone(),
                    sql: sql.clone(),
                }),
                "trigger" => s.triggers.push(Trigger {
                    name: name.clone(),
                    table: tbl.clone(),
                    sql: sql.clone(),
                }),
                _ => {}
            }
        }
        // Indexes in sqlite_schema order.
        for (ty, name, tbl, root, sql) in &rows {
            if ty != "index" {
                continue;
            }
            let Some(t) = s
                .tables
                .iter_mut()
                .find(|t| t.name.eq_ignore_ascii_case(tbl))
            else {
                continue;
            };
            let mut ix = Index {
                name: name.clone(),
                table: t.name.clone(),
                root_page: root.filter(|&r| r > 0).map(|r| r as u32),
                sql: sql.clone(),
                ..Default::default()
            };
            let info: Option<(bool, String, bool)> = self
                .conn
                .query_row(
                    "SELECT \"unique\", origin, partial FROM pragma_index_list(?1) WHERE name = ?2",
                    params![t.name, name],
                    |r| {
                        Ok((
                            r.get::<_, i64>(0)? != 0,
                            r.get(1)?,
                            r.get::<_, i64>(2)? != 0,
                        ))
                    },
                )
                .ok();
            if let Some((u, origin, partial)) = info {
                ix.unique = u;
                ix.origin = origin;
                ix.partial = partial;
            }
            let mut st = self
                .conn
                .prepare("SELECT cid, name, desc, coll FROM pragma_index_xinfo(?1) WHERE key = 1 ORDER BY seqno")
                .map_err(err)?;
            let cols = st
                .query_map([name], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, Option<String>>(1)?,
                        r.get::<_, i64>(2)? != 0,
                        r.get::<_, Option<String>>(3)?,
                    ))
                })
                .map_err(err)?;
            let exprs = sql
                .as_deref()
                .and_then(|s| crate::sqlparse::parse_create_index(s).ok())
                .map(|p| p.columns)
                .unwrap_or_default();
            for (k, col) in cols.flatten().enumerate() {
                let (cid, cname, desc, coll) = col;
                ix.columns.push(IndexColumn {
                    name: if cid >= 0 { cname } else { None },
                    expression: if cid == -2 {
                        exprs.get(k).and_then(|e| e.expression.clone())
                    } else if cid == -1 {
                        Some("rowid".into())
                    } else {
                        None
                    },
                    desc,
                    collation: coll.filter(|c| !c.eq_ignore_ascii_case("BINARY")),
                });
            }
            t.indexes.push(ix);
        }
        Ok(s)
    }

    fn read_table(&self, t: &mut Table) -> Result<(), String> {
        let c = &self.conn;
        let mut st = c
            .prepare("SELECT name, type, \"notnull\", dflt_value, pk, hidden FROM pragma_table_xinfo(?1) ORDER BY cid")
            .map_err(err)?;
        let cols = st
            .query_map([&t.name], |r| {
                Ok(Column {
                    name: r.get(0)?,
                    declared_type: r.get::<_, Option<String>>(1)?.filter(|s| !s.is_empty()),
                    not_null: r.get::<_, i64>(2)? != 0,
                    default: r.get(3)?,
                    pk: r.get::<_, i64>(4)? as u32,
                    collation: None,
                    generated: match r.get::<_, i64>(5)? {
                        2 => Some(Generated::Virtual),
                        3 => Some(Generated::Stored),
                        _ => None,
                    },
                    hidden: r.get::<_, i64>(5)? == 1,
                })
            })
            .map_err(err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(err)?;
        t.columns = cols;
        t.columns_known = !t.columns.is_empty();
        if t.kind == TableKind::Virtual {
            return Ok(());
        }
        for col in t.columns.iter_mut() {
            if let Ok((_, coll, _, _, autoinc)) = c.column_metadata(
                Some(c"main"),
                &*std::ffi::CString::new(t.name.as_str()).map_err(|e| e.to_string())?,
                &*std::ffi::CString::new(col.name.as_str()).map_err(|e| e.to_string())?,
            ) {
                col.collation = coll
                    .and_then(|s| s.into_string().ok())
                    .filter(|s| !s.eq_ignore_ascii_case("BINARY"));
                if autoinc {
                    t.autoincrement = true;
                }
            }
        }
        // Rowid alias: a single INTEGER primary key without a PK index.
        if !t.without_rowid {
            let pks: Vec<usize> = (0..t.columns.len())
                .filter(|&i| t.columns[i].pk > 0)
                .collect();
            if pks.len() == 1
                && t.columns[pks[0]]
                    .declared_type
                    .as_deref()
                    .is_some_and(|ty| ty.eq_ignore_ascii_case("INTEGER"))
            {
                let has_pk_index: bool = c
                    .query_row(
                        "SELECT count(*) FROM pragma_index_list(?1) WHERE origin = 'pk'",
                        [&t.name],
                        |r| r.get::<_, i64>(0),
                    )
                    .map_err(err)?
                    > 0;
                if !has_pk_index {
                    t.rowid_alias = Some(pks[0]);
                }
            }
        }
        // Foreign keys, grouped by id, in declaration order.
        let mut st = c
            .prepare("SELECT id, seq, \"table\", \"from\", \"to\", on_update, on_delete, \"match\" FROM pragma_foreign_key_list(?1) ORDER BY id DESC, seq")
            .map_err(err)?;
        let fks = st
            .query_map([&t.name], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, String>(7)?,
                ))
            })
            .map_err(err)?;
        let mut cur: Option<(i64, ForeignKey)> = None;
        for fk in fks.flatten() {
            let (id, table, from, to, upd, del, m) = fk;
            if cur.as_ref().is_none_or(|(i, _)| *i != id) {
                if let Some((_, f)) = cur.take() {
                    t.foreign_keys.push(f);
                }
                cur = Some((
                    id,
                    ForeignKey {
                        table,
                        on_update: upd,
                        on_delete: del,
                        match_: m,
                        ..Default::default()
                    },
                ));
            }
            if let Some((_, f)) = cur.as_mut() {
                f.from.push(from);
                f.to.push(to);
            }
        }
        if let Some((_, f)) = cur {
            t.foreign_keys.push(f);
        }
        Ok(())
    }

    /// The name under which the rowid can be selected, if not shadowed.
    fn rowid_name(t: &Table) -> Option<&'static str> {
        if !t.has_rowid() {
            return None;
        }
        ["rowid", "_rowid_", "oid"]
            .into_iter()
            .find(|n| t.find_column(n).is_none())
    }

    fn value(&self, v: ValueRef, issue: &mut TextIssue) -> Result<Value, String> {
        Ok(match v {
            ValueRef::Null => Value::Null,
            ValueRef::Integer(i) => Value::Integer(i),
            ValueRef::Real(r) => Value::Real(r),
            ValueRef::Blob(b) => Value::Blob(b.to_vec()),
            ValueRef::Text(b) => {
                let (v, i) = self.decoder.decode(b)?;
                *issue = i;
                v
            }
        })
    }

    /// Runs a PRAGMA returning rows of text (integrity_check and friends).
    pub fn pragma_lines(&self, sql: &str) -> Result<Vec<Vec<String>>, String> {
        let mut st = self.conn.prepare(sql).map_err(err)?;
        let n = st.column_count();
        let rows = st
            .query_map([], |r| {
                (0..n)
                    .map(|i| {
                        Ok(match r.get_ref(i)? {
                            ValueRef::Null => String::new(),
                            ValueRef::Integer(v) => v.to_string(),
                            ValueRef::Real(v) => v.to_string(),
                            ValueRef::Text(t) | ValueRef::Blob(t) => {
                                String::from_utf8_lossy(t).into_owned()
                            }
                        })
                    })
                    .collect::<Result<Vec<String>, rusqlite::Error>>()
            })
            .map_err(err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(err)?;
        Ok(rows)
    }
}

impl Backend for Engine {
    fn kind(&self) -> &'static str {
        "engine"
    }

    fn schema(&self) -> &Schema {
        &self.schema
    }

    fn computes_virtual_columns(&self) -> bool {
        true
    }

    fn readable(&self, t: &Table) -> Result<(), String> {
        if !t.columns_known {
            return Err("its columns could not be read (unknown virtual table module?)".into());
        }
        Ok(())
    }

    fn scan(
        &mut self,
        t: &Table,
        limit: Option<u64>,
        sink: &mut RowSink,
    ) -> Result<ScanStats, String> {
        self.readable(t)?;
        let cols = t.output_columns(true);
        let rowid = Self::rowid_name(t);
        let mut sel: Vec<String> = Vec::new();
        if let Some(r) = rowid {
            sel.push(r.to_string());
        }
        sel.extend(cols.iter().map(|&i| sql_quote(&t.columns[i].name)));
        let mut sql = format!("SELECT {} FROM main.{}", sel.join(", "), sql_quote(&t.name));
        if let Some(l) = limit {
            sql.push_str(&format!(" LIMIT {l}"));
        }
        let ok = self
            .conn
            .prepare(&sql)
            .map(|_| ())
            .map_err(|e| format!("{}: {e}", t.name));
        if let Err(e) = ok {
            if rowid.is_some() && t.kind == TableKind::Virtual {
                // Some modules have no rowid: read without it.
                sel.remove(0);
                let mut sql = format!("SELECT {} FROM main.{}", sel.join(", "), sql_quote(&t.name));
                if let Some(l) = limit {
                    sql.push_str(&format!(" LIMIT {l}"));
                }
                return self.scan_sql(t, &sql, false, &cols, limit, sink);
            }
            return Err(e);
        }
        self.scan_sql(t, &sql, rowid.is_some(), &cols, limit, sink)
    }

    fn count(&mut self, t: &Table) -> Result<u64, String> {
        self.readable(t)?;
        self.conn
            .query_row(
                &format!("SELECT count(*) FROM main.{}", sql_quote(&t.name)),
                [],
                |r| r.get::<_, i64>(0),
            )
            .map(|n| n as u64)
            .map_err(|e| format!("{}: {e}", t.name))
    }

    fn take_warnings(&mut self) -> Vec<String> {
        std::mem::take(&mut self.warnings)
    }

    fn describe(&self) -> J {
        json!({
            "backend": "engine",
            "sqliteVersion": rusqlite::version(),
            "snapshot": self.snapshot,
            "pageCount": self.page_count,
            "encoding": self.encoding,
            "journalMode": self.journal_mode,
            "walApplied": self.wal_processed,
            "journalApplied": self.journal_applied,
        })
    }

    fn wal_processed(&self) -> bool {
        self.wal_processed
    }

    fn as_engine(&self) -> Option<&Engine> {
        Some(self)
    }
}

impl Engine {
    fn scan_sql(
        &mut self,
        t: &Table,
        sql: &str,
        with_rowid: bool,
        cols: &[usize],
        limit: Option<u64>,
        sink: &mut RowSink,
    ) -> Result<ScanStats, String> {
        let mut stats = ScanStats::default();
        let mut st = self
            .conn
            .prepare(sql)
            .map_err(|e| format!("{}: {e}", t.name))?;
        let mut rows = st.query([]).map_err(|e| format!("{}: {e}", t.name))?;
        let off = usize::from(with_rowid);
        loop {
            let r = match rows.next() {
                Ok(Some(r)) => r,
                Ok(None) => break,
                Err(e) => {
                    stats
                        .errors
                        .push(format!("after {} row(s): {e}", stats.rows));
                    break;
                }
            };
            let rowid = if with_rowid {
                r.get::<_, Option<i64>>(0).map_err(err)?
            } else {
                None
            };
            let mut values = Vec::with_capacity(cols.len());
            for (k, &c) in cols.iter().enumerate() {
                let mut issue = TextIssue::None;
                let v = r.get_ref(k + off).map_err(err)?;
                let v = self
                    .value(v, &mut issue)
                    .map_err(|e| format!("{}.{}: {e}", t.name, t.columns[c].name))?;
                if issue != TextIssue::None {
                    let tc = stats.text.entry(t.columns[c].name.clone()).or_default();
                    match issue {
                        TextIssue::Lossy => tc.lossy += 1,
                        TextIssue::Fallback => tc.fallback += 1,
                        TextIssue::Preserved => tc.preserved += 1,
                        TextIssue::None => {}
                    }
                }
                values.push(v);
            }
            stats.rows += 1;
            sink(Row { rowid, values })?;
        }
        if limit.is_some_and(|l| stats.rows >= l) {
            stats.limited = true;
        }
        Ok(stats)
    }
}

#[cfg(test)]
mod tests {
    use super::file_uri;
    use std::path::Path;

    #[test]
    fn uri_encoding() {
        let u = file_uri(Path::new("/tmp/a b/c#d?e%f.db"), "mode=ro").unwrap();
        #[cfg(unix)]
        assert_eq!(u, "file:///tmp/a%20b/c%23d%3Fe%25f.db?mode=ro");
        assert!(u.starts_with("file:///"));
        #[cfg(windows)]
        {
            let u = file_uri(Path::new(r"C:\x y\z.db"), "a=1").unwrap();
            assert_eq!(u, "file:///C:/x%20y/z.db?a=1");
            let u = file_uri(Path::new(r"\\srv\share\z.db"), "a=1").unwrap();
            assert_eq!(u, "file:////srv/share/z.db?a=1");
        }
    }
}
