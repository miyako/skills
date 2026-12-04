//! The PC/IXF data-type registry: IXFCTYPE code -> SQL name and how the
//! value is laid out in the D record. `docs` of the crate README list the
//! same table with the verification status of each entry.
//!
//! Layout notes (PC machine format, IXFTMFRM = "PC"):
//! * integers are two's complement little-endian;
//! * DECIMAL is packed decimal, (precision + 2) / 2 bytes, sign in the
//!   last nibble; IXFCLENG holds precision (3 digits) and scale (2 digits);
//! * DATE, TIME and TIMESTAMP are character strings in ISO form
//!   (`yyyy-mm-dd`, `hh.mm.ss`, `yyyy-mm-dd-hh.mm.ss.nnnnnn`);
//! * variable-length strings carry a 2-byte length (4-byte for LOBs);
//!   for graphic types the length counts double-byte characters;
//! * a nullable column starts with a 2-byte null indicator: X'0000' =
//!   value present, X'FFFF' = NULL.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    SmallInt,
    Integer,
    BigInt,
    Decimal,
    Float,
    DecFloat,
    Char,
    VarChar,
    LongVarChar,
    Graphic,
    VarGraphic,
    LongVarGraphic,
    Date,
    Time,
    Timestamp,
    Blob,
    Clob,
    DbClob,
    Binary,
    VarBinary,
    BlobLocation,
    ClobLocation,
    DbClobLocation,
    Xml,
    Unknown,
}

impl Kind {
    pub fn from_code(code: u16) -> Kind {
        match code {
            384 => Kind::Date,
            388 => Kind::Time,
            392 => Kind::Timestamp,
            404 => Kind::Blob,
            408 => Kind::Clob,
            412 => Kind::DbClob,
            448 => Kind::VarChar,
            452 => Kind::Char,
            456 => Kind::LongVarChar,
            464 => Kind::VarGraphic,
            468 => Kind::Graphic,
            472 => Kind::LongVarGraphic,
            480 => Kind::Float,
            484 => Kind::Decimal,
            492 => Kind::BigInt,
            496 => Kind::Integer,
            500 => Kind::SmallInt,
            908 => Kind::VarBinary,
            912 => Kind::Binary,
            960 => Kind::BlobLocation,
            964 => Kind::ClobLocation,
            968 => Kind::DbClobLocation,
            988 => Kind::Xml,
            996 => Kind::DecFloat,
            _ => Kind::Unknown,
        }
    }

    /// The SQL type name (before length/precision).
    pub fn sql_name(self) -> &'static str {
        match self {
            Kind::SmallInt => "SMALLINT",
            Kind::Integer => "INTEGER",
            Kind::BigInt => "BIGINT",
            Kind::Decimal => "DECIMAL",
            Kind::Float => "FLOAT",
            Kind::DecFloat => "DECFLOAT",
            Kind::Char => "CHAR",
            Kind::VarChar => "VARCHAR",
            Kind::LongVarChar => "LONG VARCHAR",
            Kind::Graphic => "GRAPHIC",
            Kind::VarGraphic => "VARGRAPHIC",
            Kind::LongVarGraphic => "LONG VARGRAPHIC",
            Kind::Date => "DATE",
            Kind::Time => "TIME",
            Kind::Timestamp => "TIMESTAMP",
            Kind::Blob | Kind::BlobLocation => "BLOB",
            Kind::Clob | Kind::ClobLocation => "CLOB",
            Kind::DbClob | Kind::DbClobLocation => "DBCLOB",
            Kind::Binary => "BINARY",
            Kind::VarBinary => "VARBINARY",
            Kind::Xml => "XML",
            Kind::Unknown => "UNKNOWN",
        }
    }

    pub fn is_lob(self) -> bool {
        matches!(
            self,
            Kind::Blob
                | Kind::Clob
                | Kind::DbClob
                | Kind::BlobLocation
                | Kind::ClobLocation
                | Kind::DbClobLocation
        )
    }

    pub fn is_location(self) -> bool {
        matches!(
            self,
            Kind::BlobLocation | Kind::ClobLocation | Kind::DbClobLocation
        )
    }

    pub fn is_character(self) -> bool {
        matches!(
            self,
            Kind::Char | Kind::VarChar | Kind::LongVarChar | Kind::Clob | Kind::ClobLocation
        )
    }

    pub fn is_graphic(self) -> bool {
        matches!(
            self,
            Kind::Graphic
                | Kind::VarGraphic
                | Kind::LongVarGraphic
                | Kind::DbClob
                | Kind::DbClobLocation
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry() {
        assert_eq!(Kind::from_code(496), Kind::Integer);
        assert_eq!(Kind::from_code(964), Kind::ClobLocation);
        assert_eq!(Kind::from_code(964).sql_name(), "CLOB");
        assert_eq!(Kind::from_code(1), Kind::Unknown);
        assert!(Kind::DbClob.is_graphic() && Kind::DbClob.is_lob());
    }
}
