//! The logical page source: pages of the main file, overlaid by the pages
//! of the committed WAL snapshot. Pages are read on demand.

use super::error::{ErrorKind, RawError, Result};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub trait PageSource {
    fn read_page(&self, page: u32) -> Result<Vec<u8>>;
}

pub struct Pager {
    main: Option<File>,
    main_len: u64,
    pub page_size: u32,
    pub usable: u32,
    /// Pages in the database as seen by the snapshot.
    pub page_count: u32,
    wal: Option<(File, HashMap<u32, u64>)>,
}

fn read_at(f: &File, off: u64, buf: &mut [u8]) -> std::io::Result<()> {
    let mut f = f;
    f.seek(SeekFrom::Start(off))?;
    f.read_exact(buf)
}

impl Pager {
    pub fn new(
        main: Option<&Path>,
        page_size: u32,
        reserved: u8,
        page_count: u32,
        wal: Option<(&Path, HashMap<u32, u64>)>,
    ) -> Result<Pager> {
        let io = |p: &Path, e: std::io::Error| {
            RawError::new(ErrorKind::Io, format!("{}: {e}", p.display()))
        };
        let (main, main_len) = match main {
            Some(p) => {
                let f = File::open(p).map_err(|e| io(p, e))?;
                let len = f.metadata().map_err(|e| io(p, e))?.len();
                (Some(f), len)
            }
            None => (None, 0),
        };
        let wal = match wal {
            Some((p, map)) => Some((File::open(p).map_err(|e| io(p, e))?, map)),
            None => None,
        };
        Ok(Pager {
            main,
            main_len,
            page_size,
            usable: page_size - reserved as u32,
            page_count,
            wal,
        })
    }

    /// Pages present in the main file.
    pub fn main_pages(&self) -> u64 {
        self.main_len / self.page_size as u64
    }

    pub fn from_wal(&self, page: u32) -> bool {
        self.wal
            .as_ref()
            .is_some_and(|(_, m)| m.contains_key(&page))
    }

    /// The page number of the lock-byte page (holding file offset 2^30),
    /// never used for content.
    pub fn lock_byte_page(&self) -> u32 {
        (1_073_741_824u64 / self.page_size as u64) as u32 + 1
    }
}

impl PageSource for Pager {
    fn read_page(&self, page: u32) -> Result<Vec<u8>> {
        if page == 0 || page > self.page_count {
            return Err(RawError::new(
                ErrorKind::InvalidPageReference,
                format!("page {page} is outside 1..={}", self.page_count),
            ));
        }
        let mut buf = vec![0u8; self.page_size as usize];
        if let Some((f, map)) = &self.wal
            && let Some(&off) = map.get(&page)
        {
            read_at(f, off, &mut buf)
                .map_err(|e| RawError::new(ErrorKind::Io, format!("WAL read: {e}")).page(page))?;
            return Ok(buf);
        }
        let off = (page as u64 - 1) * self.page_size as u64;
        match &self.main {
            Some(f) if off + self.page_size as u64 <= self.main_len => {
                read_at(f, off, &mut buf)
                    .map_err(|e| RawError::new(ErrorKind::Io, e.to_string()).page(page))?;
                Ok(buf)
            }
            _ => Err(RawError::new(
                ErrorKind::UnexpectedEof,
                format!(
                    "page {page} is beyond the end of the file ({} bytes)",
                    self.main_len
                ),
            )
            .page(page)),
        }
    }
}
