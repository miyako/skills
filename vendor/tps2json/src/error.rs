//! Error and diagnostic types.

use serde_json::{Value as J, json};
use std::fmt;

/// What went wrong, as a stable machine-readable code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Io,
    InvalidSignature,
    Encrypted,
    WrongPassword,
    InvalidPage,
    InvalidPageReference,
    InvalidCompression,
    InvalidRecord,
    InvalidTableDefinition,
    InvalidMemo,
    ResourceLimitExceeded,
    TreeOrder,
    Usage,
}

impl Kind {
    pub fn code(self) -> &'static str {
        match self {
            Kind::Io => "io",
            Kind::InvalidSignature => "invalid-signature",
            Kind::Encrypted => "encrypted",
            Kind::WrongPassword => "wrong-password",
            Kind::InvalidPage => "invalid-page",
            Kind::InvalidPageReference => "invalid-page-reference",
            Kind::InvalidCompression => "invalid-compression",
            Kind::InvalidRecord => "invalid-record",
            Kind::InvalidTableDefinition => "invalid-table-definition",
            Kind::InvalidMemo => "invalid-memo",
            Kind::ResourceLimitExceeded => "resource-limit-exceeded",
            Kind::TreeOrder => "tree-order",
            Kind::Usage => "usage",
        }
    }
}

#[derive(Debug)]
pub struct TpsError {
    pub kind: Kind,
    pub msg: String,
}

impl TpsError {
    pub fn new(kind: Kind, msg: impl Into<String>) -> Self {
        TpsError {
            kind,
            msg: msg.into(),
        }
    }
}

impl fmt::Display for TpsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.msg)
    }
}

impl std::error::Error for TpsError {}

impl From<std::io::Error> for TpsError {
    fn from(e: std::io::Error) -> Self {
        TpsError::new(Kind::Io, e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, TpsError>;

pub fn err<T>(kind: Kind, msg: impl Into<String>) -> Result<T> {
    Err(TpsError::new(kind, msg))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info,
    Warning,
    Error,
}

/// A finding about the file that does not stop reading it.
#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: &'static str,
    pub message: String,
    pub page: Option<u32>,
    pub table: Option<String>,
    pub record: Option<u32>,
}

impl Diagnostic {
    pub fn new(severity: Severity, code: &'static str, message: impl Into<String>) -> Self {
        Diagnostic {
            severity,
            code,
            message: message.into(),
            page: None,
            table: None,
            record: None,
        }
    }
    pub fn page(mut self, p: u32) -> Self {
        self.page = Some(p);
        self
    }
    pub fn table(mut self, t: &str) -> Self {
        self.table = Some(t.to_string());
        self
    }
    pub fn record(mut self, r: u32) -> Self {
        self.record = Some(r);
        self
    }

    pub fn to_json(&self) -> J {
        let mut m = serde_json::Map::new();
        m.insert(
            "severity".into(),
            json!(match self.severity {
                Severity::Info => "info",
                Severity::Warning => "warning",
                Severity::Error => "error",
            }),
        );
        m.insert("code".into(), json!(self.code));
        m.insert("message".into(), json!(self.message));
        if let Some(p) = self.page {
            m.insert("page".into(), json!(p));
        }
        if let Some(t) = &self.table {
            m.insert("table".into(), json!(t));
        }
        if let Some(r) = self.record {
            m.insert("record".into(), json!(r));
        }
        J::Object(m)
    }

    /// One line for stderr.
    pub fn line(&self) -> String {
        let mut s = self.message.clone();
        if let Some(t) = &self.table {
            s = format!("table {t}: {s}");
        }
        if let Some(r) = self.record {
            s.push_str(&format!(" (record {r})"));
        }
        if let Some(p) = self.page {
            s.push_str(&format!(" (page {p})"));
        }
        s
    }
}
