//! Table definitions: the concatenated payloads of a table's 0xFA records.
//!
//! ```text
//! u16 driver version, u16 record length, u16 #fields, u16 #memos, u16 #keys
//! field*: u8 type, u16 offset, zstring name, u16 elements, u16 length,
//!         u16 flags, u16 index,
//!         DECIMAL/PDECIMAL: u8 places, u8 digits
//!         STRING/CSTRING/PSTRING/PICTURE: u16 string length, zstring picture
//!                                         (+1 byte 0x01 when the picture is empty)
//! memo*:  zstring external file (+1 byte 0x01 when empty), zstring name,
//!         u16 length, u16 flags (0x04 BLOB, 0x02 BINARY)
//! key*:   zstring external file (+0x01 when empty), zstring name, u8 flags,
//!         u16 #parts, part*: u16 field number, u16 flags (0x01 descending)
//! ```
//! All little-endian. Names include the Clarion prefix (`CUS:NAME`).

use crate::bytes::Reader;
use crate::encoding::TextEncoding;
use crate::error::{Kind, Result, err};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldType {
    Byte,
    Short,
    UShort,
    Date,
    Time,
    Long,
    ULong,
    SReal,
    Real,
    Decimal,
    PDecimal,
    BFloat4,
    BFloat8,
    String,
    CString,
    PString,
    Picture,
    Group,
    Unknown,
}

impl FieldType {
    pub fn from_code(c: u8) -> FieldType {
        use FieldType::*;
        match c {
            0x01 => Byte,
            0x02 => Short,
            0x03 => UShort,
            0x04 => Date,
            0x05 => Time,
            0x06 => Long,
            0x07 => ULong,
            0x08 => SReal,
            0x09 => Real,
            0x0A => Decimal,
            0x0B => PDecimal,
            0x0D => BFloat4,
            0x0E => BFloat8,
            0x12 => String,
            0x13 => CString,
            0x14 => PString,
            0x15 => Picture,
            0x16 => Group,
            _ => Unknown,
        }
    }

    /// The Clarion data type keyword.
    pub fn name(self) -> &'static str {
        use FieldType::*;
        match self {
            Byte => "BYTE",
            Short => "SHORT",
            UShort => "USHORT",
            Date => "DATE",
            Time => "TIME",
            Long => "LONG",
            ULong => "ULONG",
            SReal => "SREAL",
            Real => "REAL",
            Decimal => "DECIMAL",
            PDecimal => "PDECIMAL",
            BFloat4 => "BFLOAT4",
            BFloat8 => "BFLOAT8",
            String => "STRING",
            CString => "CSTRING",
            PString => "PSTRING",
            Picture => "PICTURE",
            Group => "GROUP",
            Unknown => "UNKNOWN",
        }
    }

    pub fn is_text(self) -> bool {
        matches!(
            self,
            FieldType::String | FieldType::CString | FieldType::PString | FieldType::Picture
        )
    }

    pub fn is_decimal(self) -> bool {
        matches!(self, FieldType::Decimal | FieldType::PDecimal)
    }

    /// Element size when it is fixed by the type.
    pub fn fixed_size(self) -> Option<usize> {
        use FieldType::*;
        match self {
            Byte => Some(1),
            Short | UShort => Some(2),
            Date | Time | Long | ULong | SReal | BFloat4 => Some(4),
            Real | BFloat8 => Some(8),
            _ => None,
        }
    }

    /// True for types decoded from layouts inferred from the Clarion
    /// documentation but not yet confirmed against files written by Clarion.
    pub fn unverified(self) -> bool {
        matches!(
            self,
            FieldType::PDecimal | FieldType::BFloat4 | FieldType::BFloat8 | FieldType::Picture
        )
    }
}

#[derive(Clone, Debug)]
pub struct Field {
    /// Position in the definition (0-based); key parts refer to it.
    pub index: usize,
    pub type_code: u8,
    pub ftype: FieldType,
    pub offset: usize,
    pub name: String,
    pub elements: usize,
    pub length: usize,
    pub flags: u16,
    pub places: u8,
    pub digits: u8,
    pub string_length: u16,
    pub picture: String,
    /// Index of the enclosing GROUP field, if any.
    pub parent: Option<usize>,
}

impl Field {
    pub fn label(&self) -> &str {
        self.name.split_once(':').map_or(&self.name, |(_, l)| l)
    }
    pub fn prefix(&self) -> Option<&str> {
        self.name.split_once(':').map(|(p, _)| p)
    }
    /// Number of DIM elements (1 for scalars).
    pub fn count(&self) -> usize {
        self.elements.max(1)
    }
    pub fn element_length(&self) -> usize {
        self.length / self.count()
    }
}

#[derive(Clone, Debug)]
pub struct MemoDef {
    pub external: String,
    pub name: String,
    pub length: u16,
    pub flags: u16,
}

impl MemoDef {
    pub fn label(&self) -> &str {
        self.name.split_once(':').map_or(&self.name, |(_, l)| l)
    }
    pub fn is_blob(&self) -> bool {
        self.flags & 0x04 != 0
    }
    pub fn is_binary(&self) -> bool {
        self.flags & 0x02 != 0
    }
}

#[derive(Clone, Debug)]
pub struct KeyPart {
    pub field: usize,
    pub flags: u16,
}

#[derive(Clone, Debug)]
pub struct KeyDef {
    pub external: String,
    pub name: String,
    pub flags: u8,
    pub parts: Vec<KeyPart>,
}

impl KeyDef {
    pub fn label(&self) -> &str {
        self.name.split_once(':').map_or(&self.name, |(_, l)| l)
    }
}

#[derive(Clone, Debug)]
pub struct TableDef {
    pub driver_version: u16,
    pub record_length: usize,
    pub fields: Vec<Field>,
    pub memos: Vec<MemoDef>,
    pub keys: Vec<KeyDef>,
    /// Bytes after the last key definition (expected 0).
    pub trailing: usize,
}

impl TableDef {
    pub fn parse(bytes: &[u8], enc: &TextEncoding) -> Result<TableDef> {
        let mut r = Reader::new(bytes, Kind::InvalidTableDefinition);
        let driver_version = r.le16()?;
        let record_length = r.le16()? as usize;
        let nf = r.le16()? as usize;
        let nm = r.le16()? as usize;
        let nk = r.le16()? as usize;
        let mut fields: Vec<Field> = Vec::with_capacity(nf.min(1024));
        let mut last_unknown: Option<usize> = None;
        for i in 0..nf {
            let type_code = r.u8()?;
            let ftype = FieldType::from_code(type_code);
            let offset = r.le16()? as usize;
            let name = enc.decode(r.zstring()?);
            let elements = r.le16()? as usize;
            let length = r.le16()? as usize;
            let flags = r.le16()?;
            r.le16()?; // field number (= position)
            let (mut places, mut digits, mut string_length) = (0, 0, 0);
            let mut picture = String::new();
            if ftype.is_decimal() {
                places = r.u8()?;
                digits = r.u8()?;
            } else if ftype.is_text() {
                string_length = r.le16()?;
                let p = r.zstring()?;
                if p.is_empty() {
                    r.u8()?;
                }
                picture = enc.decode(p);
            }
            if offset + length > record_length {
                return match last_unknown {
                    Some(u) => err(
                        Kind::InvalidTableDefinition,
                        format!(
                            "field {name} lies outside the record; the unsupported type 0x{:02x} of field {} \
                             probably carries extra definition bytes",
                            fields[u].type_code, fields[u].name
                        ),
                    ),
                    None => err(
                        Kind::InvalidTableDefinition,
                        format!(
                            "field {name} (offset {offset}, length {length}) lies outside the \
                             {record_length}-byte record"
                        ),
                    ),
                };
            }
            if ftype == FieldType::Unknown {
                last_unknown = Some(i);
            }
            fields.push(Field {
                index: i,
                type_code,
                ftype,
                offset,
                name,
                elements,
                length,
                flags,
                places,
                digits,
                string_length,
                picture,
                parent: None,
            });
        }
        assign_parents(&mut fields);
        let mut memos = Vec::with_capacity(nm.min(256));
        for _ in 0..nm {
            let ext = r.zstring()?;
            if ext.is_empty() {
                r.u8()?;
            }
            let external = enc.decode(ext);
            let name = enc.decode(r.zstring()?);
            let length = r.le16()?;
            let flags = r.le16()?;
            memos.push(MemoDef {
                external,
                name,
                length,
                flags,
            });
        }
        let mut keys = Vec::with_capacity(nk.min(256));
        for _ in 0..nk {
            let ext = r.zstring()?;
            if ext.is_empty() {
                r.u8()?;
            }
            let external = enc.decode(ext);
            let name = enc.decode(r.zstring()?);
            let flags = r.u8()?;
            let np = r.le16()? as usize;
            let mut parts = Vec::with_capacity(np.min(64));
            for _ in 0..np {
                let field = r.le16()? as usize;
                let pflags = r.le16()?;
                if field >= fields.len() {
                    return err(
                        Kind::InvalidTableDefinition,
                        format!("key {name} uses field {field}, which does not exist"),
                    );
                }
                parts.push(KeyPart {
                    field,
                    flags: pflags,
                });
            }
            keys.push(KeyDef {
                external,
                name,
                flags,
                parts,
            });
        }
        Ok(TableDef {
            driver_version,
            record_length,
            fields,
            memos,
            keys,
            trailing: r.remaining(),
        })
    }

    /// Fields directly inside `parent` (None = top level), in order.
    pub fn children(&self, parent: Option<usize>) -> impl Iterator<Item = &Field> {
        self.fields.iter().filter(move |f| f.parent == parent)
    }
}

/// A field belongs to the closest preceding GROUP whose byte range contains
/// it (definitions list a GROUP before its members).
fn assign_parents(fields: &mut [Field]) {
    let mut stack: Vec<usize> = Vec::new();
    for i in 0..fields.len() {
        let (o, l) = (fields[i].offset, fields[i].length);
        while let Some(&g) = stack.last() {
            let (go, gl) = (fields[g].offset, fields[g].length);
            if go <= o && o + l <= go + gl {
                break;
            }
            stack.pop();
        }
        fields[i].parent = stack.last().copied();
        if fields[i].ftype == FieldType::Group {
            stack.push(i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoding;

    fn field(w: &mut Vec<u8>, t: u8, off: u16, name: &str, el: u16, len: u16) {
        w.push(t);
        w.extend(off.to_le_bytes());
        w.extend(name.as_bytes());
        w.push(0);
        w.extend(el.to_le_bytes());
        w.extend(len.to_le_bytes());
        w.extend(0u16.to_le_bytes());
        w.extend(0u16.to_le_bytes());
    }

    #[test]
    fn parse_definition() {
        let mut w = Vec::new();
        for v in [1u16, 20, 4, 1, 1] {
            w.extend(v.to_le_bytes());
        }
        field(&mut w, 0x06, 0, "T:ID", 1, 4);
        field(&mut w, 0x16, 4, "T:ADDR", 1, 10);
        field(&mut w, 0x12, 4, "T:CITY", 1, 10);
        w.extend(10u16.to_le_bytes());
        w.extend(b"@s10\0");
        field(&mut w, 0x0A, 14, "T:AMT", 1, 2);
        w.extend([2u8, 3]);
        // memo
        w.extend(b"\0\x01T:NOTES\0");
        w.extend(100u16.to_le_bytes());
        w.extend(4u16.to_le_bytes());
        // key
        w.extend(b"\0\x01T:KEYID\0\x01");
        w.extend(1u16.to_le_bytes());
        w.extend(0u16.to_le_bytes());
        w.extend(1u16.to_le_bytes());
        let d = TableDef::parse(&w, &encoding::from_name("cp1252").unwrap()).unwrap();
        assert_eq!(d.record_length, 20);
        assert_eq!(d.fields.len(), 4);
        assert_eq!(d.fields[2].picture, "@s10");
        assert_eq!(d.fields[2].parent, Some(1));
        assert_eq!(d.fields[3].parent, None);
        assert_eq!(d.fields[3].places, 2);
        assert_eq!(d.fields[0].label(), "ID");
        assert_eq!(d.fields[0].prefix(), Some("T"));
        assert!(d.memos[0].is_blob());
        assert_eq!(d.keys[0].parts[0].field, 0);
        assert_eq!(d.keys[0].parts[0].flags, 1);
        assert_eq!(d.trailing, 0);
        // truncated definitions fail cleanly
        for n in 0..w.len() {
            let _ = TableDef::parse(&w[..n], &encoding::from_name("cp1252").unwrap());
        }
    }

    #[test]
    fn field_outside_record() {
        let mut w = Vec::new();
        for v in [1u16, 4, 1, 0, 0] {
            w.extend(v.to_le_bytes());
        }
        field(&mut w, 0x06, 2, "T:ID", 1, 4);
        assert!(TableDef::parse(&w, &encoding::from_name("cp1252").unwrap()).is_err());
    }
}
