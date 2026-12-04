//! The logical model shared by both backends: values, rows, tables,
//! columns, indexes, foreign keys, views and triggers.

/// One SQLite value, by storage class. Text that could not be decoded
/// under the chosen policy is kept as `Invalid` with its stored bytes.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
    Invalid { reason: String, raw: Vec<u8> },
}

impl Value {
    pub fn storage_class(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Integer(_) => "integer",
            Value::Real(_) => "real",
            Value::Text(_) | Value::Invalid { .. } => "text",
            Value::Blob(_) => "blob",
        }
    }
}

/// A row: values aligned with `Table::output_columns` of the backend that
/// produced it, and the rowid for rowid tables.
#[derive(Clone, Debug)]
pub struct Row {
    pub rowid: Option<i64>,
    pub values: Vec<Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Generated {
    Virtual,
    Stored,
}

#[derive(Clone, Debug, Default)]
pub struct Column {
    pub name: String,
    /// The declared type exactly as written (`VARCHAR(20)`), if any.
    pub declared_type: Option<String>,
    pub not_null: bool,
    /// The DEFAULT expression as written (`'abc'`, `0`, `CURRENT_TIMESTAMP`).
    pub default: Option<String>,
    /// 1-based position in the primary key, 0 when not part of it.
    pub pk: u32,
    pub collation: Option<String>,
    pub generated: Option<Generated>,
    /// Hidden column of a virtual table (not data).
    pub hidden: bool,
}

impl Column {
    /// Column affinity from the declared type (SQLite rules, section 3.1 of
    /// the datatype documentation).
    pub fn affinity(&self) -> &'static str {
        affinity(self.declared_type.as_deref().unwrap_or(""))
    }
}

pub fn affinity(t: &str) -> &'static str {
    let u = t.to_ascii_uppercase();
    if u.contains("INT") {
        "INTEGER"
    } else if u.contains("CHAR") || u.contains("CLOB") || u.contains("TEXT") {
        "TEXT"
    } else if u.contains("BLOB") || u.trim().is_empty() {
        "BLOB"
    } else if u.contains("REAL") || u.contains("FLOA") || u.contains("DOUB") {
        "REAL"
    } else {
        "NUMERIC"
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableKind {
    /// An ordinary table (rowid or WITHOUT ROWID).
    Table,
    /// `CREATE VIRTUAL TABLE ... USING module(...)`.
    Virtual,
    /// A shadow table storing a virtual table's content (FTS, R*Tree).
    Shadow,
    /// `sqlite_sequence`, `sqlite_stat1` ... maintained by SQLite itself.
    Internal,
}

impl TableKind {
    pub fn name(self) -> &'static str {
        match self {
            TableKind::Table => "table",
            TableKind::Virtual => "virtual",
            TableKind::Shadow => "shadow",
            TableKind::Internal => "internal",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct IndexColumn {
    /// Column name; None for an expression or the rowid.
    pub name: Option<String>,
    pub expression: Option<String>,
    pub desc: bool,
    pub collation: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Index {
    pub name: String,
    pub table: String,
    pub unique: bool,
    /// "c" CREATE INDEX, "u" UNIQUE constraint, "pk" PRIMARY KEY.
    pub origin: String,
    pub partial: bool,
    pub columns: Vec<IndexColumn>,
    pub root_page: Option<u32>,
    pub sql: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ForeignKey {
    pub table: String,
    pub from: Vec<String>,
    /// Parent columns; None where the clause names none (the parent's
    /// primary key is meant).
    pub to: Vec<Option<String>>,
    pub on_update: String,
    pub on_delete: String,
    pub match_: String,
}

#[derive(Clone, Debug)]
pub struct Table {
    pub name: String,
    pub kind: TableKind,
    pub root_page: Option<u32>,
    pub sql: Option<String>,
    pub columns: Vec<Column>,
    /// False when the column list could not be determined (unknown virtual
    /// table module, unparsable definition): rows then use c0, c1, ...
    pub columns_known: bool,
    pub without_rowid: bool,
    pub strict: bool,
    /// Index into `columns` of the INTEGER PRIMARY KEY (rowid alias).
    pub rowid_alias: Option<usize>,
    pub autoincrement: bool,
    /// Last value in sqlite_sequence (AUTOINCREMENT tables).
    pub sequence: Option<i64>,
    /// Virtual table module (fts5, rtree, ...).
    pub module: Option<String>,
    pub indexes: Vec<Index>,
    pub foreign_keys: Vec<ForeignKey>,
}

impl Table {
    pub fn new(name: &str, kind: TableKind) -> Table {
        Table {
            name: name.to_string(),
            kind,
            root_page: None,
            sql: None,
            columns: Vec::new(),
            columns_known: false,
            without_rowid: false,
            strict: false,
            rowid_alias: None,
            autoincrement: false,
            sequence: None,
            module: None,
            indexes: Vec::new(),
            foreign_keys: Vec::new(),
        }
    }

    pub fn has_rowid(&self) -> bool {
        !self.without_rowid && self.kind != TableKind::Virtual
    }

    /// Primary key column names, in key order.
    pub fn primary_key(&self) -> Vec<String> {
        let mut pk: Vec<&Column> = self.columns.iter().filter(|c| c.pk > 0).collect();
        pk.sort_by_key(|c| c.pk);
        pk.into_iter().map(|c| c.name.clone()).collect()
    }

    /// Indexes into `columns` of the values a backend exports: every
    /// column except hidden virtual-table columns, and except VIRTUAL
    /// generated columns when the backend cannot compute them.
    pub fn output_columns(&self, computes_virtual: bool) -> Vec<usize> {
        self.columns
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                !c.hidden && (computes_virtual || c.generated != Some(Generated::Virtual))
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn find_column(&self, name: &str) -> Option<usize> {
        self.columns
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(name))
    }
}

#[derive(Clone, Debug)]
pub struct View {
    pub name: String,
    pub sql: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Trigger {
    pub name: String,
    pub table: String,
    pub sql: Option<String>,
}

/// Everything sqlite_schema describes, in sqlite_schema order.
#[derive(Clone, Debug, Default)]
pub struct Schema {
    pub tables: Vec<Table>,
    pub views: Vec<View>,
    pub triggers: Vec<Trigger>,
    /// Original SQL of every object, in sqlite_schema order:
    /// (type, name, tbl_name, sql).
    pub objects: Vec<(String, String, String, Option<String>)>,
}

impl Schema {
    pub fn table(&self, name: &str) -> Option<&Table> {
        self.tables
            .iter()
            .find(|t| t.name.eq_ignore_ascii_case(name))
    }

    pub fn index_count(&self) -> usize {
        self.tables.iter().map(|t| t.indexes.len()).sum()
    }
}

/// Known virtual-table modules whose shadow tables are recognised by name.
pub fn shadow_suffixes(module: &str) -> &'static [&'static str] {
    match module.to_ascii_lowercase().as_str() {
        "fts3" | "fts4" => &["content", "segments", "segdir", "docsize", "stat"],
        "fts5" => &["data", "idx", "content", "docsize", "config"],
        "rtree" | "rtree_i32" | "geopoly" => &["node", "rowid", "parent"],
        _ => &[],
    }
}

/// Is `name` a shadow table of one of `vtabs` (name, module)?
pub fn is_shadow(name: &str, vtabs: &[(String, String)]) -> bool {
    let lower = name.to_ascii_lowercase();
    vtabs.iter().any(|(v, m)| {
        let prefix = format!("{}_", v.to_ascii_lowercase());
        lower
            .strip_prefix(&prefix)
            .is_some_and(|suffix| shadow_suffixes(m).contains(&suffix))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn affinities() {
        assert_eq!(affinity("INTEGER"), "INTEGER");
        assert_eq!(affinity("BIGINT"), "INTEGER");
        assert_eq!(affinity("VARCHAR(20)"), "TEXT");
        assert_eq!(affinity("CLOB"), "TEXT");
        assert_eq!(affinity("BLOB"), "BLOB");
        assert_eq!(affinity(""), "BLOB");
        assert_eq!(affinity("DOUBLE PRECISION"), "REAL");
        assert_eq!(affinity("DECIMAL(10,5)"), "NUMERIC");
        assert_eq!(affinity("BOOLEAN"), "NUMERIC");
        assert_eq!(affinity("DATETIME"), "NUMERIC");
        // "INT" wins over "CHAR" (rule order): CHARINT -> INTEGER
        assert_eq!(affinity("CHARINT"), "INTEGER");
        // "POINT" contains "INT"
        assert_eq!(affinity("FLOATING POINT"), "INTEGER");
    }

    #[test]
    fn shadows() {
        let v = vec![("docs".to_string(), "fts5".to_string())];
        assert!(is_shadow("docs_data", &v));
        assert!(is_shadow("DOCS_content", &v));
        assert!(!is_shadow("docs_other", &v));
        assert!(!is_shadow("docsdata", &v));
    }
}
