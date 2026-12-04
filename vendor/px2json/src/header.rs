//! The `.DB` header: fixed part (0x00..0x58), the Paradox 4+ data header
//! (0x58..0x78), field descriptors, table name and field names.
//!
//! Every multi-byte header value is little-endian. Offsets follow Randy
//! Beck's "The PARADOX File Structure" and pxlib's `fileformat.h`, which
//! agree on everything parsed here. Nothing in the header is trusted: every
//! offset is bounds-checked and the decoded field widths must add up to the
//! record size.

/// Paradox field type codes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FieldType {
    Alpha,
    Date,
    Short,
    Long,
    Currency,
    Number,
    Logical,
    Memo,
    Blob,
    FmtMemo,
    Ole,
    Graphic,
    Time,
    Timestamp,
    AutoInc,
    Bcd,
    Bytes,
    Unknown(u8),
}

impl FieldType {
    pub fn from_code(c: u8) -> FieldType {
        match c {
            0x01 => FieldType::Alpha,
            0x02 => FieldType::Date,
            0x03 => FieldType::Short,
            0x04 => FieldType::Long,
            0x05 => FieldType::Currency,
            0x06 => FieldType::Number,
            0x09 => FieldType::Logical,
            0x0C => FieldType::Memo,
            0x0D => FieldType::Blob,
            0x0E => FieldType::FmtMemo,
            0x0F => FieldType::Ole,
            0x10 => FieldType::Graphic,
            0x14 => FieldType::Time,
            0x15 => FieldType::Timestamp,
            0x16 => FieldType::AutoInc,
            0x17 => FieldType::Bcd,
            0x18 => FieldType::Bytes,
            other => FieldType::Unknown(other),
        }
    }

    /// The type name used by Paradox and Database Desktop.
    pub fn name(self) -> &'static str {
        match self {
            FieldType::Alpha => "Alpha",
            FieldType::Date => "Date",
            FieldType::Short => "Short",
            FieldType::Long => "Long Integer",
            FieldType::Currency => "Money",
            FieldType::Number => "Number",
            FieldType::Logical => "Logical",
            FieldType::Memo => "Memo",
            FieldType::Blob => "Binary",
            FieldType::FmtMemo => "Formatted Memo",
            FieldType::Ole => "OLE",
            FieldType::Graphic => "Graphic",
            FieldType::Time => "Time",
            FieldType::Timestamp => "Timestamp",
            FieldType::AutoInc => "Autoincrement",
            FieldType::Bcd => "BCD",
            FieldType::Bytes => "Bytes",
            FieldType::Unknown(_) => "Unknown",
        }
    }

    /// The one-letter type symbol of Database Desktop's Restructure dialog.
    pub fn symbol(self) -> &'static str {
        match self {
            FieldType::Alpha => "A",
            FieldType::Date => "D",
            FieldType::Short => "S",
            FieldType::Long => "I",
            FieldType::Currency => "$",
            FieldType::Number => "N",
            FieldType::Logical => "L",
            FieldType::Memo => "M",
            FieldType::Blob => "B",
            FieldType::FmtMemo => "F",
            FieldType::Ole => "O",
            FieldType::Graphic => "G",
            FieldType::Time => "T",
            FieldType::Timestamp => "@",
            FieldType::AutoInc => "+",
            FieldType::Bcd => "#",
            FieldType::Bytes => "Y",
            FieldType::Unknown(_) => "?",
        }
    }

    /// Stored (at least partly) in the `.MB` file.
    pub fn is_blob(self) -> bool {
        matches!(
            self,
            FieldType::Memo
                | FieldType::Blob
                | FieldType::FmtMemo
                | FieldType::Ole
                | FieldType::Graphic
        )
    }

    /// The physical width for a descriptor size byte, or an error when the
    /// size is impossible for the type.
    fn width(self, size: u8) -> Result<usize, String> {
        let fixed = |w: usize| {
            if size as usize == w {
                Ok(w)
            } else {
                Err(format!(
                    "{} field with size {size} (expected {w})",
                    self.name()
                ))
            }
        };
        match self {
            FieldType::Short => fixed(2),
            FieldType::Date | FieldType::Long | FieldType::Time | FieldType::AutoInc => fixed(4),
            FieldType::Currency | FieldType::Number | FieldType::Timestamp => fixed(8),
            FieldType::Logical => fixed(1),
            // The size byte of a BCD field is its scale (digits after the
            // decimal point); BCD values always occupy 17 bytes.
            FieldType::Bcd if size <= 32 => Ok(17),
            FieldType::Bcd => Err(format!("BCD field with scale {size} (at most 32)")),
            // The 10-byte BLOB trailer plus 0..240 bytes stored inline.
            t if t.is_blob() && size >= 10 => Ok(size as usize),
            t if t.is_blob() => Err(format!("{} field with size {size} (at least 10)", t.name())),
            _ if size == 0 => Err(format!("{} field with size 0", self.name())),
            _ => Ok(size as usize),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Field {
    /// Name bytes as stored (decoded later with the table's code page).
    pub raw_name: Vec<u8>,
    /// Decoded name, filled in by `Table::open`.
    pub name: String,
    pub ftype: FieldType,
    pub code: u8,
    /// The descriptor's size byte (the scale, for BCD).
    pub size: u8,
    /// Physical width in the record.
    pub width: usize,
    /// Byte offset in the record.
    pub offset: usize,
}

impl Field {
    pub fn scale(&self) -> Option<u8> {
        (self.ftype == FieldType::Bcd).then_some(self.size)
    }
}

/// Paradox format generation, from the file version byte at 0x39.
pub fn version_name(id: u8) -> &'static str {
    match id {
        3 => "3.0",
        4 => "3.5",
        5..=9 => "4.x",
        10 | 11 => "5.x",
        12 => "7.x",
        _ => "unknown",
    }
}

pub fn file_type_name(t: u8) -> &'static str {
    match t {
        0 => "keyed table (.DB)",
        1 => "primary index (.PX)",
        2 => "unkeyed table (.DB)",
        3 => "non-incrementing secondary index (.Xnn)",
        4 => "secondary index (.Ynn)",
        5 => "incrementing secondary index (.Xnn)",
        6 => "non-incrementing composite secondary index (.XGn)",
        7 => "composite secondary index (.YGn)",
        8 => "incrementing composite secondary index (.XGn)",
        _ => "unknown",
    }
}

pub struct Header {
    pub record_size: usize,
    pub header_size: usize,
    pub file_type: u8,
    pub max_table_size: u8,
    pub block_size: usize,
    pub num_records: u32,
    pub next_block: u16,
    pub file_blocks: u16,
    pub first_block: u16,
    pub last_block: u16,
    pub modified_flags1: u8,
    pub index_field_number: u8,
    pub num_fields: usize,
    pub primary_key_fields: usize,
    pub encryption1: u32,
    pub sort_order: u8,
    pub modified_flags2: u8,
    pub write_protected: u8,
    pub version_id: u8,
    pub aux_passwords: u8,
    pub auto_inc: u32,
    pub index_update_required: u8,
    pub ref_integrity: u8,
    /// Paradox 4+ data header (0x58..0x78), when present.
    pub data_header: Option<DataHeader>,
    /// The key used to descramble data blocks; 0 when not encrypted.
    pub key: u32,
    pub table_name: Vec<u8>,
    pub fields: Vec<Field>,
    /// Sort order / language driver name stored after the field names
    /// (`ascii`, `intl850`, `ANSIINTL`, ...), when found.
    pub sort_order_name: Option<String>,
    /// The fixed header bytes (0x00..0x58, or 0x00..0x78 with the data
    /// header), kept so that undocumented fields can be inspected.
    pub raw: Vec<u8>,
    pub warnings: Vec<String>,
}

pub struct DataHeader {
    pub file_version_3: u16,
    pub file_version_4: u16,
    pub encryption2: u32,
    pub file_update_time: u32,
    pub hi_field_id: u16,
    pub code_page: u16,
    pub change_count4: u16,
}

fn u16_at(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}

fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// Reads a NUL-terminated string at `*pos`, at most `max` bytes, and moves
/// `*pos` past the terminator.
fn asciiz(b: &[u8], pos: &mut usize, max: usize) -> Option<Vec<u8>> {
    let start = *pos;
    let end = start.checked_add(max)?.min(b.len());
    let rel = b.get(start..end)?.iter().position(|&c| c == 0)?;
    *pos = start + rel + 1;
    Some(b[start..start + rel].to_vec())
}

/// True for the file types whose header lists field names (data files and
/// .Xnn/.XGn secondary indexes); .PX and .Ynn headers stop after the table
/// name.
fn has_field_names(file_type: u8) -> bool {
    matches!(file_type, 0 | 2 | 3 | 5 | 6 | 8)
}

impl Header {
    pub fn is_table(&self) -> bool {
        matches!(self.file_type, 0 | 2)
    }

    pub fn encrypted(&self) -> bool {
        self.key != 0
    }

    pub fn code_page(&self) -> Option<u16> {
        self.data_header
            .as_ref()
            .map(|d| d.code_page)
            .filter(|&c| c != 0)
    }

    /// Parses a header from the first bytes of a file (`bytes` should hold
    /// at least `headerSize` bytes when available). `file_len` is the size
    /// of the whole file. Errors mean "not a (supported) Paradox file".
    pub fn parse(bytes: &[u8], file_len: u64) -> Result<Header, String> {
        if bytes.len() < 0x58 {
            return Err(format!(
                "file too small for a Paradox header ({} bytes, at least 88 needed)",
                bytes.len()
            ));
        }
        let b = bytes;
        let mut warnings = Vec::new();
        let record_size = u16_at(b, 0x00) as usize;
        let header_size = u16_at(b, 0x02) as usize;
        let file_type = b[0x04];
        let max_table_size = b[0x05];
        let version_id = b[0x39];
        if file_type > 8 {
            return Err(format!("unknown file type {file_type} at offset 0x04"));
        }
        if !(1..=32).contains(&max_table_size) {
            return Err(format!(
                "block size code {max_table_size} at offset 0x05 is out of range (1..32)"
            ));
        }
        if !(3..=15).contains(&version_id) {
            return Err(format!(
                "unknown file version 0x{version_id:02X} at offset 0x39 (Paradox uses 3..12)"
            ));
        }
        if version_id > 12 {
            warnings.push(format!(
                "file version 0x{version_id:02X} is newer than Paradox 7 (0x0C); read with the \
                 Paradox 7 layout -- verify the output"
            ));
        }
        if record_size == 0 {
            return Err("record size is zero".into());
        }
        if header_size < 0x58 {
            return Err(format!("header size {header_size} is smaller than 88"));
        }
        if header_size as u64 > file_len {
            return Err(format!(
                "header size {header_size} exceeds the file size {file_len}"
            ));
        }
        if header_size % 0x800 != 0 {
            warnings.push(format!(
                "header size {header_size} is not a multiple of 2048 (Paradox writes 2048)"
            ));
        }
        let block_size = max_table_size as usize * 0x400;
        if !matches!(max_table_size, 1 | 2 | 3 | 4 | 8 | 16 | 32) {
            warnings.push(format!("unusual block size {block_size}"));
        }
        if record_size + 6 > block_size {
            return Err(format!(
                "record size {record_size} does not fit in a {block_size}-byte block"
            ));
        }
        let num_fields_raw = i16::from_le_bytes([b[0x21], b[0x22]]);
        if !(1..=255).contains(&num_fields_raw) {
            return Err(format!(
                "implausible field count {num_fields_raw} at offset 0x21 (1..255)"
            ));
        }
        let num_fields = num_fields_raw as usize;
        let primary_key_fields = i16::from_le_bytes([b[0x23], b[0x24]]).max(0) as usize;
        let encryption1 = u32_at(b, 0x25);

        // Paradox 4.0+ data and .Xnn files carry a second header at 0x58.
        let has_data_header = version_id >= 5 && has_field_names(file_type);
        let data_header = if has_data_header {
            if b.len() < 0x78 {
                return Err("header too small for the Paradox 4+ data header".into());
            }
            Some(DataHeader {
                file_version_3: u16_at(b, 0x58),
                file_version_4: u16_at(b, 0x5A),
                encryption2: u32_at(b, 0x5C),
                file_update_time: u32_at(b, 0x60),
                hi_field_id: u16_at(b, 0x64),
                code_page: u16_at(b, 0x6A),
                change_count4: u16_at(b, 0x70),
            })
        } else {
            None
        };
        let key = if encryption1 == 0xFF00_FF00 {
            data_header.as_ref().map_or(0, |d| d.encryption2)
        } else {
            encryption1
        };

        // Field descriptors.
        let mut pos = if has_data_header { 0x78 } else { 0x58 };
        let desc_end = pos + 2 * num_fields;
        if desc_end > b.len() || desc_end > header_size {
            return Err(format!(
                "{num_fields} field descriptors do not fit in the {header_size}-byte header"
            ));
        }
        let mut fields = Vec::with_capacity(num_fields);
        let mut offset = 0usize;
        for i in 0..num_fields {
            let code = b[pos];
            let size = b[pos + 1];
            pos += 2;
            let ftype = FieldType::from_code(code);
            let width = ftype
                .width(size)
                .map_err(|e| format!("field {}: {e}", i + 1))?;
            fields.push(Field {
                raw_name: Vec::new(),
                name: String::new(),
                ftype,
                code,
                size,
                width,
                offset,
            });
            offset += width;
        }

        // Runtime pointers: tableNamePtr, then one name pointer per field
        // (data and .Xnn files only). Their values are meaningless on disk.
        pos += 4;
        if has_field_names(file_type) {
            pos += 4 * num_fields;
        }
        let name_len = if version_id >= 12 { 261 } else { 79 };
        let table_name = match b.get(pos..pos + name_len) {
            Some(s) => {
                let end = s.iter().position(|&c| c == 0).unwrap_or(s.len());
                s[..end].to_vec()
            }
            None => {
                return Err("header too small for the table name".into());
            }
        };
        pos += name_len;

        let mut sort_order_name = None;
        if has_field_names(file_type) {
            let limit = header_size.min(b.len());
            for (i, f) in fields.iter_mut().enumerate() {
                match asciiz(&b[..limit], &mut pos, 261) {
                    Some(n) => f.raw_name = n,
                    None => {
                        return Err(format!(
                            "field name {} is not terminated inside the header",
                            i + 1
                        ));
                    }
                }
            }
            sort_order_name = find_sort_order(&b[..limit], pos, num_fields);
        } else {
            for (i, f) in fields.iter_mut().enumerate() {
                f.raw_name = format!("field{}", i + 1).into_bytes();
            }
        }

        let h = Header {
            record_size,
            header_size,
            file_type,
            max_table_size,
            block_size,
            num_records: u32_at(b, 0x06),
            next_block: u16_at(b, 0x0A),
            file_blocks: u16_at(b, 0x0C),
            first_block: u16_at(b, 0x0E),
            last_block: u16_at(b, 0x10),
            modified_flags1: b[0x14],
            index_field_number: b[0x15],
            num_fields,
            primary_key_fields,
            encryption1,
            sort_order: b[0x29],
            modified_flags2: b[0x2A],
            write_protected: b[0x38],
            version_id,
            aux_passwords: b[0x3D],
            auto_inc: u32_at(b, 0x49),
            index_update_required: b[0x4F],
            ref_integrity: b[0x55],
            data_header,
            key,
            table_name,
            fields,
            sort_order_name,
            raw: b[..if has_data_header { 0x78 } else { 0x58 }].to_vec(),
            warnings,
        };
        Ok(h)
    }

    /// Checks that only apply to data tables (the record layout must match
    /// the descriptors exactly).
    pub fn validate_table(&self) -> Result<(), String> {
        if !self.is_table() {
            return Err(format!(
                "this is a {}, not a table; read the .DB file",
                file_type_name(self.file_type)
            ));
        }
        let sum: usize = self.fields.iter().map(|f| f.width).sum();
        if sum != self.record_size {
            return Err(format!(
                "field widths add up to {sum} bytes but the record size is {}",
                self.record_size
            ));
        }
        if self.primary_key_fields > self.num_fields {
            return Err(format!(
                "{} primary key fields declared for {} fields",
                self.primary_key_fields, self.num_fields
            ));
        }
        Ok(())
    }
}

/// After the field names come an optional `cryptInfo` area (encrypted
/// tables), one 2-byte field number per field and the ASCIIZ sort order
/// name. The `cryptInfo` size is not documented, so try the plausible
/// positions and accept the first printable name.
fn find_sort_order(b: &[u8], names_end: usize, n: usize) -> Option<String> {
    for skip in [2 * n, 3 * n, 256 + 2 * n] {
        let mut p = names_end + skip;
        if let Some(s) = asciiz(b, &mut p, 32) {
            if (2..=31).contains(&s.len()) && s.iter().all(|c| c.is_ascii_graphic()) {
                return Some(String::from_utf8_lossy(&s).into_owned());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths() {
        assert_eq!(FieldType::Bcd.width(2), Ok(17));
        assert_eq!(FieldType::Alpha.width(30), Ok(30));
        assert!(FieldType::Short.width(4).is_err());
        assert!(FieldType::Memo.width(9).is_err());
        assert_eq!(FieldType::Graphic.width(10), Ok(10));
        assert!(FieldType::Alpha.width(0).is_err());
    }

    #[test]
    fn rejects_garbage() {
        assert!(Header::parse(&[0u8; 40], 40).is_err());
        let mut b = vec![0u8; 0x800];
        b[0] = 10;
        b[2] = 0x00;
        b[3] = 0x08;
        b[4] = 2;
        b[5] = 1;
        b[0x39] = 0x30; // not a version byte
        b[0x21] = 1;
        match Header::parse(&b, 0x800) {
            Err(e) => assert!(e.contains("file version"), "{e}"),
            Ok(_) => panic!("accepted a bad version byte"),
        }
    }
}
