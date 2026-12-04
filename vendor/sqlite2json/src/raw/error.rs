//! Structured errors of the raw parser, with page and offset context.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    InvalidHeader,
    UnexpectedEof,
    InvalidPageReference,
    InvalidBtreePage,
    InvalidVarint,
    InvalidRecord,
    InvalidSerialType,
    InvalidOverflowChain,
    InvalidFreelist,
    InvalidWal,
    CyclicStructure,
    LimitExceeded,
    Io,
}

impl ErrorKind {
    pub fn name(self) -> &'static str {
        match self {
            ErrorKind::InvalidHeader => "InvalidHeader",
            ErrorKind::UnexpectedEof => "UnexpectedEof",
            ErrorKind::InvalidPageReference => "InvalidPageReference",
            ErrorKind::InvalidBtreePage => "InvalidBtreePage",
            ErrorKind::InvalidVarint => "InvalidVarint",
            ErrorKind::InvalidRecord => "InvalidRecord",
            ErrorKind::InvalidSerialType => "InvalidSerialType",
            ErrorKind::InvalidOverflowChain => "InvalidOverflowChain",
            ErrorKind::InvalidFreelist => "InvalidFreelist",
            ErrorKind::InvalidWal => "InvalidWal",
            ErrorKind::CyclicStructure => "CyclicStructure",
            ErrorKind::LimitExceeded => "LimitExceeded",
            ErrorKind::Io => "Io",
        }
    }
}

#[derive(Clone, Debug)]
pub struct RawError {
    pub kind: ErrorKind,
    pub page: Option<u32>,
    pub offset: Option<usize>,
    pub msg: String,
}

impl RawError {
    pub fn new(kind: ErrorKind, msg: impl Into<String>) -> RawError {
        RawError {
            kind,
            page: None,
            offset: None,
            msg: msg.into(),
        }
    }
    pub fn at(mut self, page: u32, offset: usize) -> RawError {
        self.page.get_or_insert(page);
        self.offset.get_or_insert(offset);
        self
    }
    pub fn page(mut self, page: u32) -> RawError {
        self.page.get_or_insert(page);
        self
    }
}

impl fmt::Display for RawError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.kind.name())?;
        match (self.page, self.offset) {
            (Some(p), Some(o)) => write!(f, " (page {p}, offset {o})")?,
            (Some(p), None) => write!(f, " (page {p})")?,
            _ => {}
        }
        write!(f, ": {}", self.msg)
    }
}

impl From<RawError> for String {
    fn from(e: RawError) -> String {
        e.to_string()
    }
}

pub type Result<T> = std::result::Result<T, RawError>;
