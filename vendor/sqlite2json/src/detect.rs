//! File identification: the 100-byte database header, its validation, and
//! the sidecar files (-wal, -shm, -journal) beside the database.

use crate::text::DbEncoding;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const SIGNATURE: &[u8; 16] = b"SQLite format 3\0";
pub const WAL_MAGIC_LE: u32 = 0x377f_0682;
pub const WAL_MAGIC_BE: u32 = 0x377f_0683;
pub const JOURNAL_MAGIC: [u8; 8] = [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];

fn be16(b: &[u8], o: usize) -> u16 {
    u16::from_be_bytes([b[o], b[o + 1]])
}
pub fn be32(b: &[u8], o: usize) -> u32 {
    u32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// The database header (first 100 bytes), as stored.
#[derive(Clone, Debug)]
pub struct Header {
    pub page_size: u32,
    pub write_version: u8,
    pub read_version: u8,
    pub reserved: u8,
    pub max_payload_fraction: u8,
    pub min_payload_fraction: u8,
    pub leaf_payload_fraction: u8,
    pub change_counter: u32,
    pub page_count: u32,
    pub first_freelist_trunk: u32,
    pub freelist_count: u32,
    pub schema_cookie: u32,
    pub schema_format: u32,
    pub default_cache_size: u32,
    pub largest_root: u32,
    pub text_encoding: u32,
    pub user_version: u32,
    pub incremental_vacuum: u32,
    pub application_id: u32,
    pub version_valid_for: u32,
    pub sqlite_version: u32,
}

impl Header {
    /// Parses the header fields; Err when the signature or the page size
    /// make the file unreadable. Other oddities are returned as warnings.
    pub fn parse(b: &[u8]) -> Result<(Header, Vec<String>), String> {
        if b.len() < 100 {
            return Err(format!(
                "file too short for a database header ({} bytes)",
                b.len()
            ));
        }
        if &b[0..16] != SIGNATURE {
            return Err("not an SQLite 3 database (signature missing)".into());
        }
        let raw_ps = be16(b, 16);
        let page_size = if raw_ps == 1 { 65536 } else { raw_ps as u32 };
        if !(512..=65536).contains(&page_size) || !page_size.is_power_of_two() {
            return Err(format!("invalid page size {raw_ps}"));
        }
        let h = Header {
            page_size,
            write_version: b[18],
            read_version: b[19],
            reserved: b[20],
            max_payload_fraction: b[21],
            min_payload_fraction: b[22],
            leaf_payload_fraction: b[23],
            change_counter: be32(b, 24),
            page_count: be32(b, 28),
            first_freelist_trunk: be32(b, 32),
            freelist_count: be32(b, 36),
            schema_cookie: be32(b, 40),
            schema_format: be32(b, 44),
            default_cache_size: be32(b, 48),
            largest_root: be32(b, 52),
            text_encoding: be32(b, 56),
            user_version: be32(b, 60),
            incremental_vacuum: be32(b, 64),
            application_id: be32(b, 68),
            version_valid_for: be32(b, 92),
            sqlite_version: be32(b, 96),
        };
        let mut w = Vec::new();
        if h.usable_size() < 480 {
            return Err(format!(
                "usable page size {} (page size {page_size} - {} reserved bytes) is below 480",
                h.usable_size(),
                h.reserved
            ));
        }
        if h.read_version > 2 {
            w.push(format!(
                "file format read version {} is newer than 2: the file may not be readable",
                h.read_version
            ));
        }
        if !(1..=2).contains(&h.write_version) {
            w.push(format!(
                "unusual file format write version {}",
                h.write_version
            ));
        }
        if (
            h.max_payload_fraction,
            h.min_payload_fraction,
            h.leaf_payload_fraction,
        ) != (64, 32, 32)
        {
            w.push(format!(
                "payload fractions {}/{}/{} differ from 64/32/32",
                h.max_payload_fraction, h.min_payload_fraction, h.leaf_payload_fraction
            ));
        }
        if !(0..=4).contains(&h.schema_format) {
            w.push(format!("unknown schema format {}", h.schema_format));
        }
        if h.text_encoding != 0 && DbEncoding::from_header(h.text_encoding).is_none() {
            w.push(format!(
                "unknown text encoding {} (read as UTF-8)",
                h.text_encoding
            ));
        }
        if b[72..92].iter().any(|&x| x != 0) {
            w.push("reserved header bytes 72..92 are not zero".into());
        }
        Ok((h, w))
    }

    pub fn usable_size(&self) -> u32 {
        self.page_size - self.reserved as u32
    }

    pub fn encoding(&self) -> DbEncoding {
        DbEncoding::from_header(self.text_encoding).unwrap_or(DbEncoding::Utf8)
    }

    /// The header page count is only valid when version-valid-for matches
    /// the change counter (and it is not zero).
    pub fn page_count_valid(&self) -> bool {
        self.page_count != 0 && self.version_valid_for == self.change_counter
    }

    pub fn auto_vacuum(&self) -> &'static str {
        match (self.largest_root, self.incremental_vacuum) {
            (0, _) => "none",
            (_, 0) => "full",
            _ => "incremental",
        }
    }

    pub fn journal_mode(&self) -> &'static str {
        if self.read_version == 2 && self.write_version == 2 {
            "wal"
        } else {
            "rollback"
        }
    }

    pub fn sqlite_version_string(&self) -> String {
        let v = self.sqlite_version;
        format!("{}.{}.{}", v / 1_000_000, v / 1000 % 1000, v % 1000)
    }
}

pub fn application_name(id: u32) -> Option<&'static str> {
    Some(match id {
        0x4750_4B47 => "GeoPackage",
        0x4750_3130 => "GeoPackage 1.0",
        0x4750_3131 => "GeoPackage 1.1",
        0x4d50_4258 => "MBTiles",
        0x0f05_5112 | 0x0f05_5113 => "Fossil",
        0x0f05_5111 => "Fossil (checkout)",
        _ => return None,
    })
}

#[derive(Clone, Debug)]
pub struct Sidecar {
    pub path: PathBuf,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JournalState {
    /// Zero length (journal_mode=TRUNCATE leftover): nothing to roll back.
    Empty,
    /// Header zeroed (journal_mode=PERSIST): not hot.
    Inactive,
    /// Valid header: an interrupted transaction may need rolling back.
    PossiblyHot,
    /// Too short or unrecognised.
    Malformed(String),
}

#[derive(Clone, Debug)]
pub struct Journal {
    pub file: Sidecar,
    pub state: JournalState,
}

impl Journal {
    pub fn hot(&self) -> bool {
        self.state == JournalState::PossiblyHot
    }
    pub fn state_name(&self) -> String {
        match &self.state {
            JournalState::Empty => "empty".into(),
            JournalState::Inactive => "inactive".into(),
            JournalState::PossiblyHot => "possibly hot".into(),
            JournalState::Malformed(m) => format!("malformed: {m}"),
        }
    }
}

/// What was found on disk for one database path.
#[derive(Clone, Debug)]
pub struct Detection {
    pub path: PathBuf,
    pub size: u64,
    /// None for an empty (zero-byte) file, which SQLite treats as an
    /// empty database.
    pub header: Option<Header>,
    pub warnings: Vec<String>,
    pub wal: Option<Sidecar>,
    pub shm: Option<Sidecar>,
    pub journal: Option<Journal>,
    /// Sidecars cannot be looked for (database read from stdin).
    pub no_sidecars: bool,
}

impl Detection {
    pub fn wal_present(&self) -> bool {
        self.wal.as_ref().is_some_and(|w| w.size >= 32)
    }
    pub fn hot_journal(&self) -> bool {
        self.journal.as_ref().is_some_and(|j| j.hot())
    }
}

fn sidecar(path: &Path, suffix: &str) -> Option<Sidecar> {
    let mut s = path.as_os_str().to_os_string();
    s.push(suffix);
    let p = PathBuf::from(s);
    let m = std::fs::metadata(&p).ok()?;
    m.is_file().then_some(Sidecar {
        path: p,
        size: m.len(),
    })
}

fn journal_state(j: &Sidecar) -> JournalState {
    if j.size == 0 {
        return JournalState::Empty;
    }
    let mut buf = [0u8; 28];
    let n = std::fs::File::open(&j.path)
        .and_then(|mut f| f.read(&mut buf))
        .unwrap_or(0);
    if n < 8 {
        return JournalState::Malformed(format!("{} bytes", j.size));
    }
    if buf[..8] == JOURNAL_MAGIC {
        JournalState::PossiblyHot
    } else if buf[..n].iter().all(|&b| b == 0) {
        JournalState::Inactive
    } else {
        JournalState::Malformed("no journal header magic".into())
    }
}

/// Why a file without the SQLite signature is not readable.
fn not_sqlite_reason(b: &[u8], size: u64) -> String {
    if b.len() >= 4 {
        let m = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        if m == WAL_MAGIC_LE || m == WAL_MAGIC_BE {
            return "this is a write-ahead log (-wal file); open the main database file instead"
                .into();
        }
    }
    if b.len() >= 8 && b[..8] == JOURNAL_MAGIC {
        return "this is a rollback journal (-journal file); open the main database file instead"
            .into();
    }
    if b.starts_with(b"SQLite format 2") || b.starts_with(b"** This file contains an SQLite 2") {
        return "SQLite 2 database: not supported (convert it with the sqlite 2.x shell's .dump)"
            .into();
    }
    // Encrypted databases (SQLCipher, SEE, wxSQLite3) look like random
    // data from byte 0 and have a page-multiple size.
    let sample = &b[..b.len().min(1024)];
    let mut seen = [false; 256];
    for &x in sample {
        seen[x as usize] = true;
    }
    let distinct = seen.iter().filter(|&&s| s).count();
    if sample.len() >= 512 && distinct > 200 && size % 512 == 0 {
        return "not an SQLite 3 database: the content looks random, which is what an encrypted \
                database (SQLCipher, SEE, wxSQLite3) looks like; decryption is not supported"
            .into();
    }
    "not an SQLite 3 database (signature \"SQLite format 3\" missing)".into()
}

/// Identifies `path` as an SQLite database and finds its sidecars.
pub fn detect(path: &Path, look_for_sidecars: bool) -> Result<Detection, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if meta.is_dir() {
        return Err(format!("{} is a directory", path.display()));
    }
    let size = meta.len();
    let mut f = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut buf = vec![0u8; 1024];
    let mut n = 0;
    while n < buf.len() {
        let k = f
            .read(&mut buf[n..])
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if k == 0 {
            break;
        }
        n += k;
    }
    buf.truncate(n);
    let (wal, shm, journal) = if look_for_sidecars {
        (
            sidecar(path, "-wal"),
            sidecar(path, "-shm"),
            sidecar(path, "-journal").map(|j| Journal {
                state: journal_state(&j),
                file: j,
            }),
        )
    } else {
        (None, None, None)
    };
    let mut d = Detection {
        path: path.to_path_buf(),
        size,
        header: None,
        warnings: Vec::new(),
        wal,
        shm,
        journal,
        no_sidecars: !look_for_sidecars,
    };
    if size == 0 {
        if d.wal_present() {
            d.warnings.push(
                "the database file is empty: its content is only in the write-ahead log".into(),
            );
        } else {
            d.warnings
                .push("empty file: SQLite treats it as an empty database".into());
        }
        return Ok(d);
    }
    if buf.len() < 16 || &buf[..16] != SIGNATURE {
        return Err(not_sqlite_reason(&buf, size));
    }
    let (h, w) = Header::parse(&buf)?;
    d.warnings.extend(w);
    if size % h.page_size as u64 != 0 {
        d.warnings.push(format!(
            "file size {size} is not a multiple of the page size {}: the file may be truncated",
            h.page_size
        ));
    }
    let file_pages = size / h.page_size as u64;
    if h.page_count_valid() && (h.page_count as u64) > file_pages && !d.wal_present() {
        d.warnings.push(format!(
            "header declares {} pages but the file holds {file_pages}: the file is truncated",
            h.page_count
        ));
    }
    if h.journal_mode() == "wal" && !d.wal_present() && !d.no_sidecars {
        // Normal after a clean close: the WAL is checkpointed and removed.
    }
    if let Some(j) = &d.journal
        && j.hot()
    {
        d.warnings.push(
            "a rollback journal with a valid header is present: the last transaction may have \
             been interrupted and the database may need recovery (see --recover-journal)"
                .into(),
        );
    }
    if d.wal.is_some() && h.journal_mode() != "wal" {
        d.warnings
            .push("a -wal file is present but the header says rollback-journal mode".into());
    }
    d.header = Some(h);
    Ok(d)
}

/// Quick check used by directory scans: does the file start with the
/// SQLite 3 signature?
pub fn has_signature(path: &Path) -> bool {
    let mut b = [0u8; 16];
    std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut b))
        .is_ok()
        && &b == SIGNATURE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(ps: u16) -> Vec<u8> {
        let mut b = vec![0u8; 100];
        b[..16].copy_from_slice(SIGNATURE);
        b[16..18].copy_from_slice(&ps.to_be_bytes());
        b[18] = 1;
        b[19] = 1;
        b[21] = 64;
        b[22] = 32;
        b[23] = 32;
        b[44..48].copy_from_slice(&4u32.to_be_bytes());
        b[56..60].copy_from_slice(&1u32.to_be_bytes());
        b
    }

    #[test]
    fn page_sizes() {
        for ps in [512u16, 1024, 4096, 32768] {
            assert_eq!(Header::parse(&header(ps)).unwrap().0.page_size, ps as u32);
        }
        assert_eq!(Header::parse(&header(1)).unwrap().0.page_size, 65536);
        assert!(Header::parse(&header(1000)).is_err());
        assert!(Header::parse(&header(256)).is_err());
        assert!(Header::parse(&header(0)).is_err());
        let mut b = header(512);
        b[20] = 40; // usable 472 < 480
        assert!(Header::parse(&b).is_err());
        assert!(Header::parse(&b[..50]).is_err());
    }

    #[test]
    fn versions() {
        let mut b = header(4096);
        b[96..100].copy_from_slice(&3_045_001u32.to_be_bytes());
        assert_eq!(
            Header::parse(&b).unwrap().0.sqlite_version_string(),
            "3.45.1"
        );
    }
}
