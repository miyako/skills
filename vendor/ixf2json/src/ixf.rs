//! Opening a PC/IXF file: H, T, C (and A) records, the schema, and the
//! streaming walk over D records with the logical-row assembler.
//!
//! Field layouts (offsets count from the start of the record, i.e. the
//! record-length indicator is bytes 0..6 and the type byte is byte 6):
//!
//! H: IXFHID 3 (`IXF`), IXFHVERS 4, IXFHPROD 12, IXFHDATE 8, IXFHTIME 6,
//!    IXFHHCNT 5, IXFHSBCP 5, IXFHDBCP 5, IXFHFIL1 2.
//! T: IXFTNAML 3, IXFTNAME 256, IXFTQULL 3, IXFTQUAL 256, IXFTSRC 12,
//!    IXFTDATA 1, IXFTFORM 1, IXFTMFRM 5, IXFTLOC 1, IXFTCCNT 5,
//!    IXFTFIL1 2, IXFTDESC 30, IXFTPKNM 257, then reserved areas.
//! C: IXFCNAML 3, IXFCNAME 256, IXFCNULL 1, IXFCDEF 1, IXFCSLCT 1,
//!    IXFCKPOS 2, IXFCCLAS 1, IXFCTYPE 3, IXFCSBCP 5, IXFCDBCP 5,
//!    IXFCLENG 5, IXFCDRID 3, IXFCPOSN 6, IXFCDESC 30, IXFCLOBL 20,
//!    IXFCUDTL 3, IXFCUDTN 256, IXFCDEFL 3, IXFCDEFV 254, IXFCREF 1,
//!    IXFCNDIM 2, IXFCDSIZ (variable).
//! D: IXFDRID 3, IXFDFIL1 4, IXFDCOLS (variable, at most 32,771 bytes).
//! A: IXFAPPID 12, IXFADATA (variable).
//!
//! Fields after the ones a parser needs may be missing in short records
//! (older or foreign exporters): they are then reported as absent, and
//! any bytes after the known fields are kept as hex.

use crate::application::{self, AppRecord};
use crate::encoding::{self, TextEncoding};
use crate::lob::{self, Resolver};
use crate::record::{End, Fields, MAX_D_DATA, Reader, Record, parse_decimal};
use crate::types::Kind;
use crate::value::{self, FloatOrder, Temporal, Value, hex, invalid};
use std::io::Read;
use std::path::{Path, PathBuf};

/// Stored A records are capped (each one is at most ~1 MB); later ones
/// are only counted.
const MAX_STORED_APP_RECORDS: usize = 10_000;

pub struct Options {
    pub encoding: Option<String>,
    pub graphic_encoding: Option<String>,
    pub float_order: FloatOrder,
    pub resource_dir: Option<PathBuf>,
    pub resolve: bool,
    pub max_lob_size: u64,
    pub trim: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            encoding: None,
            graphic_encoding: None,
            float_order: FloatOrder::Auto,
            resource_dir: None,
            resolve: true,
            max_lob_size: 256 << 20,
            trim: false,
        }
    }
}

pub struct Header {
    pub id: String,
    pub version: String,
    pub product: String,
    pub date: String,
    pub time: String,
    pub heading_count: Option<u64>,
    pub sbcp: Option<u32>,
    pub dbcp: Option<u32>,
    pub extra: Vec<u8>,
}

pub struct TableDesc {
    pub name: String,
    pub name_raw: Vec<u8>,
    pub qualifier: Option<String>,
    pub source: Option<String>,
    pub data_convention: Option<String>,
    pub data_format: Option<String>,
    pub machine_format: Option<String>,
    pub location: Option<String>,
    pub column_count: Option<u64>,
    pub description: Option<String>,
    pub primary_key_name: Option<String>,
    pub extra: Vec<u8>,
}

#[derive(Default)]
pub struct FloatState {
    /// Decided byte order (true = little-endian).
    pub little: Option<bool>,
    /// Values read before the order was decided (plausible either way).
    pub undecided: usize,
    /// Values implausible in the decided order but plausible in the other.
    pub suspicious: usize,
    pub first_suspicious_row: Option<usize>,
}

pub struct Column {
    pub offset: u64,
    pub name: String,
    pub name_raw: Vec<u8>,
    pub nullable: Option<char>,
    pub has_default: Option<char>,
    pub selected: Option<char>,
    pub key_position: Option<u64>,
    pub class: Option<char>,
    pub type_raw: String,
    pub type_code: Option<u16>,
    pub kind: Kind,
    pub sbcp: Option<u32>,
    pub dbcp: Option<u32>,
    pub length_raw: String,
    pub drid: Option<u64>,
    pub position: Option<u64>,
    pub description: Option<String>,
    pub lob_length: Option<u64>,
    pub udt_name: Option<String>,
    pub default_value: Option<String>,
    pub reference: Option<char>,
    pub dimensions: Option<u64>,
    pub dimension_sizes: Option<String>,
    pub extra: Vec<u8>,
    /// Character encoding (character types), `Ok(None)` = FOR BIT DATA.
    pub char_enc: Result<Option<TextEncoding>, String>,
    /// Encoding of graphic types.
    pub graphic_enc: Result<TextEncoding, String>,
    pub float: FloatState,
    /// Values of this column that could not be decoded, and the first row.
    pub invalid: usize,
    pub first_invalid: Option<(usize, String)>,
}

impl Column {
    /// DECIMAL precision/scale from IXFCLENG (`PPPSS`).
    pub fn precision_scale(&self) -> Option<(u32, u32)> {
        let l = self.length_raw.trim();
        if l.len() == 5 && l.bytes().all(|c| c.is_ascii_digit()) {
            Some((l[..3].parse().ok()?, l[3..].parse().ok()?))
        } else {
            None
        }
    }

    pub fn length(&self) -> Option<u64> {
        parse_decimal(self.length_raw.as_bytes())
    }

    pub fn is_nullable(&self) -> bool {
        self.nullable == Some('Y')
    }

    pub fn is_bit_data(&self) -> bool {
        self.kind.is_character() && matches!(self.char_enc, Ok(None))
    }

    /// Width of the column's data in its D record when it is fixed
    /// (excluding the null indicator), for the overlap check.
    fn fixed_width(&self) -> Option<u64> {
        let l = self.length();
        match self.kind {
            Kind::SmallInt => Some(2),
            Kind::Integer => Some(4),
            Kind::BigInt => Some(8),
            Kind::Float | Kind::DecFloat => l,
            Kind::Decimal => self.precision_scale().map(|(p, _)| p as u64 / 2 + 1),
            Kind::Char | Kind::Binary => l,
            Kind::Graphic => l.map(|n| n * 2),
            Kind::Date => Some(10),
            Kind::Time => Some(8),
            Kind::Timestamp => Some(l.unwrap_or(26)),
            _ => None,
        }
    }

    /// The SQL type as Db2 would show it, e.g. `DECIMAL(9,2)`,
    /// `VARCHAR(40) FOR BIT DATA`.
    pub fn sql_type(&self) -> String {
        let base = self.kind.sql_name();
        let l = self.length();
        let s = match self.kind {
            Kind::Decimal => match self.precision_scale() {
                Some((p, s)) => format!("{base}({p},{s})"),
                None => base.to_string(),
            },
            Kind::Float => match l {
                Some(4) => "REAL".into(),
                _ => "DOUBLE".into(),
            },
            Kind::DecFloat => match l {
                Some(8) => "DECFLOAT(16)".into(),
                _ => "DECFLOAT(34)".into(),
            },
            Kind::Char
            | Kind::VarChar
            | Kind::Graphic
            | Kind::VarGraphic
            | Kind::Binary
            | Kind::VarBinary => match l {
                Some(n) => format!("{base}({n})"),
                None => base.to_string(),
            },
            Kind::Timestamp => match l {
                Some(n) if n > 20 => format!("{base}({})", n - 20),
                Some(19) => format!("{base}(0)"),
                _ => base.to_string(),
            },
            k if k.is_lob() => match self.lob_length {
                Some(n) => format!("{base}({n})"),
                None => base.to_string(),
            },
            Kind::Unknown => format!("UNKNOWN({})", self.type_raw.trim()),
            _ => base.to_string(),
        };
        if self.is_bit_data() {
            format!("{s} FOR BIT DATA")
        } else {
            s
        }
    }
}

#[derive(Default)]
pub struct Stats {
    pub walked: bool,
    pub d_records: usize,
    pub a_records: usize,
    pub other_records: usize,
    pub rows: usize,
    pub incomplete_rows: usize,
    pub orphan_records: usize,
    pub oversize_records: usize,
    pub invalid_values: usize,
    pub unsupported_values: usize,
    pub lob_references: usize,
    pub lob_resolved: usize,
    pub lob_errors: usize,
    pub lob_inline: usize,
    pub xml_references: usize,
    pub xml_resolved: usize,
    pub xml_errors: usize,
    pub nulls: usize,
    /// Why reading stopped before a clean end of input.
    pub broken: Option<String>,
    pub bytes: u64,
}

/// One logical row.
pub struct Row {
    /// 1-based position in the file.
    pub recno: usize,
    /// Offset of its first D record.
    pub offset: u64,
    /// False when D records were missing (their columns are `Invalid`).
    pub complete: bool,
    pub values: Vec<Value>,
}

pub struct Ixf {
    pub path: String,
    reader: Reader<Box<dyn Read>>,
    pending: Option<Record>,
    pub header: Header,
    pub table: TableDesc,
    pub columns: Vec<Column>,
    pub app_records: Vec<AppRecord>,
    pub record_types_seen: Vec<(char, usize)>,
    pub stats: Stats,
    pub warnings: Vec<String>,
    pub meta_encoding: Option<TextEncoding>,
    pub meta_encoding_source: &'static str,
    pub max_drid: usize,
    pub resolver: Resolver,
    pub opts: Options,
}

fn text_field(b: Option<&[u8]>) -> Option<String> {
    let b = b?;
    let s = String::from_utf8_lossy(b);
    let t = s.trim_end_matches([' ', '\0']).to_string();
    if t.is_empty() { None } else { Some(t) }
}

fn char_field(b: Option<&[u8]>) -> Option<char> {
    match b? {
        [c] if *c != b' ' && *c != 0 => Some(*c as char),
        _ => None,
    }
}

fn num_field(b: Option<&[u8]>) -> Option<u64> {
    parse_decimal(b?)
}

impl Ixf {
    fn decode_meta(&mut self, raw: &[u8]) -> String {
        let raw = trim_raw(raw);
        match &self.meta_encoding {
            Some(e) => e.decode(raw).0,
            None => String::from_utf8_lossy(raw).into_owned(),
        }
    }

    /// Opens `path` ("-" for standard input) and reads everything up to
    /// the first D record.
    pub fn open(path: &str, opts: Options) -> Result<Ixf, String> {
        let (src, default_dir): (Box<dyn Read>, Option<PathBuf>) = if path == "-" {
            (Box::new(std::io::stdin().lock()), None)
        } else {
            let p = Path::new(path);
            if p.is_dir() {
                return Err(format!("{path}: is a directory"));
            }
            let f = std::fs::File::open(p).map_err(|e| format!("{path}: {e}"))?;
            let dir = p
                .parent()
                .map(|d| {
                    if d.as_os_str().is_empty() {
                        Path::new(".")
                    } else {
                        d
                    }
                })
                .map(Path::to_path_buf);
            (Box::new(std::io::BufReader::with_capacity(1 << 16, f)), dir)
        };
        Self::from_reader(path, src, default_dir, opts)
    }

    pub fn from_reader(
        path: &str,
        src: Box<dyn Read>,
        default_dir: Option<PathBuf>,
        opts: Options,
    ) -> Result<Ixf, String> {
        let mut reader = Reader::new(src);
        let first = match reader.next()? {
            Ok(r) => r,
            Err(End::Eof) => return Err("not a PC/IXF file: empty input".into()),
            Err(End::Broken(m)) => return Err(format!("not a PC/IXF file: {m}")),
        };
        if first.rtype != b'H' {
            return Err(format!(
                "not a PC/IXF file: the first record has type {:?}, not H",
                first.rtype as char
            ));
        }
        let mut f = Fields::new(&first.body);
        let id = f.take(3).map(|b| String::from_utf8_lossy(b).into_owned());
        if id.as_deref() != Some("IXF") {
            return Err(format!(
                "not a PC/IXF file: format identifier {:?}, not \"IXF\"",
                id.unwrap_or_default()
            ));
        }
        let header = Header {
            id: "IXF".into(),
            version: text_field(f.take(4)).unwrap_or_default(),
            product: text_field(f.take(12)).unwrap_or_default(),
            date: text_field(f.take(8)).unwrap_or_default(),
            time: text_field(f.take(6)).unwrap_or_default(),
            heading_count: num_field(f.take(5)),
            sbcp: num_field(f.take(5)).map(|v| v as u32),
            dbcp: num_field(f.take(5)).map(|v| v as u32),
            extra: {
                let _fil1 = f.take(2);
                f.rest().to_vec()
            },
        };
        let mut warnings = Vec::new();
        if header.version != "0002" {
            warnings.push(format!(
                "format version {:?}: only 0002 is documented; read with the 0002 layout",
                header.version
            ));
        }
        let (meta_encoding, meta_encoding_source) = match &opts.encoding {
            Some(name) => (
                Some(encoding::from_name(name).ok_or_else(|| format!("unknown encoding {name}"))?),
                "--encoding",
            ),
            None => {
                match encoding::for_character(header.sbcp.unwrap_or(0), header.dbcp.unwrap_or(0)) {
                    Ok(Some(e)) => (Some(e), "header"),
                    Ok(None) => (None, "none"),
                    Err(e) => {
                        warnings.push(format!(
                        "{e} in the header: names are decoded as UTF-8 where valid (raw bytes kept as rawName); give --encoding"
                    ));
                        (None, "none")
                    }
                }
            }
        };
        let resource_dir = opts.resource_dir.clone().or(default_dir);
        let resolver = Resolver::new(resource_dir, opts.max_lob_size);
        let mut ixf = Ixf {
            path: path.to_string(),
            reader,
            pending: None,
            header,
            table: TableDesc {
                name: String::new(),
                name_raw: Vec::new(),
                qualifier: None,
                source: None,
                data_convention: None,
                data_format: None,
                machine_format: None,
                location: None,
                column_count: None,
                description: None,
                primary_key_name: None,
                extra: Vec::new(),
            },
            columns: Vec::new(),
            app_records: Vec::new(),
            record_types_seen: vec![('H', 1)],
            stats: Stats::default(),
            warnings,
            meta_encoding,
            meta_encoding_source,
            max_drid: 1,
            resolver,
            opts,
        };
        let mut have_table = false;
        let mut app_before_data = 0usize;
        loop {
            let rec = match ixf.reader.next()? {
                Ok(r) => r,
                Err(End::Eof) => break,
                Err(End::Broken(m)) => {
                    ixf.stats.broken = Some(m);
                    break;
                }
            };
            ixf.seen(rec.rtype);
            match rec.rtype {
                b'T' if !have_table => {
                    ixf.parse_table(&rec);
                    have_table = true;
                }
                b'C' if have_table => {
                    let c = ixf.parse_column(&rec);
                    ixf.columns.push(c);
                }
                b'A' => {
                    app_before_data += 1;
                    ixf.app_record(&rec);
                }
                b'D' => {
                    ixf.pending = Some(rec);
                    break;
                }
                t => {
                    ixf.stats.other_records += 1;
                    ixf.warnings.push(format!(
                        "unexpected {:?} record at offset {} (before the data): skipped",
                        t as char, rec.offset
                    ));
                }
            }
        }
        if !have_table {
            return Err("not a usable PC/IXF file: no table (T) record".into());
        }
        ixf.check_schema(app_before_data);
        Ok(ixf)
    }

    fn seen(&mut self, t: u8) {
        let c = if t.is_ascii_graphic() { t as char } else { '?' };
        match self.record_types_seen.iter_mut().find(|(k, _)| *k == c) {
            Some((_, n)) => *n += 1,
            None => self.record_types_seen.push((c, 1)),
        }
    }

    fn parse_table(&mut self, rec: &Record) {
        let mut f = Fields::new(&rec.body);
        let naml = num_field(f.take(3)).unwrap_or(0) as usize;
        let name_area = f.take(256).unwrap_or_default();
        let name_raw = name_area[..naml.min(name_area.len())].to_vec();
        let qull = num_field(f.take(3)).unwrap_or(0) as usize;
        let qual_area = f.take(256);
        let name = self.decode_meta(&name_raw);
        let qualifier = qual_area.map(|q| self.decode_meta(&q[..qull.min(q.len())]));
        let source = text_field(f.take(12));
        let data_convention = text_field(f.take(1));
        let data_format = text_field(f.take(1));
        let machine_format = text_field(f.take(5));
        let location = text_field(f.take(1));
        let column_count = num_field(f.take(5));
        let _fil1 = f.take(2);
        let description = f
            .take(30)
            .map(|d| self.decode_meta(d))
            .filter(|s| !s.is_empty());
        let primary_key_name = f
            .take(257)
            .map(|d| self.decode_meta(d))
            .filter(|s| !s.is_empty());
        // IXFTDSPC/IXFTISPC/IXFTLSPC: reserved; kept only when not blank.
        let rest = f.rest();
        let extra = if trim_raw(rest).is_empty() {
            Vec::new()
        } else {
            rest.to_vec()
        };
        if column_count.is_none() {
            self.warnings.push(format!(
                "table record at offset {} is too short ({} bytes): table metadata incomplete",
                rec.offset, rec.length
            ));
        }
        if let Some(m) = &machine_format
            && m != "PC"
        {
            self.warnings.push(format!(
                "machine format {m:?} (IXFTMFRM), not \"PC\": binary values are decoded in the PC format anyway"
            ));
        }
        if data_convention.as_deref().is_some_and(|d| d != "C") {
            self.warnings.push(format!(
                "data convention {:?} (IXFTDATA), not \"C\"",
                data_convention.as_deref().unwrap_or_default()
            ));
        }
        self.table = TableDesc {
            name,
            name_raw,
            qualifier: qualifier.filter(|q| !q.is_empty()),
            source,
            data_convention,
            data_format,
            machine_format,
            location,
            column_count,
            description,
            primary_key_name,
            extra,
        };
    }

    fn parse_column(&mut self, rec: &Record) -> Column {
        let mut f = Fields::new(&rec.body);
        let naml = num_field(f.take(3)).unwrap_or(0) as usize;
        let name_area = f.take(256).unwrap_or_default();
        let name_raw = name_area[..naml.min(name_area.len())].to_vec();
        let name = self.decode_meta(&name_raw);
        let nullable = char_field(f.take(1));
        let has_default = char_field(f.take(1));
        let selected = char_field(f.take(1));
        let key_position = num_field(f.take(2));
        let class = char_field(f.take(1));
        let type_raw = f
            .take(3)
            .map(|b| String::from_utf8_lossy(b).into_owned())
            .unwrap_or_default();
        let type_code = parse_decimal(type_raw.as_bytes()).and_then(|v| u16::try_from(v).ok());
        let kind = type_code.map_or(Kind::Unknown, Kind::from_code);
        let sbcp = num_field(f.take(5)).map(|v| v as u32);
        let dbcp = num_field(f.take(5)).map(|v| v as u32);
        let length_raw = f
            .take(5)
            .map(|b| String::from_utf8_lossy(b).into_owned())
            .unwrap_or_default();
        let drid = num_field(f.take(3));
        let position = num_field(f.take(6));
        let description = f
            .take(30)
            .map(|d| self.decode_meta(d))
            .filter(|s| !s.is_empty());
        let lob_length = num_field(f.take(20));
        let udtl = num_field(f.take(3)).unwrap_or(0) as usize;
        let udt_name = f
            .take(256)
            .map(|u| self.decode_meta(&u[..udtl.min(u.len())]))
            .filter(|s| !s.is_empty());
        let defl = num_field(f.take(3));
        let default_value = f.take(254).and_then(|d| {
            defl.map(|l| {
                let raw = &d[..(l as usize).min(d.len())];
                let (s, _) = match &self.meta_encoding {
                    Some(e) => e.decode(raw),
                    None => (String::from_utf8_lossy(raw).into_owned(), false),
                };
                s
            })
        });
        let reference = char_field(f.take(1));
        let dimensions = num_field(f.take(2));
        let rest = f.rest();
        let (dimension_sizes, extra) = match dimensions {
            Some(n) if n > 0 => (text_field(Some(rest)), Vec::new()),
            _ if trim_raw(rest).is_empty() => (None, Vec::new()),
            _ => (None, rest.to_vec()),
        };
        let char_enc = match &self.opts.encoding {
            Some(name) if !(sbcp.unwrap_or(0) == 0 && dbcp.unwrap_or(0) == 0) => {
                encoding::from_name(name)
                    .map(Some)
                    .ok_or_else(|| format!("unknown encoding {name}"))
            }
            _ => encoding::for_character(sbcp.unwrap_or(0), dbcp.unwrap_or(0)),
        };
        let graphic_enc = match &self.opts.graphic_encoding {
            Some(name) => {
                encoding::from_name(name).ok_or_else(|| format!("unknown encoding {name}"))
            }
            None => encoding::for_graphic(dbcp.unwrap_or(0)),
        };
        if position.is_none() {
            self.warnings.push(format!(
                "column record at offset {} is too short or malformed ({} bytes): its data cannot be located",
                rec.offset, rec.length
            ));
        }
        Column {
            offset: rec.offset,
            name,
            name_raw,
            nullable,
            has_default,
            selected,
            key_position,
            class,
            type_raw,
            type_code,
            kind,
            sbcp,
            dbcp,
            length_raw,
            drid,
            position,
            description,
            lob_length,
            udt_name,
            default_value,
            reference,
            dimensions,
            dimension_sizes,
            extra,
            char_enc,
            graphic_enc,
            float: FloatState::default(),
            invalid: 0,
            first_invalid: None,
        }
    }

    fn app_record(&mut self, rec: &Record) {
        self.stats.a_records += 1;
        if self.app_records.len() < MAX_STORED_APP_RECORDS {
            let enc = self.meta_encoding.clone();
            self.app_records
                .push(application::parse(rec, enc.as_ref(), &mut self.warnings));
        }
    }

    fn check_schema(&mut self, app_before_data: usize) {
        let n = self.columns.len();
        if let Some(cc) = self.table.column_count
            && cc as usize != n
        {
            self.warnings.push(format!(
                "the table record declares {cc} columns (IXFTCCNT), {n} column records were read"
            ));
        }
        if let Some(h) = self.header.heading_count {
            let base = 2 + n;
            if h as usize != base && h as usize != base + app_before_data {
                self.warnings.push(format!(
                    "the header declares {h} heading records (IXFHHCNT), {base} H/T/C records were read"
                ));
            }
        }
        let mut max = 1usize;
        let mut problems = Vec::new();
        for c in &self.columns {
            let d = c.drid.unwrap_or(0);
            if d == 0 || d > 999 {
                problems.push(format!(
                    "column {}: invalid D record identifier {:?}",
                    c.name, c.drid
                ));
            } else {
                max = max.max(d as usize);
            }
            if c.position.unwrap_or(0) == 0 {
                problems.push(format!("column {}: invalid position (IXFCPOSN)", c.name));
            }
            if c.kind == Kind::Unknown {
                problems.push(format!(
                    "column {}: unsupported data type {:?}; values are exported as raw bytes",
                    c.name,
                    c.type_raw.trim()
                ));
            }
            if c.kind == Kind::DecFloat {
                problems.push(format!(
                    "column {}: DECFLOAT is decoded as IEEE 754 DPD (little-endian), not yet verified against a real Db2 export; spot-check values",
                    c.name
                ));
            }
            if c.kind.is_character() && !c.is_bit_data() {
                if let Err(e) = &c.char_enc {
                    problems.push(format!(
                        "column {}: {e}; values are kept as raw bytes (give --encoding)",
                        c.name
                    ));
                }
            }
            if c.kind.is_graphic() {
                if let Err(e) = &c.graphic_enc {
                    problems.push(format!(
                        "column {}: {e}; values are kept as raw bytes (give --graphic-encoding)",
                        c.name
                    ));
                }
            }
            if c.selected == Some('N') {
                problems.push(format!("column {}: not selected (IXFCSLCT = N)", c.name));
            }
        }
        // Column areas in the same D record must not overlap.
        for d in 1..=max {
            let mut spans: Vec<(u64, u64, &str)> = self
                .columns
                .iter()
                .filter(|c| c.drid == Some(d as u64))
                .filter_map(|c| {
                    let start = c.position?;
                    let w = c.fixed_width()? + if c.is_nullable() { 2 } else { 0 };
                    Some((start, start + w, c.name.as_str()))
                })
                .collect();
            spans.sort();
            for w in spans.windows(2) {
                if w[1].0 < w[0].1 {
                    problems.push(format!(
                        "columns {} and {} overlap in D record {d}",
                        w[0].2, w[1].2
                    ));
                }
            }
            if !self.columns.iter().any(|c| c.drid == Some(d as u64)) {
                problems.push(format!("no column is stored in D record {d}"));
            }
        }
        self.max_drid = max;
        self.warnings.extend(problems);
    }

    pub fn name(&self) -> String {
        if self.table.name.is_empty() {
            Path::new(&self.path)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "table".into())
        } else {
            self.table.name.clone()
        }
    }

    pub fn primary_key(&self) -> Vec<String> {
        let mut k: Vec<(u64, &str)> = self
            .columns
            .iter()
            .filter_map(|c| {
                c.key_position
                    .filter(|&p| p > 0)
                    .map(|p| (p, c.name.as_str()))
            })
            .collect();
        k.sort();
        k.into_iter().map(|(_, n)| n.to_string()).collect()
    }

    /// True when the output is known to be incomplete or lossy.
    pub fn incomplete(&self) -> bool {
        let s = &self.stats;
        s.broken.is_some()
            || s.incomplete_rows > 0
            || s.orphan_records > 0
            || s.invalid_values > 0
            || s.unsupported_values > 0
            || s.lob_errors > 0
            || s.xml_errors > 0
    }

    fn next_record(&mut self) -> Result<Result<Record, End>, String> {
        if let Some(r) = self.pending.take() {
            return Ok(Ok(r));
        }
        let r = self.reader.next()?;
        if let Ok(rec) = &r {
            self.seen(rec.rtype);
        }
        Ok(r)
    }

    /// Streams the logical rows. `f` may stop early by returning
    /// `Ok(false)`; the rest of the file is then still read (counted, not
    /// decoded) so that statistics are complete, unless `drain` is false.
    pub fn for_each_row(
        &mut self,
        drain: bool,
        mut f: impl FnMut(&mut Ixf, Row) -> Result<bool, String>,
    ) -> Result<(), String> {
        if self.stats.walked {
            return Err("the file has already been read".into());
        }
        let max = self.max_drid;
        let mut parts: Vec<Option<Record>> = (0..max).map(|_| None).collect();
        let mut last: usize = 0; // last stored identifier in the current row
        let mut decoding = true;
        loop {
            let rec = match self.next_record()? {
                Ok(r) => r,
                Err(End::Eof) => break,
                Err(End::Broken(m)) => {
                    self.stats.broken = Some(m);
                    break;
                }
            };
            match rec.rtype {
                b'D' => {
                    self.stats.d_records += 1;
                    if rec.body.len().saturating_sub(7) > MAX_D_DATA {
                        self.stats.oversize_records += 1;
                    }
                    let rid = if rec.body.len() >= 7 {
                        parse_decimal(&rec.body[..3]).unwrap_or(0) as usize
                    } else {
                        0
                    };
                    if rid == 0 || rid > max {
                        self.stats.orphan_records += 1;
                        self.note_orphan(&rec, rid, "invalid record identifier");
                        continue;
                    }
                    if rid == 1 {
                        if last > 0 {
                            self.emit(&mut parts, &mut decoding, &mut f)?;
                        }
                        parts[0] = Some(rec);
                        last = 1;
                    } else if last == 0 || rid <= last {
                        // A continuation record without its row's first
                        // record, or out of order.
                        if last > 0 {
                            self.emit(&mut parts, &mut decoding, &mut f)?;
                            last = 0;
                        }
                        self.stats.orphan_records += 1;
                        self.note_orphan(&rec, rid, "continuation record without a row start");
                        continue;
                    } else {
                        parts[rid - 1] = Some(rec);
                        last = rid;
                    }
                    if last == max {
                        self.emit(&mut parts, &mut decoding, &mut f)?;
                        last = 0;
                    }
                    if !decoding && !drain {
                        break;
                    }
                }
                b'A' => {
                    self.app_record(&rec);
                }
                t => {
                    self.stats.other_records += 1;
                    if self.stats.other_records <= 20 {
                        self.warnings.push(format!(
                            "unexpected {:?} record at offset {}: skipped",
                            t as char, rec.offset
                        ));
                    }
                }
            }
        }
        if last > 0 {
            self.emit(&mut parts, &mut decoding, &mut f)?;
        }
        self.stats.walked = true;
        self.stats.bytes = self.reader.offset();
        self.finish_warnings();
        Ok(())
    }

    fn note_orphan(&mut self, rec: &Record, rid: usize, why: &str) {
        if self.stats.orphan_records <= 20 {
            self.warnings.push(format!(
                "D record at offset {} (identifier {rid}): {why}; skipped",
                rec.offset
            ));
        }
    }

    fn emit(
        &mut self,
        parts: &mut [Option<Record>],
        decoding: &mut bool,
        f: &mut impl FnMut(&mut Ixf, Row) -> Result<bool, String>,
    ) -> Result<(), String> {
        self.stats.rows += 1;
        let recno = self.stats.rows;
        let complete = parts.iter().all(Option::is_some);
        if !complete {
            self.stats.incomplete_rows += 1;
            if self.stats.incomplete_rows <= 20 {
                let missing: Vec<String> = parts
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.is_none())
                    .map(|(i, _)| (i + 1).to_string())
                    .collect();
                self.warnings.push(format!(
                    "row {recno}: D record(s) {} missing; their columns are exported as invalid",
                    missing.join(", ")
                ));
            }
        }
        let offset = parts.iter().flatten().map(|r| r.offset).next().unwrap_or(0);
        if *decoding {
            let mut values = Vec::with_capacity(self.columns.len());
            for i in 0..self.columns.len() {
                let d = self.columns[i].drid.unwrap_or(0) as usize;
                let v = match d
                    .checked_sub(1)
                    .and_then(|k| parts.get(k))
                    .and_then(|p| p.as_ref())
                {
                    Some(rec) => {
                        let data = rec.body.get(7..).unwrap_or_default();
                        self.decode(i, data, recno)
                    }
                    None => invalid(format!("D record {d} of this row is missing"), &[]),
                };
                self.count(i, &v, recno);
                values.push(v);
            }
            let row = Row {
                recno,
                offset,
                complete,
                values,
            };
            if !f(self, row)? {
                *decoding = false;
            }
        }
        for p in parts.iter_mut() {
            *p = None;
        }
        Ok(())
    }

    fn count(&mut self, i: usize, v: &Value, recno: usize) {
        match v {
            Value::Null => self.stats.nulls += 1,
            Value::Invalid { reason, .. } => {
                self.stats.invalid_values += 1;
                let c = &mut self.columns[i];
                c.invalid += 1;
                if c.first_invalid.is_none() {
                    c.first_invalid = Some((recno, reason.clone()));
                }
            }
            Value::Unsupported { .. } => self.stats.unsupported_values += 1,
            _ => {}
        }
    }

    /// Decodes column `i` from the data area `data` of its D record.
    fn decode(&mut self, i: usize, data: &[u8], recno: usize) -> Value {
        let c = &self.columns[i];
        let Some(posn) = c.position.filter(|&p| p > 0) else {
            return invalid("column position unknown", &[]);
        };
        let (kind, len, ps, nullable) = (c.kind, c.length(), c.precision_scale(), c.is_nullable());
        let (length_raw, type_raw) = (c.length_raw.clone(), c.type_raw.trim().to_string());
        let mut pos = (posn - 1) as usize;
        let get = |pos: usize, n: usize| -> Option<&[u8]> { data.get(pos..pos.checked_add(n)?) };
        if nullable {
            match get(pos, 2) {
                Some([0xFF, 0xFF]) => return Value::Null,
                Some([0x00, 0x00]) => pos += 2,
                Some(b) => return invalid("invalid null indicator", b),
                None => return invalid("null indicator beyond the end of the D record", &[]),
            }
        }
        let beyond = || {
            invalid(
                "value extends beyond the end of the D record",
                &data[pos.min(data.len())..],
            )
        };
        let trim = self.opts.trim;
        match kind {
            Kind::SmallInt | Kind::Integer | Kind::BigInt => {
                let n = match kind {
                    Kind::SmallInt => 2,
                    Kind::Integer => 4,
                    _ => 8,
                };
                get(pos, n).map_or_else(beyond, value::int_le)
            }
            Kind::Decimal => match ps {
                Some((p, s)) if p > 0 && s <= p => get(pos, p as usize / 2 + 1)
                    .map_or_else(beyond, |b| value::packed_decimal(b, p, s)),
                _ => invalid(format!("invalid DECIMAL length {:?}", length_raw), &[]),
            },
            Kind::Float => match len {
                Some(n @ (4 | 8)) => match get(pos, n as usize) {
                    Some(b) => {
                        let b = b.to_vec();
                        self.float_value(i, &b, recno)
                    }
                    None => beyond(),
                },
                _ => invalid(format!("invalid FLOAT length {:?}", length_raw), &[]),
            },
            Kind::DecFloat => match len {
                Some(n @ (8 | 16)) => get(pos, n as usize).map_or_else(beyond, value::dec_float),
                _ => invalid(format!("invalid DECFLOAT length {:?}", length_raw), &[]),
            },
            Kind::Date | Kind::Time | Kind::Timestamp => {
                let (n, t) = match kind {
                    Kind::Date => (10, Temporal::Date),
                    Kind::Time => (8, Temporal::Time),
                    _ => (len.unwrap_or(26) as usize, Temporal::Timestamp),
                };
                get(pos, n).map_or_else(beyond, |b| value::temporal(b, t))
            }
            Kind::Char | Kind::Binary => match len {
                Some(n) => match get(pos, n as usize) {
                    Some(b) => self.char_value(i, b, kind == Kind::Char && trim),
                    None => beyond(),
                },
                None => invalid(format!("invalid length {:?}", length_raw), &[]),
            },
            Kind::Graphic => match len {
                Some(n) => match get(pos, n as usize * 2) {
                    Some(b) => self.graphic_value(i, b, trim),
                    None => beyond(),
                },
                None => invalid(format!("invalid length {:?}", length_raw), &[]),
            },
            Kind::VarChar
            | Kind::LongVarChar
            | Kind::VarBinary
            | Kind::VarGraphic
            | Kind::LongVarGraphic => {
                let Some(lb) = get(pos, 2) else {
                    return beyond();
                };
                let n = u16::from_le_bytes([lb[0], lb[1]]) as usize;
                if let Some(max) =
                    len.filter(|_| kind != Kind::LongVarChar && kind != Kind::LongVarGraphic)
                    && n as u64 > max
                {
                    return invalid(format!("length {n} exceeds the declared maximum {max}"), lb);
                }
                let graphic = kind.is_graphic();
                let bytes = if graphic { n * 2 } else { n };
                match get(pos + 2, bytes) {
                    Some(b) if graphic => self.graphic_value(i, b, false),
                    Some(b) => self.char_value(i, b, false),
                    None => beyond(),
                }
            }
            Kind::Blob | Kind::Clob | Kind::DbClob => {
                let Some(lb) = get(pos, 4) else {
                    return beyond();
                };
                let n = i32::from_le_bytes([lb[0], lb[1], lb[2], lb[3]]);
                if n < 0 {
                    return invalid("negative LOB length", lb);
                }
                let bytes = if kind == Kind::DbClob {
                    n as usize * 2
                } else {
                    n as usize
                };
                self.stats.lob_inline += 1;
                match get(pos + 4, bytes) {
                    Some(b) if kind == Kind::Blob => Value::Binary {
                        bytes: b.to_vec(),
                        lob: true,
                    },
                    Some(b) if kind == Kind::DbClob => self.graphic_value(i, b, false),
                    Some(b) => self.char_value(i, b, false),
                    None => beyond(),
                }
            }
            Kind::BlobLocation | Kind::ClobLocation | Kind::DbClobLocation | Kind::Xml => {
                let Some(lb) = get(pos, 2) else {
                    return beyond();
                };
                let n = u16::from_le_bytes([lb[0], lb[1]]) as usize;
                let Some(b) = get(pos + 2, n) else {
                    return beyond();
                };
                let s = String::from_utf8_lossy(b).into_owned();
                if kind == Kind::Xml {
                    self.xml_value(&s, b)
                } else {
                    self.lls_value(i, &s, b)
                }
            }
            Kind::Unknown => {
                let n = len.map_or(0, |n| n as usize);
                let raw = get(pos, n).unwrap_or(&data[pos.min(data.len())..]);
                Value::Unsupported {
                    code: type_raw,
                    raw: hex(raw),
                }
            }
        }
    }

    fn char_value(&self, i: usize, b: &[u8], trim: bool) -> Value {
        let c = &self.columns[i];
        if c.kind == Kind::Binary || c.kind == Kind::VarBinary {
            return Value::Binary {
                bytes: b.to_vec(),
                lob: false,
            };
        }
        match &c.char_enc {
            Ok(Some(e)) => value::text(b, e, trim),
            Ok(None) => Value::Binary {
                bytes: b.to_vec(),
                lob: c.kind.is_lob(),
            },
            Err(e) => invalid(e.clone(), b),
        }
    }

    fn graphic_value(&self, i: usize, b: &[u8], trim: bool) -> Value {
        match &self.columns[i].graphic_enc {
            Ok(e) => value::text(b, e, trim),
            Err(e) => invalid(e.clone(), b),
        }
    }

    fn float_value(&mut self, i: usize, b: &[u8], recno: usize) -> Value {
        let order = self.opts.float_order;
        let st = &mut self.columns[i].float;
        let little = match (order, st.little) {
            (FloatOrder::Little, _) => true,
            (FloatOrder::Big, _) => false,
            (FloatOrder::Auto, Some(l)) => l,
            (FloatOrder::Auto, None) => {
                let (bad_le, bad_be) = (value::implausible(b, true), value::implausible(b, false));
                match (bad_le, bad_be) {
                    (false, true) => {
                        st.little = Some(true);
                        true
                    }
                    (true, false) => {
                        st.little = Some(false);
                        false
                    }
                    _ => {
                        // Only values whose two readings differ can have
                        // been misread.
                        if b.iter().ne(b.iter().rev()) {
                            st.undecided += 1;
                        }
                        true
                    }
                }
            }
        };
        if value::implausible(b, little) && !value::implausible(b, !little) {
            st.suspicious += 1;
            st.first_suspicious_row.get_or_insert(recno);
        }
        value::float(b, little)
    }

    fn lls_value(&mut self, i: usize, s: &str, raw: &[u8]) -> Value {
        self.stats.lob_references += 1;
        let lls = match lob::parse_lls(s) {
            Ok(l) => l,
            Err(e) => {
                self.stats.lob_errors += 1;
                return invalid(e, raw);
            }
        };
        if lls.length == -1 {
            return Value::Null;
        }
        if !self.opts.resolve {
            return Value::Reference(lls.json(None));
        }
        let kind = self.columns[i].kind;
        let len = Some(lls.length as u64);
        if kind == Kind::BlobLocation {
            // Content is read (or copied) by the writer, according to
            // --blobs; here only the range is checked.
            return match self.resolver.check(&lls.file, lls.offset, len) {
                Ok(_) => {
                    self.stats.lob_resolved += 1;
                    Value::Reference(lls.json(None))
                }
                Err(e) => {
                    self.stats.lob_errors += 1;
                    Value::Reference(lls.json(Some(&e)))
                }
            };
        }
        match self.resolver.read(&lls.file, lls.offset, len) {
            Ok(bytes) => {
                self.stats.lob_resolved += 1;
                if kind == Kind::DbClobLocation {
                    self.graphic_value(i, &bytes, false)
                } else {
                    self.char_value(i, &bytes, false)
                }
            }
            Err(e) => {
                self.stats.lob_errors += 1;
                Value::Reference(lls.json(Some(&e)))
            }
        }
    }

    fn xml_value(&mut self, s: &str, raw: &[u8]) -> Value {
        self.stats.xml_references += 1;
        let xds = match lob::parse_xds(s) {
            Ok(x) => x,
            Err(e) => {
                self.stats.xml_errors += 1;
                return invalid(e, raw);
            }
        };
        if !self.opts.resolve {
            return Value::Reference(xds.json(None));
        }
        match self
            .resolver
            .read(&xds.file, xds.offset.unwrap_or(0), xds.length)
        {
            Ok(bytes) => {
                self.stats.xml_resolved += 1;
                let b = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
                match std::str::from_utf8(b) {
                    Ok(t) => Value::Text(t.to_string()),
                    Err(_) => Value::Binary { bytes, lob: true },
                }
            }
            Err(e) => {
                self.stats.xml_errors += 1;
                Value::Reference(xds.json(Some(&e)))
            }
        }
    }

    fn finish_warnings(&mut self) {
        let s = &self.stats;
        let mut w = Vec::new();
        if let Some(b) = &s.broken {
            w.push(format!(
                "OUTPUT IS INCOMPLETE: reading stopped: {b} (after {} complete row(s))",
                s.rows - s.incomplete_rows
            ));
        }
        if s.oversize_records > 0 {
            w.push(format!(
                "{} D record(s) have a data area larger than the documented maximum of {MAX_D_DATA} bytes",
                s.oversize_records
            ));
        }
        if s.orphan_records > 20 {
            w.push(format!(
                "{} D records were skipped in all",
                s.orphan_records
            ));
        }
        if s.incomplete_rows > 20 {
            w.push(format!("{} rows are incomplete in all", s.incomplete_rows));
        }
        if s.lob_errors > 0 {
            w.push(format!(
                "{} LOB reference(s) could not be resolved (exported as references with a \"problem\")",
                s.lob_errors
            ));
        }
        if s.xml_errors > 0 {
            w.push(format!(
                "{} XML reference(s) could not be resolved (exported as references with a \"problem\")",
                s.xml_errors
            ));
        }
        if s.unsupported_values > 0 {
            w.push(format!(
                "{} value(s) of unsupported types were exported as raw bytes",
                s.unsupported_values
            ));
        }
        for c in &self.columns {
            if let Some((row, reason)) = &c.first_invalid {
                w.push(format!(
                    "column {}: {} value(s) could not be decoded (first: row {row}, {reason})",
                    c.name, c.invalid
                ));
            }
            if c.kind == Kind::Float {
                let st = &c.float;
                if st.suspicious > 0 {
                    w.push(format!(
                        "column {}: {} FLOAT value(s) (first: row {}) look implausible in {} byte order but plausible in the other; check --float-order",
                        c.name,
                        st.suspicious,
                        st.first_suspicious_row.unwrap_or(0),
                        match (self.opts.float_order, st.little) {
                            (FloatOrder::Big, _) | (FloatOrder::Auto, Some(false)) => "big-endian",
                            _ => "little-endian",
                        }
                    ));
                }
                if self.opts.float_order == FloatOrder::Auto
                    && st.little == Some(false)
                    && st.undecided > 0
                {
                    w.push(format!(
                        "column {}: byte order detected as big-endian after {} value(s) were read as little-endian; re-run with --float-order big",
                        c.name, st.undecided
                    ));
                }
            }
        }
        self.warnings.extend(w);
    }

    /// The byte order used (or detected) for a FLOAT column.
    pub fn float_order_of(&self, c: &Column) -> Option<&'static str> {
        if c.kind != Kind::Float {
            return None;
        }
        Some(match (self.opts.float_order, c.float.little) {
            (FloatOrder::Little, _) => "little-endian",
            (FloatOrder::Big, _) => "big-endian",
            (FloatOrder::Auto, Some(true)) => "little-endian (detected)",
            (FloatOrder::Auto, Some(false)) => "big-endian (detected)",
            (FloatOrder::Auto, None) => "little-endian (undecided)",
        })
    }
}

/// Removes trailing blanks and NULs from a fixed-width area.
pub fn trim_raw(b: &[u8]) -> &[u8] {
    let end = b
        .iter()
        .rposition(|&c| c != b' ' && c != 0)
        .map_or(0, |p| p + 1);
    &b[..end]
}
