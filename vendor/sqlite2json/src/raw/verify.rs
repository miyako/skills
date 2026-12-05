//! Structural verification by the raw parser: every B-tree, record and
//! overflow chain, the freelist, pointer-map and lock-byte pages, and an
//! account of every page of the snapshot (each used exactly once).

use super::RawBackend;
use super::btree::Walker;
use super::pager::PageSource;
use super::record;
use crate::model::TableKind;
use serde_json::{Value as J, json};
use std::collections::HashMap;

pub struct Check {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

impl Check {
    pub fn json(&self) -> J {
        json!({ "check": self.name, "ok": self.ok, "detail": self.detail })
    }
}

fn be32(b: &[u8], o: usize) -> u32 {
    u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

pub fn verify(rb: &RawBackend) -> Vec<Check> {
    let mut checks = Vec::new();
    let mut add = |name: &str, ok: bool, detail: String| {
        checks.push(Check {
            name: name.into(),
            ok,
            detail,
        })
    };
    let p = &rb.pager;
    let n = p.page_count;
    let mut owner: HashMap<u32, String> = HashMap::new();
    let mut dup: Vec<String> = Vec::new();
    let mut claim = |pg: u32, what: &str, dup: &mut Vec<String>| {
        if let Some(prev) = owner.insert(pg, what.to_string()) {
            dup.push(format!("page {pg} used by {prev} and {what}"));
        }
    };

    // WAL.
    if let Some(w) = &rb.wal {
        // Stale frames from an earlier WAL generation (other salts) and an
        // incomplete last frame are normal after a crash; a checksum
        // mismatch inside the log is not.
        let ok = !w
            .stop_reason
            .as_ref()
            .is_some_and(|r| r.contains("checksum"));
        add(
            "wal",
            ok,
            format!(
                "{} frame(s), {} valid, {} commit(s); snapshot of {} page(s) from {} frame(s); {} uncommitted frame(s) ignored{}",
                w.frames,
                w.valid_frames,
                w.commits,
                w.pages,
                w.committed_frames,
                w.uncommitted_frames(),
                w.stop_reason
                    .as_ref()
                    .map(|r| format!("; {r}"))
                    .unwrap_or_default()
            ),
        );
    } else if let Some(e) = &rb.wal_error {
        add("wal", false, format!("write-ahead log unusable: {e}"));
    }

    // B-trees: sqlite_schema, tables, indexes.
    let mut trees: Vec<(String, u32, bool, Option<String>)> =
        vec![("sqlite_schema".into(), 1, true, None)];
    for t in &rb.schema.tables {
        if t.kind == TableKind::Virtual {
            continue;
        }
        if let Some(r) = t.root_page {
            trees.push((format!("table {}", t.name), r, !t.without_rowid, None));
        }
        for ix in &t.indexes {
            if let Some(r) = ix.root_page {
                // A WITHOUT ROWID primary key shares the table's B-tree.
                if Some(r) == t.root_page {
                    continue;
                }
                trees.push((
                    format!("index {}", ix.name),
                    r,
                    false,
                    (!ix.partial).then(|| t.name.clone()),
                ));
            }
        }
    }
    let mut counts: HashMap<String, u64> = HashMap::new();
    let mut tree_errors = Vec::new();
    let mut record_errors = 0u64;
    let mut first_record_error = None;
    let mut max_depth = 0;
    let mut notes = Vec::new();
    for (name, root, table, _) in &trees {
        if *root == 0 || *root > n {
            tree_errors.push(format!("{name}: root page {root} outside 1..={n}"));
            continue;
        }
        let mut w = Walker::new(p, *root, *table, p.usable as usize, rb.limits);
        let mut entries = 0u64;
        for e in w.by_ref() {
            entries += 1;
            if let Err(err) = record::decode(&e.payload) {
                record_errors += 1;
                first_record_error.get_or_insert_with(|| {
                    format!("{name}, page {} cell {}: {err}", e.page, e.cell)
                });
            }
        }
        for pg in &w.btree_pages {
            claim(*pg, name, &mut dup);
        }
        for pg in &w.overflow_pages {
            claim(*pg, &format!("{name} (overflow)"), &mut dup);
        }
        for e in &w.errors {
            tree_errors.push(format!("{name}: {e}"));
        }
        notes.extend(w.notes.iter().map(|x| format!("{name}: {x}")));
        max_depth = max_depth.max(w.depth);
        counts.insert(name.clone(), entries);
    }
    add(
        "btrees",
        tree_errors.is_empty(),
        if tree_errors.is_empty() {
            format!(
                "{} B-tree(s) traversed, maximum depth {max_depth}",
                trees.len()
            )
        } else {
            format!(
                "{} problem(s): {}",
                tree_errors.len(),
                tree_errors.join("; ")
            )
        },
    );
    add(
        "records",
        record_errors == 0,
        match &first_record_error {
            None => format!("{} record(s) decoded", counts.values().sum::<u64>()),
            Some(f) => format!("{record_errors} record(s) could not be decoded; first: {f}"),
        },
    );
    // Index entry counts against their tables.
    let mut mismatches = Vec::new();
    for (name, _, _, table) in &trees {
        if let Some(t) = table {
            let tc = counts.get(&format!("table {t}")).copied();
            let ic = counts.get(name).copied();
            if let (Some(tc), Some(ic)) = (tc, ic)
                && tc != ic
            {
                mismatches.push(format!("{name}: {ic} entries, table {t}: {tc} rows"));
            }
        }
    }
    add(
        "indexes",
        mismatches.is_empty(),
        if mismatches.is_empty() {
            "every full index has one entry per table row".into()
        } else {
            mismatches.join("; ")
        },
    );
    if !notes.is_empty() {
        add("overflowChains", true, notes.join("; "));
    }

    // Freelist.
    let h = &rb.header;
    let mut free = 0u64;
    let mut free_err = None;
    let mut trunk = h.first_freelist_trunk;
    let mut trunks = 0u64;
    let max_leaves = (p.usable as usize / 4).saturating_sub(2);
    while trunk != 0 {
        trunks += 1;
        if trunks > n as u64 {
            free_err = Some("freelist trunk chain loops".to_string());
            break;
        }
        let data = match p.read_page(trunk) {
            Ok(d) => d,
            Err(e) => {
                free_err = Some(format!("trunk page {trunk}: {e}"));
                break;
            }
        };
        claim(trunk, "freelist trunk", &mut dup);
        free += 1;
        let k = be32(&data, 4) as usize;
        if k > max_leaves {
            free_err = Some(format!(
                "trunk page {trunk} claims {k} leaves (at most {max_leaves})"
            ));
            break;
        }
        for i in 0..k {
            let leaf = be32(&data, 8 + 4 * i);
            if leaf == 0 || leaf > n {
                free_err = Some(format!("trunk page {trunk} lists invalid leaf page {leaf}"));
                break;
            }
            claim(leaf, "freelist leaf", &mut dup);
            free += 1;
        }
        trunk = be32(&data, 0);
    }
    let free_ok = free_err.is_none() && free == h.freelist_count as u64;
    add(
        "freelist",
        free_ok,
        match free_err {
            Some(e) => e,
            None => format!(
                "{free} free page(s) found, header declares {}",
                h.freelist_count
            ),
        },
    );

    // Pointer-map pages (auto-vacuum) and the lock-byte page.
    let lock = p.lock_byte_page();
    if lock <= n {
        claim(lock, "lock-byte page", &mut dup);
    }
    if h.largest_root != 0 {
        let per = p.usable / 5 + 1;
        let mut k = 0u32;
        loop {
            let mut pg = k.saturating_mul(per).saturating_add(2);
            if pg == lock {
                pg += 1;
            }
            if pg > n || k > n {
                break;
            }
            claim(pg, "pointer map", &mut dup);
            k += 1;
        }
    }

    // Every page accounted for.
    let unused: Vec<u32> = (1..=n).filter(|pg| !owner.contains_key(pg)).collect();
    add(
        "pages",
        unused.is_empty() && dup.is_empty(),
        format!(
            "{n} page(s): {} in use{}{}",
            owner.len(),
            if unused.is_empty() {
                String::new()
            } else {
                format!(
                    "; {} never referenced (first: {:?})",
                    unused.len(),
                    &unused[..unused.len().min(10)]
                )
            },
            if dup.is_empty() {
                String::new()
            } else {
                format!(
                    "; {} referenced twice: {}",
                    dup.len(),
                    dup.iter().take(5).cloned().collect::<Vec<_>>().join("; ")
                )
            }
        ),
    );
    checks
}
