//! Index file *definitions* (tag names, key and FOR expressions, unique /
//! descending flags). Index keys themselves are not exported: a port
//! rebuilds indexes from the expressions.
//!
//! * `.cdx` -- FoxPro / Visual FoxPro compound index (structural when it
//!   has the table's name). The tag directory is itself a compact index
//!   whose keys are tag names and whose record numbers are the offsets of
//!   the tag headers. Layout follows Harbour's `hbrddcdx.h`.
//! * `.idx` -- FoxPro single index (one CDX-style tag header at 0).
//! * `.ndx` -- dBase III index (expression at offset 24).
//! * `.ntx` -- Clipper index (expression at offset 22).
//! * `.mdx` -- dBase IV production index: reported but not decoded.

use serde_json::{Value as J, json};
use std::path::Path;

const PAGE: usize = 512;

fn le16(d: &[u8], at: usize) -> Option<usize> {
    d.get(at..at + 2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)
}

fn le32(d: &[u8], at: usize) -> Option<u32> {
    d.get(at..at + 4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
}

fn be32(d: &[u8], at: usize) -> Option<u32> {
    d.get(at..at + 4)
        .map(|b| u32::from_be_bytes(b.try_into().unwrap()))
}

fn cstring(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).trim().to_string()
}

/// CDX/IDX tag header at `off` → JSON definition.
fn tag_header(d: &[u8], off: usize, name: Option<String>) -> Result<J, String> {
    let h = d
        .get(off..off + 1024)
        .ok_or("tag header is past the end of the file")?;
    let key_len = le16(h, 12).unwrap();
    let opt = h[14];
    let pool = &h[512..];
    let expr = |pos: usize, len: usize| -> String {
        if len == 0 || pos >= pool.len() {
            String::new()
        } else {
            cstring(&pool[pos..(pos + len).min(pool.len())])
        }
    };
    let (for_pos, for_len) = (le16(h, 504).unwrap(), le16(h, 506).unwrap());
    let (key_pos, key_len_expr) = (le16(h, 508).unwrap(), le16(h, 510).unwrap());
    let mut key = expr(key_pos, key_len_expr);
    let mut cond = expr(for_pos, for_len);
    // Older FoxPro writers leave the position/length slots empty and just
    // store "key\0for\0" at the start of the pool.
    if key.is_empty() {
        let mut parts = pool.split(|&b| b == 0);
        key = String::from_utf8_lossy(parts.next().unwrap_or(&[]))
            .trim()
            .to_string();
        if opt & 0x08 != 0 {
            cond = String::from_utf8_lossy(parts.next().unwrap_or(&[]))
                .trim()
                .to_string();
        }
    }
    let mut o = serde_json::Map::new();
    if let Some(n) = name {
        o.insert("tag".into(), json!(n));
    }
    o.insert("key".into(), json!(key));
    o.insert(
        "for".into(),
        if cond.is_empty() {
            J::Null
        } else {
            json!(cond)
        },
    );
    o.insert("unique".into(), json!(opt & 0x01 != 0));
    o.insert("descending".into(), json!(le16(h, 502).unwrap() != 0));
    o.insert("keyLength".into(), json!(key_len));
    o.insert("options".into(), json!(format!("0x{opt:02X}")));
    Ok(J::Object(o))
}

/// Walks a compact-index B-tree rooted at `root` and returns (key, recno)
/// pairs from its leaves, left to right.
fn leaf_keys(d: &[u8], root: usize, key_len: usize) -> Result<Vec<(Vec<u8>, u32)>, String> {
    let page = |p: usize| {
        d.get(p..p + PAGE)
            .ok_or_else(|| format!("index page 0x{p:X} is past the end of the file"))
    };
    // Descend to the leftmost leaf.
    let mut p = root;
    for _ in 0..64 {
        let n = page(p)?;
        if le16(n, 0).unwrap() & 0x02 != 0 {
            break;
        }
        // Interior entry 0: key, record (BE), child page (BE).
        p = be32(n, 12 + key_len + 4).ok_or("bad interior node")? as usize;
    }
    let mut out = Vec::new();
    let mut guard = 0;
    loop {
        guard += 1;
        if guard > 100_000 {
            return Err("index leaf chain does not terminate".into());
        }
        let n = page(p)?;
        if le16(n, 0).unwrap() & 0x02 == 0 {
            return Err("expected a leaf node".into());
        }
        let nkeys = le16(n, 2).unwrap();
        let rec_mask = le32(n, 14).unwrap();
        let (dup_mask, trl_mask) = (n[18] as u32, n[19] as u32);
        let (dup_bits, trl_bits, req) = (n[21] as u32, n[22] as u32, n[23] as usize);
        if req == 0 || req > 8 || 24 + nkeys * req > PAGE || dup_bits + trl_bits > 32 {
            return Err("corrupt leaf node header".into());
        }
        let shift = 32 - trl_bits - dup_bits;
        let mut src = PAGE;
        let mut prev: Vec<u8> = Vec::new();
        for k in 0..nkeys {
            let e = 24 + k * req;
            // Dup/trail counts sit in the top bits of the entry's last 4 bytes.
            let tail = le32(n, e + req - 4).unwrap_or(0) >> shift;
            let dup = if k == 0 {
                0
            } else {
                (tail & dup_mask) as usize
            };
            let trl = ((tail >> dup_bits) & trl_mask) as usize;
            let rec = le32(n, e).unwrap_or(0) & rec_mask;
            let new = key_len.checked_sub(dup + trl).ok_or("corrupt leaf key")?;
            if new > src - 24 - nkeys * req {
                return Err("corrupt leaf key pool".into());
            }
            src -= new;
            let mut key = prev.get(..dup).ok_or("corrupt duplicate count")?.to_vec();
            key.extend_from_slice(&n[src..src + new]);
            key.resize(key_len, b' ');
            out.push((key.clone(), rec));
            prev = key;
        }
        let right = le32(n, 8).unwrap();
        if right == u32::MAX || right == 0 {
            break;
        }
        p = right as usize;
    }
    Ok(out)
}

pub fn read_cdx(d: &[u8]) -> Result<Vec<J>, String> {
    let root = le32(d, 0).ok_or("file too short")? as usize;
    let key_len = le16(d, 12).ok_or("file too short")?;
    if key_len == 0 || key_len > 240 {
        return Err(format!(
            "not a compound index (tag directory key length {key_len})"
        ));
    }
    let mut tags = Vec::new();
    for (k, off) in leaf_keys(d, root, key_len)? {
        let name = cstring(&k).trim_end().to_string();
        tags.push(
            tag_header(d, off as usize, Some(name)).unwrap_or_else(|e| json!({ "error": e })),
        );
    }
    Ok(tags)
}

pub fn read_index_file(path: &Path) -> J {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(e) => return json!({ "file": path.display().to_string(), "error": e.to_string() }),
    };
    let file = path.display().to_string();
    let result: Result<J, String> = match ext.as_str() {
        "cdx" | "dcx" => read_cdx(&data).map(|t| json!({ "format": "cdx", "tags": t })),
        "idx" => tag_header(&data, 0, None).map(|t| json!({ "format": "idx", "tags": [t] })),
        "ndx" => Ok(json!({
            "format": "ndx",
            "tags": [{
                "key": cstring(data.get(24..124).unwrap_or(&[])),
                "unique": data.get(23).is_some_and(|&b| b != 0),
                "keyLength": le16(&data, 12),
            }]
        })),
        "ntx" => Ok(json!({
            "format": "ntx",
            "tags": [{
                "key": cstring(data.get(22..278).unwrap_or(&[])),
                "unique": data.get(278).is_some_and(|&b| b != 0),
                "keyLength": le16(&data, 14),
            }]
        })),
        "mdx" => Ok(json!({
            "format": "mdx",
            "tags": [],
            "note": "dBase IV .mdx tag definitions are not decoded; read the key expressions in the application code (INDEX ON ... TAG ...)"
        })),
        _ => Err(format!("unknown index extension .{ext}")),
    };
    match result {
        Ok(J::Object(mut o)) => {
            o.insert("file".into(), json!(file));
            J::Object(o)
        }
        Ok(v) => v,
        Err(e) => json!({ "file": file, "error": e }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a one-leaf compact index holding `keys` (already sorted).
    fn leaf(keys: &[(&[u8], u32)], key_len: usize) -> Vec<u8> {
        let mut n = vec![0u8; PAGE];
        n[0] = 3; // root + leaf
        n[2..4].copy_from_slice(&(keys.len() as u16).to_le_bytes());
        n[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        n[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        // 16 bits recno, 4 bits dup, 4 bits trail, 3 bytes per entry.
        n[14..18].copy_from_slice(&0xFFFFu32.to_le_bytes());
        n[18] = 0x0F;
        n[19] = 0x0F;
        n[20] = 16;
        n[21] = 4;
        n[22] = 4;
        n[23] = 3;
        let mut src = PAGE;
        let mut prev: &[u8] = &[];
        for (i, (k, rec)) in keys.iter().enumerate() {
            let trimmed = k.iter().rposition(|&c| c != b' ').map_or(0, |p| p + 1);
            let trl = key_len - trimmed;
            let dup = if i == 0 {
                0
            } else {
                k.iter()
                    .zip(prev)
                    .take_while(|(a, b)| a == b)
                    .count()
                    .min(trimmed)
            };
            let new = &k[dup..trimmed];
            src -= new.len();
            n[src..src + new.len()].copy_from_slice(new);
            let info: u32 = *rec | (dup as u32) << 16 | (trl as u32) << 20;
            n[24 + i * 3..24 + i * 3 + 3].copy_from_slice(&info.to_le_bytes()[..3]);
            prev = k;
        }
        n
    }

    #[test]
    fn cdx_tag_directory() {
        // Header (1024) + directory leaf (512) + two tag headers (1024 each).
        let mut d = vec![0u8; 1024];
        d[0..4].copy_from_slice(&1024u32.to_le_bytes());
        d[12..14].copy_from_slice(&10u16.to_le_bytes());
        d.extend(leaf(&[(b"CUSTID    ", 1536), (b"CUSTNAME  ", 2560)], 10));
        for (expr, opt, desc) in [("CUSTID", 0x01u8, 0u16), ("UPPER(NAME)", 0x08, 1)] {
            let mut h = vec![0u8; 1024];
            h[12..14].copy_from_slice(&10u16.to_le_bytes());
            h[14] = opt;
            h[502..504].copy_from_slice(&desc.to_le_bytes());
            let pool = format!("{expr}\0DELETED()\0");
            h[512..512 + pool.len()].copy_from_slice(pool.as_bytes());
            h[504..506].copy_from_slice(&((expr.len() + 1) as u16).to_le_bytes());
            h[506..508].copy_from_slice(&10u16.to_le_bytes());
            h[510..512].copy_from_slice(&((expr.len() + 1) as u16).to_le_bytes());
            d.extend(h);
        }
        let tags = read_cdx(&d).unwrap();
        assert_eq!(tags.len(), 2);
        assert_eq!(tags[0]["tag"], "CUSTID");
        assert_eq!(tags[0]["key"], "CUSTID");
        assert_eq!(tags[0]["unique"], true);
        assert_eq!(tags[1]["tag"], "CUSTNAME");
        assert_eq!(tags[1]["key"], "UPPER(NAME)");
        assert_eq!(tags[1]["for"], "DELETED()");
        assert_eq!(tags[1]["descending"], true);
    }
}
