//! Visual FoxPro database containers (`.dbc` + `.dct` + `.dcx`).
//!
//! A DBC is itself a VFP table with the documented columns OBJECTID,
//! PARENTID, OBJECTTYPE, OBJECTNAME, PROPERTY, CODE, RIINFO and USER.
//! Its objects (Database, Table, Field, Index, Relation, View, Connection)
//! hold what free tables cannot: long table and field names, indexes,
//! relations with referential-integrity rules, views, and the database's
//! stored procedures. PROPERTY is a binary memo of length-prefixed
//! entries whose ids are not publicly documented; every entry is listed
//! with its raw id and decoded value, and the ids below -- confirmed
//! against a real VFP-written container -- are also named.

use crate::table::{Table, Value};
use serde_json::{Value as J, json};
use std::path::{Path, PathBuf};

pub struct Object {
    pub id: i64,
    pub parent: i64,
    pub otype: String,
    pub name: String,
    pub property: Option<Vec<u8>>,
    pub code: Option<String>,
    pub riinfo: Option<String>,
}

pub fn read_objects(path: &Path, encoding: Option<&str>) -> Result<(Table, Vec<Object>), String> {
    let mut t = Table::open(path, encoding)?;
    let col = |name: &str| {
        t.data_fields()
            .position(|(_, f)| f.name.eq_ignore_ascii_case(name))
            .ok_or_else(|| {
                format!(
                    "{}: no {name} column; not a database container",
                    path.display()
                )
            })
    };
    let (ci, cp, ct, cn, cprop, ccode, cri) = (
        col("OBJECTID")?,
        col("PARENTID")?,
        col("OBJECTTYPE")?,
        col("OBJECTNAME")?,
        col("PROPERTY").ok(),
        col("CODE").ok(),
        col("RIINFO").ok(),
    );
    let mut objects = Vec::new();
    t.for_each_row(|tt, row| {
        if row.deleted {
            return Ok(());
        }
        let v = &row.values;
        let num = |i: usize| match &v[i] {
            Value::Number(n) => n.parse().unwrap_or(0),
            _ => 0,
        };
        let text = |i: usize| match &v[i] {
            Value::Text(s) => s.trim().to_string(),
            _ => String::new(),
        };
        let bytes = |i: Option<usize>| match i.map(|i| &v[i]) {
            Some(Value::Blob(b)) => Some(b.clone()),
            Some(Value::Text(s)) if !s.is_empty() => Some(s.as_bytes().to_vec()),
            _ => None,
        };
        let opt_text = |i: Option<usize>| match i.map(|i| &v[i]) {
            Some(Value::Text(s)) if !s.trim().is_empty() => Some(s.clone()),
            Some(Value::Blob(b)) if !b.is_empty() => Some(tt.encoding.decode(b)),
            _ => None,
        };
        objects.push(Object {
            id: num(ci),
            parent: num(cp),
            otype: text(ct),
            name: text(cn),
            property: bytes(cprop),
            code: opt_text(ccode),
            riinfo: opt_text(cri)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
        });
        Ok(())
    })?;
    objects.sort_by_key(|o| o.id);
    Ok((t, objects))
}

/// Splits a PROPERTY memo into (id, value) entries:
/// `[u32 LE total length][u16][u8 id][value...]`, repeated.
/// `None` if the bytes do not chain exactly.
pub fn properties(b: &[u8]) -> Option<Vec<(u8, Vec<u8>)>> {
    let mut out = Vec::new();
    let mut p = 0;
    while p < b.len() {
        if b.len() - p < 4 {
            // Trailing padding.
            if b[p..].iter().all(|&c| c == 0) {
                break;
            }
            return None;
        }
        let len = u32::from_le_bytes(b[p..p + 4].try_into().unwrap()) as usize;
        if len == 0 && b[p..].iter().all(|&c| c == 0) {
            break;
        }
        if len < 7 || p + len > b.len() {
            return None;
        }
        out.push((b[p + 6], b[p + 7..p + len].to_vec()));
        p += len;
    }
    Some(out)
}

fn property_value(v: &[u8], t: &Table) -> J {
    let v = v.strip_suffix(&[0]).unwrap_or(v);
    let printable = v
        .iter()
        .all(|&c| c >= 0x20 || matches!(c, b'\t' | b'\r' | b'\n'));
    if printable {
        json!(t.encoding.decode(v))
    } else {
        json!({ "hex": hex(v) })
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Property ids observed in VFP-written containers, per object type.
pub fn property_name(otype: &str, id: u8) -> Option<&'static str> {
    Some(match (otype.to_ascii_lowercase().as_str(), id) {
        ("table", 1) => "path",
        ("table", 20) => "primaryKey",
        ("field", 56) => "caption",
        ("index", 17) => "isPrimary",
        ("relation", 13) => "childTag",
        ("relation", 18) => "parentTable",
        ("relation", 19) => "parentTag",
        _ => return None,
    })
}

/// Text value of a named property of `o`.
fn prop_text(o: &Object, t: &Table, name: &str) -> Option<String> {
    properties(o.property.as_deref()?)?
        .into_iter()
        .find_map(|(id, v)| {
            (property_name(&o.otype, id) == Some(name)).then(|| {
                t.encoding
                    .decode(v.strip_suffix(&[0]).unwrap_or(&v))
                    .trim()
                    .to_string()
            })
        })
}

fn object_json(o: &Object, t: &Table) -> J {
    let mut m = serde_json::Map::new();
    m.insert("id".into(), json!(o.id));
    m.insert("parent".into(), json!(o.parent));
    m.insert("type".into(), json!(o.otype));
    m.insert("name".into(), json!(o.name));
    if let Some(p) = &o.property {
        m.insert(
            "properties".into(),
            match properties(p) {
                Some(list) => J::Array(
                    list.iter()
                        .map(|(id, v)| match property_name(&o.otype, *id) {
                            Some(n) => {
                                json!({ "id": id, "name": n, "value": property_value(v, t) })
                            }
                            None => json!({ "id": id, "value": property_value(v, t) }),
                        })
                        .collect(),
                ),
                None => json!({ "hex": hex(p) }),
            },
        );
    }
    if let Some(c) = &o.code {
        m.insert("code".into(), json!(c));
    }
    if let Some(r) = &o.riinfo {
        m.insert("riinfo".into(), json!(r));
    }
    J::Object(m)
}

/// Property values that look like SQL (views keep their SELECT there).
fn sql_of(o: &Object, t: &Table) -> Option<String> {
    let props = properties(o.property.as_deref()?)?;
    props.iter().find_map(|(_, v)| {
        let s = t.encoding.decode(v.strip_suffix(&[0]).unwrap_or(v));
        s.trim_start()
            .to_ascii_lowercase()
            .starts_with("select")
            .then(|| s.trim().to_string())
    })
}

pub fn describe(path: &Path, encoding: Option<&str>) -> Result<J, String> {
    let (t, objects) = read_objects(path, encoding)?;
    let children = |id: i64, ty: &str| -> Vec<&Object> {
        objects
            .iter()
            .filter(|o| o.parent == id && o.otype.eq_ignore_ascii_case(ty))
            .collect()
    };
    let names =
        |v: Vec<&Object>| -> Vec<String> { v.into_iter().map(|o| o.name.clone()).collect() };
    let of_type = |ty: &'static str| {
        objects
            .iter()
            .filter(move |o| o.otype.eq_ignore_ascii_case(ty))
    };

    let tables: Vec<J> = of_type("Table")
        .map(|o| {
            json!({
                "name": o.name,
                "id": o.id,
                "path": prop_text(o, &t, "path"),
                "primaryKey": prop_text(o, &t, "primaryKey"),
                "fields": children(o.id, "Field").into_iter().map(|f| json!({
                    "name": f.name, "caption": prop_text(f, &t, "caption"),
                })).collect::<Vec<_>>(),
                "indexes": names(children(o.id, "Index")),
            })
        })
        .collect();
    let views: Vec<J> = of_type("View")
        .map(|o| json!({ "name": o.name, "id": o.id, "fields": names(children(o.id, "Field")), "sql": sql_of(o, &t) }))
        .collect();
    // A Relation object's parent is the child table.
    let relations: Vec<J> = of_type("Relation")
        .map(|r| {
            let child = objects
                .iter()
                .find(|o| o.id == r.parent)
                .map(|o| o.name.clone());
            json!({
                "name": r.name,
                "id": r.id,
                "childTable": child,
                "childTag": prop_text(r, &t, "childTag"),
                "parentTable": prop_text(r, &t, "parentTable"),
                "parentTag": prop_text(r, &t, "parentTag"),
                "riinfo": r.riinfo,
            })
        })
        .collect();
    let connections: Vec<J> = of_type("Connection")
        .map(|o| json!({ "name": o.name, "id": o.id }))
        .collect();
    let stored = objects
        .iter()
        .find(|o| {
            o.otype.eq_ignore_ascii_case("Database")
                && o.name.eq_ignore_ascii_case("StoredProceduresSource")
        })
        .and_then(|o| o.code.clone());

    Ok(json!({
        "file": path.display().to_string(),
        "encoding": t.encoding.name,
        "tables": tables,
        "relations": relations,
        "views": views,
        "connections": connections,
        "storedProcedures": stored,
        "objects": objects.iter().map(|o| object_json(o, &t)).collect::<Vec<_>>(),
        "warnings": t.warnings,
    }))
}

/// Resolves a VFP backlink (a Windows path relative to the table) to a
/// file on this machine, ignoring case.
pub fn resolve_backlink(table: &Path, backlink: &str) -> Option<PathBuf> {
    let dir = table
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let raw = backlink.trim().replace('\\', "/");
    let absolute = raw.starts_with('/') || (raw.len() > 1 && raw.as_bytes()[1] == b':');
    let candidate = (!absolute).then(|| dir.join(&raw));
    if let Some(c) = candidate.as_ref().filter(|c| c.is_file()) {
        return Some(c.clone());
    }
    // Absolute Windows path or different case: look for the file name in
    // the candidate's directory, beside the table, and one level up.
    let file = raw.rsplit('/').next()?.to_string();
    let dirs = [
        candidate
            .as_ref()
            .and_then(|c| c.parent())
            .map(Path::to_path_buf),
        Some(dir.to_path_buf()),
        Some(dir.join("..")),
    ];
    for d in dirs.into_iter().flatten() {
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().eq_ignore_ascii_case(&file) && e.path().is_file()
                {
                    return Some(e.path());
                }
            }
        }
    }
    None
}

/// Long table/field names for `table` from its DBC. Returns the long
/// table name; fills `table.long_names`. Field names are matched in
/// order and only accepted when the DBF's 10-character name is a prefix
/// of the long name.
pub fn apply_long_names(table: &mut Table, dbc: &Path) -> Result<Option<String>, String> {
    let (_, objects) = read_objects(dbc, None)?;
    let stem = table.name();
    let Some(tobj) = objects
        .iter()
        .find(|o| o.otype.eq_ignore_ascii_case("Table") && o.name.eq_ignore_ascii_case(&stem))
        .or_else(|| {
            // Long table name differs from the file name: match the stored path.
            objects.iter().find(|o| {
                o.otype.eq_ignore_ascii_case("Table")
                    && o.property.as_deref().and_then(properties).is_some_and(|p| {
                        p.iter().any(|(_, v)| {
                            let s = String::from_utf8_lossy(v)
                                .to_ascii_lowercase()
                                .replace('\\', "/");
                            let s = s.trim_end_matches('\0');
                            s.rsplit('/').next().is_some_and(|f| {
                                f.strip_suffix(".dbf")
                                    .is_some_and(|f| f.eq_ignore_ascii_case(&stem))
                            })
                        })
                    })
            })
        })
    else {
        return Ok(None);
    };
    let fields: Vec<&Object> = objects
        .iter()
        .filter(|o| o.parent == tobj.id && o.otype.eq_ignore_ascii_case("Field"))
        .collect();
    let data: Vec<(usize, String)> = table
        .data_fields()
        .map(|(i, f)| (i, f.name.clone()))
        .collect();
    if fields.len() == data.len() {
        for ((i, short), o) in data.iter().zip(fields) {
            if o.name
                .to_ascii_uppercase()
                .starts_with(&short.to_ascii_uppercase())
                && &o.name != short
            {
                table.long_names.insert(*i, o.name.clone());
            }
        }
    } else {
        table.warnings.push(format!(
            "the DBC lists {} fields for {} but the table has {}; long names not applied",
            fields.len(),
            tobj.name,
            data.len()
        ));
    }
    Ok(Some(tobj.name.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn property_chain() {
        let mut b = Vec::new();
        for (id, v) in [(1u8, b"abc\0".as_slice()), (9, b"x > 0\0")] {
            b.extend_from_slice(&((7 + v.len()) as u32).to_le_bytes());
            b.extend_from_slice(&[1, 0, id]);
            b.extend_from_slice(v);
        }
        let p = properties(&b).unwrap();
        assert_eq!(p, vec![(1, b"abc\0".to_vec()), (9, b"x > 0\0".to_vec())]);
        assert!(properties(&[5, 0, 0, 0, 1]).is_none());
    }
}
