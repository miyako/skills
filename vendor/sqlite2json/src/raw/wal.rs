//! Write-ahead log: header and frame validation (salts, cumulative
//! checksums), commit detection and the committed snapshot as a map from
//! page number to frame offset. Page contents are not kept in memory.

use super::error::{ErrorKind, RawError, Result};
use crate::detect::{WAL_MAGIC_BE, WAL_MAGIC_LE, be32};
use std::collections::HashMap;
use std::io::{BufReader, Read};
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub struct WalInfo {
    pub size: u64,
    pub big_endian_checksums: bool,
    pub format_version: u32,
    pub page_size: u32,
    pub checkpoint_sequence: u32,
    pub salt1: u32,
    pub salt2: u32,
    /// Complete frames physically present.
    pub frames: u64,
    /// Frames with matching salts and checksums, from the start.
    pub valid_frames: u64,
    /// Commit frames among the valid frames.
    pub commits: u64,
    /// Frames in the committed snapshot (up to the last valid commit).
    pub committed_frames: u64,
    /// Database size in pages after the last valid commit.
    pub db_size: Option<u32>,
    /// Distinct pages replaced by the snapshot.
    pub pages: usize,
    /// Why the valid part ends before the end of the file, if it does.
    pub stop_reason: Option<String>,
    /// Bytes of an incomplete trailing frame.
    pub trailing_bytes: u64,
}

impl WalInfo {
    /// Valid frames after the last commit: an unfinished transaction,
    /// ignored.
    pub fn uncommitted_frames(&self) -> u64 {
        self.valid_frames - self.committed_frames
    }
}

fn checksum(data: &[u8], big: bool, s: (u32, u32)) -> (u32, u32) {
    let (mut s0, mut s1) = s;
    for c in data.chunks_exact(8) {
        let (x0, x1) = if big {
            (
                u32::from_be_bytes([c[0], c[1], c[2], c[3]]),
                u32::from_be_bytes([c[4], c[5], c[6], c[7]]),
            )
        } else {
            (
                u32::from_le_bytes([c[0], c[1], c[2], c[3]]),
                u32::from_le_bytes([c[4], c[5], c[6], c[7]]),
            )
        };
        s0 = s0.wrapping_add(x0).wrapping_add(s1);
        s1 = s1.wrapping_add(x1).wrapping_add(s0);
    }
    (s0, s1)
}

/// Computes a WAL header checksum (fixtures and tests).
pub fn header_checksum(h: &[u8; 32]) -> (u32, u32) {
    let big = be32(h, 0) & 1 == 1;
    checksum(&h[..24], big, (0, 0))
}

/// Computes the checksum of one frame given the running value.
pub fn frame_checksum(hdr: &[u8], page: &[u8], big: bool, s: (u32, u32)) -> (u32, u32) {
    checksum(page, big, checksum(&hdr[..8], big, s))
}

/// Scans a WAL file. Returns the description and the committed snapshot
/// (page number -> offset of the page data in the WAL file). Err when the
/// header itself is unusable; frame problems end the valid part instead.
pub fn scan(path: &Path, db_page_size: Option<u32>) -> Result<(WalInfo, HashMap<u32, u64>)> {
    let io = |e: std::io::Error| RawError::new(ErrorKind::Io, format!("{}: {e}", path.display()));
    let f = std::fs::File::open(path).map_err(io)?;
    let size = f.metadata().map_err(io)?.len();
    let mut r = BufReader::with_capacity(1 << 16, f);
    let mut h = [0u8; 32];
    r.read_exact(&mut h)
        .map_err(|_| RawError::new(ErrorKind::InvalidWal, "WAL shorter than its 32-byte header"))?;
    let magic = be32(&h, 0);
    if magic != WAL_MAGIC_LE && magic != WAL_MAGIC_BE {
        return Err(RawError::new(
            ErrorKind::InvalidWal,
            format!("bad WAL magic {magic:#010x}"),
        ));
    }
    let big = magic & 1 == 1;
    let mut info = WalInfo {
        size,
        big_endian_checksums: big,
        format_version: be32(&h, 4),
        page_size: be32(&h, 8),
        checkpoint_sequence: be32(&h, 12),
        salt1: be32(&h, 16),
        salt2: be32(&h, 20),
        ..Default::default()
    };
    if info.format_version != 3_007_000 {
        return Err(RawError::new(
            ErrorKind::InvalidWal,
            format!("unknown WAL format version {}", info.format_version),
        ));
    }
    let ps = info.page_size;
    if !(512..=65536).contains(&ps) || !ps.is_power_of_two() {
        return Err(RawError::new(
            ErrorKind::InvalidWal,
            format!("invalid WAL page size {ps}"),
        ));
    }
    if let Some(dps) = db_page_size
        && dps != ps
    {
        return Err(RawError::new(
            ErrorKind::InvalidWal,
            format!("WAL page size {ps} differs from the database page size {dps}"),
        ));
    }
    let mut s = checksum(&h[..24], big, (0, 0));
    if s != (be32(&h, 24), be32(&h, 28)) {
        return Err(RawError::new(
            ErrorKind::InvalidWal,
            "WAL header checksum mismatch",
        ));
    }
    let frame_size = 24 + ps as u64;
    info.frames = (size - 32) / frame_size;
    info.trailing_bytes = (size - 32) % frame_size;
    let mut committed: HashMap<u32, u64> = HashMap::new();
    let mut pending: Vec<(u32, u64)> = Vec::new();
    let mut fh = [0u8; 24];
    let mut page = vec![0u8; ps as usize];
    for k in 0..info.frames {
        let offset = 32 + k * frame_size;
        if r.read_exact(&mut fh).is_err() || r.read_exact(&mut page).is_err() {
            info.stop_reason = Some(format!("frame {} could not be read", k + 1));
            break;
        }
        let (pgno, commit) = (be32(&fh, 0), be32(&fh, 4));
        if (be32(&fh, 8), be32(&fh, 12)) != (info.salt1, info.salt2) {
            info.stop_reason = Some(format!(
                "frame {} has different salts (left over from an earlier WAL generation)",
                k + 1
            ));
            break;
        }
        s = frame_checksum(&fh, &page, big, s);
        if s != (be32(&fh, 16), be32(&fh, 20)) {
            info.stop_reason = Some(format!("frame {} checksum mismatch", k + 1));
            break;
        }
        if pgno == 0 {
            info.stop_reason = Some(format!("frame {} names page 0", k + 1));
            break;
        }
        info.valid_frames += 1;
        pending.push((pgno, offset + 24));
        if commit != 0 {
            info.commits += 1;
            info.committed_frames = info.valid_frames;
            info.db_size = Some(commit);
            committed.extend(pending.drain(..));
        }
    }
    if info.stop_reason.is_none() && info.trailing_bytes > 0 {
        info.stop_reason = Some(format!(
            "incomplete trailing frame ({} bytes)",
            info.trailing_bytes
        ));
    }
    // Pages past the committed database size are not part of the snapshot.
    if let Some(n) = info.db_size {
        committed.retain(|&p, _| p <= n);
    }
    info.pages = committed.len();
    Ok((info, committed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_vectors() {
        // Two words, little-endian: s0 = 1 + 0, s1 = 2 + 1.
        let d = [1, 0, 0, 0, 2, 0, 0, 0];
        assert_eq!(checksum(&d, false, (0, 0)), (1, 3));
        assert_eq!(checksum(&d, true, (0, 0)), (0x0100_0000, 0x0300_0000));
        // Wrapping arithmetic.
        let d = [0xff; 8];
        let (a, b) = checksum(&d, true, (u32::MAX, u32::MAX));
        assert_eq!(a, u32::MAX.wrapping_mul(3));
        assert_eq!(b, u32::MAX.wrapping_add(u32::MAX).wrapping_add(a));
    }
}
