//! External LOB and XML references.
//!
//! * A LOB Location Specifier (LLS, type codes 960/964/968) is the string
//!   `filename.ext.nnn.mmm/`: the LOB is `mmm` bytes at offset `nnn` of
//!   `filename.ext` (written by `EXPORT ... LOBS TO ... MODIFIED BY
//!   lobsinfile`). A length of -1 is a NULL LOB. The length of the LLS
//!   string says nothing about the LOB itself.
//! * An XML Data Specifier (XDS, type code 988) is a small XML element:
//!   `<XDS FIL='file.001.xml' OFF='0' LEN='144' SCH='SCHEMA.NAME' />`.
//!   Without OFF/LEN the whole file is the document.
//!
//! Both name a file that is looked up in the resource directory only:
//! the name must be a single path component (no separators, no `..`, no
//! drive letter), and the file it opens must still be inside that
//! directory once symbolic links are resolved. References are metadata:
//! they are always preserved, and resolving them never substitutes empty
//! content for a missing file.

use serde_json::{Value as J, json};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
pub struct Lls {
    pub raw: String,
    pub file: String,
    pub offset: u64,
    /// -1 = NULL
    pub length: i64,
}

pub fn parse_lls(raw: &str) -> Result<Lls, String> {
    let s = raw.trim_end_matches([' ', '\0']);
    let s = s
        .strip_suffix('/')
        .ok_or_else(|| "LLS does not end with '/'".to_string())?;
    let mut it = s.rsplitn(3, '.');
    let (len, off, file) = (it.next(), it.next(), it.next());
    let (Some(len), Some(off), Some(file)) = (len, off, file) else {
        return Err("LLS is not filename.ext.offset.length/".into());
    };
    let length: i64 = len
        .parse()
        .map_err(|_| format!("LLS length {len:?} is not a number"))?;
    let offset: u64 = off
        .parse()
        .map_err(|_| format!("LLS offset {off:?} is not a number"))?;
    if length < -1 || file.is_empty() {
        return Err("invalid LLS".into());
    }
    Ok(Lls {
        raw: raw.to_string(),
        file: file.to_string(),
        offset,
        length,
    })
}

impl Lls {
    pub fn json(&self, problem: Option<&str>) -> J {
        let mut m = serde_json::Map::new();
        m.insert("lls".into(), json!(self.raw));
        m.insert("file".into(), json!(self.file));
        m.insert("offset".into(), json!(self.offset));
        m.insert("length".into(), json!(self.length));
        if let Some(p) = problem {
            m.insert("problem".into(), json!(p));
        }
        J::Object(m)
    }
}

#[derive(Debug, PartialEq)]
pub struct Xds {
    pub raw: String,
    pub file: String,
    pub offset: Option<u64>,
    pub length: Option<u64>,
    pub schema: Option<String>,
}

fn unescape(s: &str) -> String {
    s.replace("&apos;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// Parses `<XDS FIL='...' OFF='...' LEN='...' SCH='...' />` (either quote).
pub fn parse_xds(raw: &str) -> Result<Xds, String> {
    let s = raw.trim_matches([' ', '\0', '\r', '\n']);
    let inner = s
        .strip_prefix("<XDS")
        .ok_or_else(|| "XML data specifier does not start with <XDS".to_string())?;
    let inner = inner
        .trim_end()
        .strip_suffix("/>")
        .or_else(|| inner.trim_end().strip_suffix('>'))
        .ok_or_else(|| "unterminated XML data specifier".to_string())?;
    let mut attrs = std::collections::BTreeMap::new();
    let mut rest = inner.trim_start();
    while !rest.is_empty() {
        let eq = rest.find('=').ok_or("malformed XDS attribute")?;
        let name = rest[..eq].trim().to_ascii_uppercase();
        let after = rest[eq + 1..].trim_start();
        let q = after.chars().next().ok_or("malformed XDS attribute")?;
        if q != '\'' && q != '"' {
            return Err("unquoted XDS attribute".into());
        }
        let end = after[1..].find(q).ok_or("unterminated XDS attribute")?;
        attrs.insert(name, unescape(&after[1..1 + end]));
        rest = after[1 + end + 1..].trim_start();
    }
    let num = |k: &str| -> Result<Option<u64>, String> {
        attrs
            .get(k)
            .map(|v| {
                v.trim()
                    .parse()
                    .map_err(|_| format!("XDS {k} {v:?} is not a number"))
            })
            .transpose()
    };
    Ok(Xds {
        raw: raw.to_string(),
        file: attrs
            .get("FIL")
            .cloned()
            .ok_or("XDS has no FIL attribute")?,
        offset: num("OFF")?,
        length: num("LEN")?,
        schema: attrs.get("SCH").cloned(),
    })
}

impl Xds {
    pub fn json(&self, problem: Option<&str>) -> J {
        let mut m = serde_json::Map::new();
        m.insert("xds".into(), json!(self.raw));
        m.insert("file".into(), json!(self.file));
        m.insert("offset".into(), json!(self.offset));
        m.insert("length".into(), json!(self.length));
        if let Some(s) = &self.schema {
            m.insert("schema".into(), json!(s));
        }
        if let Some(p) = problem {
            m.insert("problem".into(), json!(p));
        }
        J::Object(m)
    }
}

/// A file name from an LLS/XDS is accepted only as a single, plain path
/// component.
pub fn safe_name(name: &str) -> Result<(), String> {
    let bad = name.is_empty()
        || name == "."
        || name == ".."
        || name.contains(['/', '\\', ':', '\0'])
        || name.chars().any(|c| c.is_control());
    if bad {
        Err(format!(
            "refused file name {name:?} (not a plain file name)"
        ))
    } else {
        Ok(())
    }
}

/// Opens referenced files inside one directory and reads byte ranges.
pub struct Resolver {
    dir: Option<PathBuf>,
    canonical_dir: Option<PathBuf>,
    /// The most recently used file (LOB files are read in order).
    open: Option<(String, File, u64)>,
    pub max_in_memory: u64,
}

impl Resolver {
    pub fn new(dir: Option<PathBuf>, max_in_memory: u64) -> Self {
        let canonical_dir = dir.as_ref().and_then(|d| d.canonicalize().ok());
        Resolver {
            dir,
            canonical_dir,
            open: None,
            max_in_memory,
        }
    }

    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    fn file(&mut self, name: &str) -> Result<(&mut File, u64), String> {
        safe_name(name)?;
        if self.open.as_ref().is_none_or(|(n, _, _)| n != name) {
            let (Some(dir), Some(cdir)) = (&self.dir, &self.canonical_dir) else {
                return Err(match &self.dir {
                    None => "no resource directory (give --resource-dir)".into(),
                    Some(d) => format!("resource directory {} not found", d.display()),
                });
            };
            let p = dir.join(name);
            let c = p
                .canonicalize()
                .map_err(|_| format!("{name}: file not found in {}", dir.display()))?;
            if c.parent() != Some(cdir.as_path()) {
                return Err(format!("{name}: resolves outside the resource directory"));
            }
            let f = File::open(&c).map_err(|e| format!("{name}: {e}"))?;
            let len = f.metadata().map_err(|e| format!("{name}: {e}"))?.len();
            if !f.metadata().map(|m| m.is_file()).unwrap_or(false) {
                return Err(format!("{name}: not a regular file"));
            }
            self.open = Some((name.to_string(), f, len));
        }
        let (_, f, len) = self.open.as_mut().unwrap();
        Ok((f, *len))
    }

    /// Checks the range and positions the file at `offset`; returns the
    /// number of bytes to read.
    fn seek(
        &mut self,
        name: &str,
        offset: u64,
        length: Option<u64>,
    ) -> Result<(&mut File, u64), String> {
        let (f, len) = self.file(name)?;
        let length = match length {
            Some(l) => l,
            None => len.saturating_sub(offset),
        };
        let end = offset
            .checked_add(length)
            .ok_or_else(|| format!("{name}: offset + length overflows"))?;
        if end > len {
            return Err(format!(
                "{name}: range {offset}+{length} is beyond the end of the file ({len} bytes)"
            ));
        }
        f.seek(SeekFrom::Start(offset))
            .map_err(|e| format!("{name}: {e}"))?;
        Ok((f, length))
    }

    /// Checks that the range exists without reading it; returns its size.
    pub fn check(&mut self, name: &str, offset: u64, length: Option<u64>) -> Result<u64, String> {
        self.seek(name, offset, length).map(|(_, n)| n)
    }

    /// Reads a byte range into memory (at most `max_in_memory` bytes).
    pub fn read(
        &mut self,
        name: &str,
        offset: u64,
        length: Option<u64>,
    ) -> Result<Vec<u8>, String> {
        let max = self.max_in_memory;
        let (f, n) = self.seek(name, offset, length)?;
        if n > max {
            return Err(format!(
                "{name}: {n} bytes is more than --max-lob-size ({max}); use --blobs DIR"
            ));
        }
        let mut buf = vec![0u8; n as usize];
        f.read_exact(&mut buf).map_err(|e| format!("{name}: {e}"))?;
        Ok(buf)
    }

    /// Copies a byte range to `dest` without holding it in memory; returns
    /// the first bytes (for the file-type sniffing) and the size.
    pub fn copy(
        &mut self,
        name: &str,
        offset: u64,
        length: Option<u64>,
        dest: &Path,
    ) -> Result<(Vec<u8>, u64), String> {
        let (f, n) = self.seek(name, offset, length)?;
        let mut head = vec![0u8; n.min(16) as usize];
        f.read_exact(&mut head)
            .map_err(|e| format!("{name}: {e}"))?;
        if let Some(p) = dest.parent() {
            std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        let mut out = File::create(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
        out.write_all(&head).map_err(|e| e.to_string())?;
        let copied = std::io::copy(&mut f.take(n - head.len() as u64), &mut out)
            .map_err(|e| format!("{name}: {e}"))?;
        if copied + head.len() as u64 != n {
            return Err(format!("{name}: short read"));
        }
        Ok((head, n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lls() {
        let l = parse_lls("db2exp.001.lob.0.1024/").unwrap();
        assert_eq!(
            (l.file.as_str(), l.offset, l.length),
            ("db2exp.001.lob", 0, 1024)
        );
        assert_eq!(parse_lls("a.lob.10.-1/").unwrap().length, -1);
        assert!(parse_lls("a.lob.10.5").is_err());
        assert!(parse_lls("a.lob.x.5/").is_err());
        assert!(parse_lls(".5/").is_err());
    }

    #[test]
    fn xds() {
        let x = parse_xds("<XDS FIL='a.xml' OFF='1000' LEN='100' SCH='RENATA.SCHEMA' />").unwrap();
        assert_eq!(x.file, "a.xml");
        assert_eq!((x.offset, x.length), (Some(1000), Some(100)));
        assert_eq!(x.schema.as_deref(), Some("RENATA.SCHEMA"));
        let x = parse_xds("<XDS FIL=\"it&apos;s.xml\"/>").unwrap();
        assert_eq!((x.file.as_str(), x.offset), ("it's.xml", None));
        assert!(parse_xds("<XDS OFF='1'/>").is_err());
        assert!(parse_xds("<XDS FIL='a").is_err());
        assert!(parse_xds("FIL='a'").is_err());
    }

    #[test]
    fn names() {
        assert!(safe_name("a.001.lob").is_ok());
        for bad in ["", "..", "../x", "a/b", "a\\b", "C:x", "/etc/passwd"] {
            assert!(safe_name(bad).is_err(), "{bad}");
        }
    }
}
