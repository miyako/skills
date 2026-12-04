//! Schema discovery from the sqlite_schema B-tree (root page 1), with the
//! stored SQL parsed by `sqlparse` for column, key and index details.

use super::btree::{Limits, Walker};
use super::pager::PageSource;
use super::record::{self, Field};
use crate::model::{Index, Schema, Table, TableKind, Trigger, View, is_shadow};
use crate::sqlparse::{self, ParsedTable};
use crate::text::TextDecoder;
use std::collections::HashMap;

pub struct RawSchema {
    pub schema: Schema,
    /// Parsed definitions by lower-case table name.
    pub parsed: HashMap<String, ParsedTable>,
    pub warnings: Vec<String>,
    /// Structural errors in the sqlite_schema B-tree.
    pub errors: Vec<String>,
}

fn text(f: Option<&Field>, dec: &TextDecoder) -> Option<String> {
    match f {
        Some(Field::Text(b)) => match dec.decode(b) {
            Ok((crate::model::Value::Text(s), _)) => Some(s),
            _ => Some(String::from_utf8_lossy(b).into_owned()),
        },
        _ => None,
    }
}

fn normalise_collation(c: Option<String>) -> Option<String> {
    c.filter(|c| !c.eq_ignore_ascii_case("BINARY"))
}

pub fn read(src: &dyn PageSource, usable: usize, dec: &TextDecoder, lim: Limits) -> RawSchema {
    let mut rows = Vec::new();
    let mut warnings = Vec::new();
    let mut walker = Walker::new(src, 1, true, usable, lim);
    for e in walker.by_ref() {
        match record::decode(&e.payload) {
            Ok(f) => {
                let root = match f.get(3) {
                    Some(Field::Int(n)) if *n > 0 && *n <= u32::MAX as i64 => Some(*n as u32),
                    _ => None,
                };
                rows.push((
                    text(f.first(), dec).unwrap_or_default(),
                    text(f.get(1), dec).unwrap_or_default(),
                    text(f.get(2), dec).unwrap_or_default(),
                    root,
                    text(f.get(4), dec),
                ));
            }
            Err(err) => warnings.push(format!(
                "sqlite_schema record on page {} cell {} unreadable: {err}",
                e.page, e.cell
            )),
        }
    }
    let errors: Vec<String> = walker.errors.iter().map(|e| e.to_string()).collect();
    let mut s = Schema::default();
    let mut parsed = HashMap::new();
    let vtabs: Vec<(String, String)> = rows
        .iter()
        .filter(|r| r.0 == "table")
        .filter_map(|r| {
            let sql = r.4.as_deref()?;
            let (m, _) = sqlparse::parse_create_virtual(sql).ok()?;
            Some((r.1.clone(), m))
        })
        .collect();
    for (ty, name, tbl, root, sql) in &rows {
        s.objects
            .push((ty.clone(), name.clone(), tbl.clone(), sql.clone()));
        match ty.as_str() {
            "table" => {
                let sql_text = sql.clone().unwrap_or_default();
                let is_virtual = sql_text
                    .trim_start()
                    .get(..14)
                    .is_some_and(|p| p.eq_ignore_ascii_case("CREATE VIRTUAL"));
                let kind = if name.to_ascii_lowercase().starts_with("sqlite_") {
                    TableKind::Internal
                } else if is_virtual {
                    TableKind::Virtual
                } else if is_shadow(name, &vtabs) {
                    TableKind::Shadow
                } else {
                    TableKind::Table
                };
                let mut t = Table::new(name, kind);
                t.root_page = *root;
                t.sql = sql.clone();
                if is_virtual {
                    match sqlparse::parse_create_virtual(&sql_text) {
                        Ok((m, args)) => {
                            if let Some(cols) = sqlparse::virtual_columns(&m, &args) {
                                t.columns = cols
                                    .into_iter()
                                    .map(|n| crate::model::Column {
                                        name: n,
                                        ..Default::default()
                                    })
                                    .collect();
                                t.columns_known = true;
                            }
                            t.module = Some(m);
                        }
                        Err(e) => warnings.push(format!("{name}: virtual table definition: {e}")),
                    }
                    t.root_page = None;
                } else {
                    match sqlparse::parse_create_table(&sql_text) {
                        Ok(p) => {
                            t.columns = p.columns.clone();
                            for c in t.columns.iter_mut() {
                                c.collation = normalise_collation(c.collation.take());
                            }
                            t.columns_known = true;
                            t.without_rowid = p.without_rowid;
                            t.strict = p.strict;
                            t.rowid_alias = p.rowid_alias;
                            t.autoincrement = p.autoincrement;
                            t.foreign_keys = p.foreign_keys.clone();
                            parsed.insert(name.to_ascii_lowercase(), p);
                        }
                        Err(e) => warnings.push(format!(
                            "{name}: the CREATE TABLE statement could not be parsed ({e}); \
                             columns are named c0, c1, ..."
                        )),
                    }
                    if t.root_page.is_none() {
                        warnings.push(format!("{name}: no root page in sqlite_schema"));
                    }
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
            "index" => {}
            other => warnings.push(format!(
                "sqlite_schema: unknown object type {other:?} ({name})"
            )),
        }
    }
    // Indexes, attached to their tables.
    for (ty, name, tbl, root, sql) in &rows {
        if ty != "index" {
            continue;
        }
        let Some(t) = s
            .tables
            .iter_mut()
            .find(|t| t.name.eq_ignore_ascii_case(tbl))
        else {
            warnings.push(format!("index {name} belongs to unknown table {tbl}"));
            continue;
        };
        let mut ix = Index {
            name: name.clone(),
            table: t.name.clone(),
            root_page: *root,
            sql: sql.clone(),
            ..Default::default()
        };
        match sql {
            Some(sql) => match sqlparse::parse_create_index(sql) {
                Ok(p) => {
                    ix.origin = "c".into();
                    ix.unique = p.unique;
                    ix.partial = p.partial;
                    ix.columns = p.columns;
                }
                Err(e) => {
                    warnings.push(format!("index {name}: definition could not be parsed: {e}"))
                }
            },
            None => {
                // sqlite_autoindex_<table>_<n>: the n-th key constraint.
                let n = name
                    .rsplit('_')
                    .next()
                    .and_then(|n| n.parse::<usize>().ok());
                let auto = parsed
                    .get(&t.name.to_ascii_lowercase())
                    .map(|p| p.auto_indexes())
                    .unwrap_or_default();
                match n.and_then(|n| auto.get(n.wrapping_sub(1))) {
                    Some((primary, cols)) => {
                        ix.origin = if *primary { "pk".into() } else { "u".into() };
                        ix.unique = true;
                        ix.columns = cols.clone();
                    }
                    None => warnings.push(format!(
                        "automatic index {name}: no matching UNIQUE or PRIMARY KEY constraint"
                    )),
                }
            }
        }
        for c in ix.columns.iter_mut() {
            if c.collation.is_none()
                && let Some(n) = &c.name
                && let Some(i) = t.find_column(n)
            {
                c.collation = t.columns[i].collation.clone();
            }
            c.collation = normalise_collation(c.collation.take());
            if let Some(n) = &c.name
                && let Some(i) = t.find_column(n)
            {
                c.name = Some(t.columns[i].name.clone());
            }
        }
        t.indexes.push(ix);
    }
    // AUTOINCREMENT counters.
    let seq_root = s
        .tables
        .iter()
        .find(|t| t.name.eq_ignore_ascii_case("sqlite_sequence"))
        .and_then(|t| t.root_page);
    if let Some(root) = seq_root {
        let mut seqs = HashMap::new();
        for e in Walker::new(src, root, true, usable, lim) {
            if let Ok(f) = record::decode(&e.payload)
                && let (Some(n), Some(Field::Int(v))) = (text(f.first(), dec), f.get(1))
            {
                seqs.insert(n.to_ascii_lowercase(), *v);
            }
        }
        for t in s.tables.iter_mut() {
            t.sequence = seqs.get(&t.name.to_ascii_lowercase()).copied();
        }
    }
    RawSchema {
        schema: s,
        parsed,
        warnings,
        errors,
    }
}
