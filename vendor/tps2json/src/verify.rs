//! `verify`: structural checks of a file, reported as JSON. Read-only.

use crate::error::{Diagnostic, Result, Severity};
use crate::output::{Blobs, Layout, RowOptions, decode_row};
use crate::page::RecKind;
use crate::tps::TpsFile;
use serde_json::{Value as J, json};
use std::collections::{BTreeMap, HashSet};

pub fn verify(f: &mut TpsFile) -> Result<J> {
    let mut diags: Vec<Diagnostic> = std::mem::take(&mut f.diags);
    let h = f.src.header.clone();

    // Header lengths: both fields have been observed to equal the file size.
    for (name, v) in [
        ("fileLength1", h.file_length1),
        ("fileLength2", h.file_length2),
    ] {
        if v as u64 != f.src.len {
            diags.push(Diagnostic::new(
                Severity::Warning,
                "header-file-length",
                format!(
                    "header {name} is {v} but the file is {} bytes (truncated, or appended to?)",
                    f.src.len
                ),
            ));
        }
    }

    // Pages: every page found by scanning the page ranges vs. the tree.
    let scanned = f.scan_pages();
    let (mut ok, mut bad, mut unreachable_leaf, mut unreachable_branch) = (0, 0, 0, 0);
    for (n, level, _count, res) in &scanned {
        match res {
            Ok(()) => ok += 1,
            Err(e) => {
                bad += 1;
                let reachable = f.reachable.contains(n);
                diags.push(
                    Diagnostic::new(
                        if reachable {
                            Severity::Error
                        } else {
                            Severity::Info
                        },
                        "page-decode",
                        format!(
                            "{}page does not decode: {e}",
                            if reachable { "" } else { "unreferenced " }
                        ),
                    )
                    .page(*n),
                );
            }
        }
        if !f.recovery && !f.reachable.contains(n) && res.is_ok() {
            if *level == 0 {
                unreachable_leaf += 1;
            } else {
                unreachable_branch += 1;
            }
        }
    }
    if unreachable_leaf + unreachable_branch > 0 {
        diags.push(Diagnostic::new(
            Severity::Info,
            "unreferenced-pages",
            format!(
                "{unreachable_leaf} leaf and {unreachable_branch} branch pages are not part of the page tree \
                 (freed pages awaiting reuse are normal; --recovery reads them)"
            ),
        ));
    }

    // Records: index entries vs data rows.
    let mut rows: BTreeMap<u32, HashSet<u32>> = BTreeMap::new();
    let mut entries: BTreeMap<(u32, u8), Vec<u32>> = BTreeMap::new();
    f.for_each_record(|r| {
        match r.kind() {
            RecKind::Data { table, recno } => {
                rows.entry(table).or_default().insert(recno);
            }
            RecKind::Index {
                table,
                index,
                recno,
            } => entries.entry((table, index)).or_default().push(recno),
            _ => {}
        }
        true
    })?;

    let mut tables = Vec::new();
    for ti in 0..f.tables.len() {
        let t = f.tables[ti].clone();
        let name = f.table_name(&t);
        let empty = HashSet::new();
        let data = rows.get(&t.number).unwrap_or(&empty);
        let mut keys = Vec::new();
        if let Some(def) = &t.def {
            for (k, key) in def.keys.iter().enumerate() {
                let e = entries
                    .get(&(t.number, k as u8))
                    .cloned()
                    .unwrap_or_default();
                let set: HashSet<u32> = e.iter().copied().collect();
                let dangling = e.iter().filter(|r| !data.contains(r)).count();
                let missing = data.iter().filter(|r| !set.contains(r)).count();
                let duplicates = e.len() - set.len();
                if dangling > 0 {
                    diags.push(
                        Diagnostic::new(
                            Severity::Error,
                            "key-dangling",
                            format!(
                                "key {}: {dangling} entries point to rows that do not exist",
                                key.name
                            ),
                        )
                        .table(&name),
                    );
                }
                let optional = key.flags & 0x02 != 0;
                if missing > 0 && !optional {
                    diags.push(
                        Diagnostic::new(
                            Severity::Warning,
                            "key-missing-rows",
                            format!(
                                "key {}: {missing} rows have no entry (the key is not OPT)",
                                key.name
                            ),
                        )
                        .table(&name),
                    );
                }
                if duplicates > 0 {
                    diags.push(
                        Diagnostic::new(
                            Severity::Error,
                            "key-duplicate-entries",
                            format!(
                                "key {}: {duplicates} rows have more than one entry",
                                key.name
                            ),
                        )
                        .table(&name),
                    );
                }
                keys.push(json!({
                    "name": key.name,
                    "entries": e.len(),
                    "dangling": dangling,
                    "rowsWithoutEntry": missing,
                }));
            }
            for (k, _) in entries.range((t.number, 0)..=(t.number, 0xF2)) {
                if k.1 as usize >= def.keys.len() {
                    diags.push(
                        Diagnostic::new(
                            Severity::Warning,
                            "key-undefined",
                            format!("index entries for key number {}, which the definition does not declare", k.1),
                        )
                        .table(&name),
                    );
                }
            }
        }

        // Rows and MEMO/BLOB values decode?
        let mut row_warnings = 0usize;
        let mut orphan_memos = 0usize;
        if let Some(def) = t.def.clone() {
            let layout = Layout::new(&def);
            let o = RowOptions {
                blobs: Blobs::Omit,
                recno: false,
                nested: false,
                memos: true,
                limit: None,
                conv: Default::default(),
            };
            let mut found = Vec::new();
            f.rows(ti, |f, recno, payload| {
                decode_row(f, ti, &layout, &o, recno, payload, &mut None, &mut found)?;
                Ok(true)
            })?;
            row_warnings = found.len();
            let cap = 50;
            let extra = found.len().saturating_sub(cap);
            diags.extend(found.into_iter().take(cap));
            if extra > 0 {
                diags.push(
                    Diagnostic::new(
                        Severity::Warning,
                        "value",
                        format!("{extra} more value warnings not listed"),
                    )
                    .table(&name),
                );
            }
            for (recno, m) in f.memo_keys(t.number) {
                if !data.contains(&recno) {
                    orphan_memos += 1;
                }
                if m as usize >= def.memos.len() {
                    diags.push(
                        Diagnostic::new(
                            Severity::Warning,
                            "memo-undefined",
                            format!("MEMO/BLOB number {m} is not declared by the definition"),
                        )
                        .table(&name)
                        .record(recno),
                    );
                }
            }
            if orphan_memos > 0 {
                diags.push(
                    Diagnostic::new(
                        Severity::Warning,
                        "memo-orphan",
                        format!("{orphan_memos} MEMO/BLOB values belong to rows that do not exist"),
                    )
                    .table(&name),
                );
            }
        }
        tables.push(json!({
            "name": name,
            "number": t.number,
            "rows": t.rows,
            "definition": t.def.is_some(),
            "keys": keys,
            "valueWarnings": row_warnings,
            "orphanMemos": orphan_memos,
        }));
    }

    let errors = diags
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count();
    let warnings = diags
        .iter()
        .filter(|d| d.severity == Severity::Warning)
        .count();
    Ok(json!({
        "file": f.path.display().to_string(),
        "ok": errors == 0,
        "errors": errors,
        "warnings": warnings,
        "recovery": f.recovery,
        "pages": {
            "scanned": scanned.len(),
            "decodable": ok,
            "undecodable": bad,
            "inTree": f.reachable.len(),
            "unreferencedLeaf": unreachable_leaf,
            "unreferencedBranch": unreachable_branch,
        },
        "tree": {
            "depth": f.stats.depth,
            "branchPages": f.stats.branch_pages,
            "leafPages": f.stats.leaf_pages,
            "records": f.stats.records,
        },
        "tables": tables,
        "diagnostics": diags.iter().map(|d| d.to_json()).collect::<Vec<_>>(),
    }))
}
