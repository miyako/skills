//! Shared helpers: temporary directories, fixture databases built with the
//! official SQLite engine (through rusqlite), and logical snapshots of a
//! database as seen by either backend.

#![allow(dead_code)]

use rusqlite::Connection;
use sqlite2json::backend::{self, BackendChoice, Options};
use sqlite2json::model::{Generated, TableKind, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub struct Tmp(pub PathBuf);

impl Tmp {
    pub fn new(name: &str) -> Tmp {
        let p =
            std::env::temp_dir().join(format!("sqlite2json-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Tmp(p)
    }
    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Creates a database with `sql` (and optional page size / encoding
/// pragmas executed first) and closes it.
pub fn make_db(path: &Path, pragmas: &str, sql: &str) {
    let _ = std::fs::remove_file(path);
    let c = Connection::open(path).unwrap();
    c.execute_batch(pragmas).unwrap();
    c.execute_batch(sql).unwrap();
    drop(c);
}

/// A comparable value: reals by bit pattern.
#[derive(Debug, Clone, PartialEq)]
pub enum V {
    Null,
    I(i64),
    R(u64),
    T(String),
    B(Vec<u8>),
    Bad(Vec<u8>),
}

pub fn v(x: &Value) -> V {
    match x {
        Value::Null => V::Null,
        Value::Integer(i) => V::I(*i),
        Value::Real(r) => V::R(r.to_bits()),
        Value::Text(s) => V::T(s.clone()),
        Value::Blob(b) => V::B(b.clone()),
        Value::Invalid { raw, .. } => V::Bad(raw.clone()),
    }
}

/// rowid and named values of one row.
pub type RowSnap = (Option<i64>, Vec<(String, V)>);

#[derive(Debug, PartialEq)]
pub struct TableSnap {
    pub kind: String,
    pub columns: Vec<String>,
    pub without_rowid: bool,
    pub strict: bool,
    pub rowid_alias: Option<usize>,
    pub autoincrement: bool,
    pub sequence: Option<i64>,
    pub primary_key: Vec<String>,
    pub indexes: Vec<String>,
    pub foreign_keys: Vec<String>,
    /// (rowid, values by column name) for readable tables.
    pub rows: Option<Vec<RowSnap>>,
}

#[derive(Debug, PartialEq)]
pub struct Snap {
    pub tables: BTreeMap<String, TableSnap>,
    pub views: Vec<String>,
    pub triggers: Vec<String>,
}

pub fn opts(b: BackendChoice) -> Options {
    Options {
        backend: b,
        ..Default::default()
    }
}

/// Everything a backend reports about a database, normalised for
/// comparison. VIRTUAL generated columns (not stored) and hidden virtual
/// table columns are left out of rows; virtual tables' rows are only
/// collected by the engine and dropped before comparing.
pub fn snapshot(path: &Path, o: &Options) -> Snap {
    let mut op = backend::open(path, o).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let b = op.backend.as_mut();
    let schema = b.schema().clone();
    let mut tables = BTreeMap::new();
    for t in &schema.tables {
        let cols = t
            .columns
            .iter()
            .filter(|c| !c.hidden)
            .map(|c| {
                format!(
                    "{}|{:?}|nn={}|def={:?}|pk={}|coll={:?}|gen={:?}",
                    c.name, c.declared_type, c.not_null, c.default, c.pk, c.collation, c.generated
                )
            })
            .collect();
        let mut indexes: Vec<String> = t
            .indexes
            .iter()
            .map(|ix| {
                format!(
                    "{}|u={}|{}|partial={}|root={:?}|{:?}",
                    ix.name,
                    ix.unique,
                    ix.origin,
                    ix.partial,
                    ix.root_page,
                    ix.columns
                        .iter()
                        .map(|c| format!(
                            "{:?}/{:?}/{}/{:?}",
                            c.name, c.expression, c.desc, c.collation
                        ))
                        .collect::<Vec<_>>()
                )
            })
            .collect();
        indexes.sort();
        let foreign_keys = t
            .foreign_keys
            .iter()
            .map(|f| {
                format!(
                    "{:?}->{}{:?} upd={} del={} m={}",
                    f.from, f.table, f.to, f.on_update, f.on_delete, f.match_
                )
            })
            .collect();
        let rows = if t.kind != TableKind::Virtual && b.readable(t).is_ok() {
            let out = t.output_columns(b.computes_virtual_columns());
            let names: Vec<String> = out.iter().map(|&i| t.columns[i].name.clone()).collect();
            let keep: Vec<bool> = out
                .iter()
                .map(|&i| t.columns[i].generated != Some(Generated::Virtual))
                .collect();
            let mut rows = Vec::new();
            let stats = b
                .scan(t, None, &mut |r| {
                    let vals = r
                        .values
                        .iter()
                        .zip(&names)
                        .zip(&keep)
                        .filter(|(_, k)| **k)
                        .map(|((x, n), _)| (n.clone(), v(x)))
                        .collect();
                    rows.push((r.rowid, vals));
                    Ok(())
                })
                .unwrap_or_else(|e| panic!("{}: {e}", t.name));
            assert!(stats.complete(), "{}: {:?}", t.name, stats.errors);
            Some(rows)
        } else {
            None
        };
        tables.insert(
            t.name.clone(),
            TableSnap {
                kind: t.kind.name().into(),
                columns: cols,
                without_rowid: t.without_rowid,
                strict: t.strict,
                rowid_alias: t.rowid_alias,
                autoincrement: t.autoincrement,
                sequence: t.sequence,
                primary_key: t.primary_key(),
                indexes,
                foreign_keys,
                rows,
            },
        );
    }
    Snap {
        tables,
        views: schema
            .views
            .iter()
            .map(|v| format!("{}:{:?}", v.name, v.sql))
            .collect(),
        triggers: schema
            .triggers
            .iter()
            .map(|t| format!("{}:{}:{:?}", t.name, t.table, t.sql))
            .collect(),
    }
}

/// Asserts that the engine and the raw parser see the same database.
pub fn assert_same(path: &Path) {
    assert_same_with(path, &Options::default());
}

pub fn assert_same_with(path: &Path, base: &Options) {
    let e = snapshot(
        path,
        &Options {
            backend: BackendChoice::Engine,
            ..base.clone()
        },
    );
    let r = snapshot(
        path,
        &Options {
            backend: BackendChoice::Raw,
            ..base.clone()
        },
    );
    assert_eq!(e.views, r.views, "views");
    assert_eq!(e.triggers, r.triggers, "triggers");
    assert_eq!(
        e.tables.keys().collect::<Vec<_>>(),
        r.tables.keys().collect::<Vec<_>>(),
        "table names"
    );
    for (name, et) in &e.tables {
        let rt = &r.tables[name];
        if et.kind == "virtual" {
            assert_eq!(rt.kind, "virtual");
            continue;
        }
        assert_eq!(et.kind, rt.kind, "{name}: kind");
        assert_eq!(et.columns, rt.columns, "{name}: columns");
        assert_eq!(et.without_rowid, rt.without_rowid, "{name}: without rowid");
        assert_eq!(et.strict, rt.strict, "{name}: strict");
        assert_eq!(et.rowid_alias, rt.rowid_alias, "{name}: rowid alias");
        assert_eq!(et.autoincrement, rt.autoincrement, "{name}: autoincrement");
        assert_eq!(et.sequence, rt.sequence, "{name}: sequence");
        assert_eq!(et.primary_key, rt.primary_key, "{name}: primary key");
        assert_eq!(et.indexes, rt.indexes, "{name}: indexes");
        assert_eq!(et.foreign_keys, rt.foreign_keys, "{name}: foreign keys");
        let (er, rr) = (et.rows.as_ref().unwrap(), rt.rows.as_ref().unwrap());
        assert_eq!(er.len(), rr.len(), "{name}: row count");
        for (k, (a, b)) in er.iter().zip(rr).enumerate() {
            assert_eq!(a.1, b.1, "{name}: row {k}");
            // The engine cannot select the rowid when columns named rowid,
            // oid and _rowid_ shadow it; the raw parser still knows it.
            if a.0.is_some() {
                assert_eq!(a.0, b.0, "{name}: rowid of row {k}");
            }
        }
    }
}

/// Rows of a table read with the official engine directly, for checking
/// expectations independently of both backends.
pub fn count(path: &Path, table: &str) -> i64 {
    let c = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    c.query_row(&format!("SELECT count(*) FROM \"{table}\""), [], |r| {
        r.get(0)
    })
    .unwrap()
}

/// Deterministic pseudo-random numbers.
pub struct Lcg(pub u64);
impl Lcg {
    pub fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
}
