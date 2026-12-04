//! Table header and field descriptor parsing.
//!
//! The `dbase` crate parses headers too, but it does not expose decimals,
//! field flags (nullable / binary / system), auto-increment values, the
//! Visual FoxPro DBC backlink or deleted-record counts, and it refuses
//! files with field types it does not know. Those are exactly what a port
//! needs, so the structure is read here; the crate then decodes the rows
//! (see `table.rs`).

use std::fmt;

pub const FLAG_SYSTEM: u8 = 0x01;
pub const FLAG_NULLABLE: u8 = 0x02;
pub const FLAG_BINARY: u8 = 0x04;
pub const FLAG_AUTOINC: u8 = 0x08;

#[derive(Debug)]
pub struct ParseError(pub String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ParseError {}

fn err<T>(msg: impl Into<String>) -> Result<T, ParseError> {
    Err(ParseError(msg.into()))
}

/// Memo file layout implied by the table version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoKind {
    /// FoxPro / Visual FoxPro `.fpt` (and `.dct`, `.sct`, `.vct`, ...).
    Fpt,
    /// dBase III `.dbt`: 512-byte blocks, text terminated by 0x1A.
    Dbt3,
    /// dBase IV+ `.dbt`: blocks with an 8-byte FF FF 08 00 + length header.
    Dbt4,
}

#[derive(Debug, Clone)]
pub struct Field {
    /// Name decoded with the table encoding (see `Table::open`).
    pub name: String,
    /// Name bytes as stored (NUL-terminated, trailing spaces removed).
    pub raw_name: Vec<u8>,
    pub ftype: u8,
    /// Width in bytes (Clipper/Harbour long `C` fields use the decimals
    /// byte as the high byte; that is folded in here).
    pub length: usize,
    pub decimals: u8,
    pub flags: u8,
    /// Offset in the record, the deletion flag byte being offset 0.
    pub offset: usize,
    pub autoinc_next: u32,
    pub autoinc_step: u8,
    /// Bit in `_NullFlags` that marks the value NULL (VFP nullable fields).
    pub null_bit: Option<usize>,
    /// Bit in `_NullFlags` that marks a Varchar/Varbinary value shorter
    /// than the field width (its length is then in the last byte).
    pub varlen_bit: Option<usize>,
}

impl Field {
    pub fn type_char(&self) -> char {
        self.ftype as char
    }

    pub fn is_system(&self) -> bool {
        self.flags & FLAG_SYSTEM != 0
    }

    pub fn is_binary(&self) -> bool {
        self.flags & FLAG_BINARY != 0 || matches!(self.ftype, b'Q' | b'G' | b'P' | b'W')
    }

    pub fn is_memo_pointer(&self, vfp: bool) -> bool {
        match self.ftype {
            b'M' | b'G' | b'P' | b'W' => true,
            // dBase IV/V binary memo (10-byte block pointer); VFP `B` is Double.
            b'B' => !vfp,
            _ => false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Header {
    pub version: u8,
    /// (year, month, day) of the last update.
    pub last_update: (u32, u8, u8),
    pub num_records: u32,
    pub header_length: usize,
    pub record_length: usize,
    pub incomplete_transaction: bool,
    pub encrypted: bool,
    pub table_flags: u8,
    pub ldid: u8,
    pub fields: Vec<Field>,
    /// Visual FoxPro: path of the owning database container (`.dbc`).
    pub backlink: Option<String>,
    /// Bytes of the `_NullFlags` system field (offset, length).
    pub null_flags: Option<(usize, usize)>,
}

pub fn version_name(v: u8) -> &'static str {
    match v {
        0x02 => "dBase II / FoxBASE",
        0x03 => "dBase III / FoxPro / dBase IV (no memo)",
        0x04 => "dBase 7 (no memo)",
        0x30 => "Visual FoxPro",
        0x31 => "Visual FoxPro (autoincrement)",
        0x32 => "Visual FoxPro (varchar/varbinary)",
        0x43 => "dBase IV SQL table (no memo)",
        0x63 => "dBase IV SQL system file (no memo)",
        0x7B => "dBase IV (memo)",
        0x83 => "dBase III+ (memo)",
        0x8B => "dBase IV (memo)",
        0x8C => "dBase 7 (memo)",
        0xCB => "dBase IV SQL table (memo)",
        0xE5 => "Clipper SIX driver (memo)",
        0xF5 => "FoxPro 2.x (memo)",
        0xFB => "FoxBASE (memo)",
        _ => "unknown",
    }
}

impl Header {
    pub fn is_vfp(&self) -> bool {
        matches!(self.version, 0x30..=0x32)
    }

    pub fn is_level7(&self) -> bool {
        self.version & 0x07 == 0x04
    }

    pub fn has_structural_index(&self) -> bool {
        self.table_flags & 0x01 != 0
    }

    pub fn has_memo_flag(&self) -> bool {
        self.table_flags & 0x02 != 0
    }

    pub fn is_database_container(&self) -> bool {
        self.table_flags & 0x04 != 0
    }

    pub fn memo_kind(&self) -> MemoKind {
        match self.version {
            0x83 => MemoKind::Dbt3,
            0x7B | 0x8B | 0x8C | 0xCB | 0xE5 => MemoKind::Dbt4,
            _ if self.is_vfp() || matches!(self.version, 0x02 | 0xF5 | 0xFB) => MemoKind::Fpt,
            // Unknown: FoxPro-style is by far the most common in the wild.
            _ => MemoKind::Fpt,
        }
    }

    /// dBase II: 8-byte header, 16-byte field descriptors, records at 521.
    fn parse_dbase2(data: &[u8]) -> Option<Header> {
        if data.len() < 521 || data[0] != 0x02 {
            return None;
        }
        let mut fields = Vec::new();
        let mut offset = 1;
        let mut pos = 8;
        while pos + 16 <= 520 && data[pos] != 0x0D {
            let d = &data[pos..pos + 16];
            if !matches!(d[11], b'C' | b'N' | b'L' | b'D' | b'F') {
                return None;
            }
            let length = d[12] as usize;
            fields.push(Field {
                name: cstr(&d[0..11]),
                raw_name: raw(&d[0..11]),
                ftype: d[11],
                length,
                decimals: d[15],
                flags: 0,
                offset,
                autoinc_next: 0,
                autoinc_step: 0,
                null_bit: None,
                varlen_bit: None,
            });
            offset += length;
            pos += 16;
        }
        let record_length = u16::from_le_bytes([data[6], data[7]]) as usize;
        if fields.is_empty() || record_length != offset {
            return None;
        }
        let yy = data[5] as u32;
        Some(Header {
            version: 0x02,
            last_update: (if yy == 0 { 0 } else { 1900 + yy }, data[3], data[4]),
            num_records: u16::from_le_bytes([data[1], data[2]]) as u32,
            header_length: 521,
            record_length,
            incomplete_transaction: false,
            encrypted: false,
            table_flags: 0,
            ldid: 0,
            fields,
            backlink: None,
            null_flags: None,
        })
    }

    pub fn parse(data: &[u8]) -> Result<Header, ParseError> {
        if let Some(h) = Self::parse_dbase2(data) {
            return Ok(h);
        }
        if data.len() < 32 {
            return err("file is shorter than a dBase header (32 bytes)");
        }
        let version = data[0];
        let num_records = u32::from_le_bytes(data[4..8].try_into().unwrap());
        let header_length = u16::from_le_bytes([data[8], data[9]]) as usize;
        let record_length = u16::from_le_bytes([data[10], data[11]]) as usize;
        let mut h = Header {
            version,
            // Most writers store years since 1900 (2024 -> 124); some store
            // two digits (2024 -> 24). No dBase file predates 1980.
            last_update: (
                if data[1] < 80 { 2000 } else { 1900 } + data[1] as u32,
                data[2],
                data[3],
            ),
            num_records,
            header_length,
            record_length,
            incomplete_transaction: data[14] != 0,
            encrypted: data[15] != 0,
            table_flags: data[28],
            ldid: data[29],
            fields: Vec::new(),
            backlink: None,
            null_flags: None,
        };
        if header_length < 33 || header_length > data.len() {
            return err(format!(
                "invalid header length {header_length} (file is {} bytes); not a dBase table?",
                data.len()
            ));
        }

        let (start, size) = if h.is_level7() { (68, 48) } else { (32, 32) };
        let mut pos = start;
        let mut offset = 1usize;
        while pos < header_length && data[pos] != 0x0D {
            if pos + size > data.len() {
                return err("field descriptor array runs past the end of the file");
            }
            let d = &data[pos..pos + size];
            let f = if h.is_level7() {
                // dBase 7: name[32], type, length, decimals, 2 reserved,
                // MDX flag, 2 reserved, autoinc next (u32), 4 reserved.
                Field {
                    name: cstr(&d[0..32]),
                    raw_name: raw(&d[0..32]),
                    ftype: d[32],
                    length: d[33] as usize,
                    decimals: d[34],
                    flags: 0,
                    offset,
                    autoinc_next: u32::from_le_bytes(d[40..44].try_into().unwrap()),
                    autoinc_step: 0,
                    null_bit: None,
                    varlen_bit: None,
                }
            } else {
                let ftype = d[11];
                let mut length = d[16] as usize;
                let mut decimals = d[17];
                // Clipper / Harbour: character fields wider than 255 bytes
                // keep the high byte in the decimals slot.
                if ftype == b'C' && !matches!(version, 0x30..=0x32) && decimals > 0 {
                    length += decimals as usize * 256;
                    decimals = 0;
                }
                Field {
                    name: cstr(&d[0..11]),
                    raw_name: raw(&d[0..11]),
                    ftype,
                    length,
                    decimals,
                    flags: d[18],
                    offset,
                    autoinc_next: u32::from_le_bytes(d[19..23].try_into().unwrap()),
                    autoinc_step: d[23],
                    null_bit: None,
                    varlen_bit: None,
                }
            };
            offset += f.length;
            h.fields.push(f);
            pos += size;
        }
        if h.fields.is_empty() {
            return err("table has no field descriptors");
        }

        // Visual FoxPro: 263-byte backlink to the .dbc after the terminator.
        if h.is_vfp() && pos + 1 < header_length {
            let bl = &data[pos + 1..header_length.min(pos + 1 + 263)];
            let s = cstr(bl);
            if !s.is_empty() {
                h.backlink = Some(s);
            }
        }

        // _NullFlags: bits are allocated in field order; a Varchar or
        // Varbinary field takes its "short value" bit first, then a
        // nullable field takes its NULL bit (same order as VFP / Harbour).
        let mut bit = 0usize;
        let vfp = h.is_vfp();
        for f in h.fields.iter_mut() {
            if f.ftype == b'0' {
                if f.name.eq_ignore_ascii_case("_NullFlags") {
                    h.null_flags = Some((f.offset, f.length));
                }
                continue;
            }
            if vfp && matches!(f.ftype, b'V' | b'Q') {
                f.varlen_bit = Some(bit);
                bit += 1;
            }
            if f.flags & FLAG_NULLABLE != 0 {
                f.null_bit = Some(bit);
                bit += 1;
            }
        }
        if h.null_flags.is_none() {
            for f in h.fields.iter_mut() {
                f.null_bit = None;
                f.varlen_bit = None;
            }
        }
        Ok(h)
    }

    /// Byte width of the fields plus the deletion flag.
    pub fn computed_record_length(&self) -> usize {
        1 + self.fields.iter().map(|f| f.length).sum::<usize>()
    }
}

/// Field/descriptor names are NUL-terminated ASCII in practice; anything
/// else is kept byte-for-byte as Latin-1 so it can still be reported.
fn cstr(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    b[..end]
        .iter()
        .map(|&c| c as char)
        .collect::<String>()
        .trim_end()
        .to_string()
}

pub fn raw(b: &[u8]) -> Vec<u8> {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    let mut v = b[..end].to_vec();
    while v.last() == Some(&b' ') {
        v.pop();
    }
    v
}

pub fn type_name(f: &Field, vfp: bool) -> &'static str {
    match f.ftype {
        b'C' => "Character",
        b'N' => "Numeric",
        b'F' => "Float",
        b'D' => "Date",
        b'L' => "Logical",
        b'M' => "Memo",
        b'I' => "Integer",
        b'Y' => "Currency",
        b'T' => "DateTime",
        b'B' if vfp => "Double",
        b'B' => "Binary memo",
        b'G' => "General (OLE)",
        b'P' => "Picture",
        b'V' => "Varchar",
        b'Q' => "Varbinary",
        b'W' => "Blob",
        b'0' => "System (_NullFlags)",
        b'+' => "Autoincrement",
        b'@' => "Timestamp",
        b'O' => "Double",
        _ => "unknown",
    }
}
