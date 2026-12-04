//! A tokenizer and a small parser for the statements stored in
//! sqlite_schema: CREATE TABLE, CREATE INDEX and CREATE VIRTUAL TABLE.
//!
//! This is not an SQL engine. It follows SQLite's tokenizer rules (quoted
//! identifiers in "", [], ``; string literals; comments; blob literals) and
//! the grammar of column definitions, column and table constraints and
//! table options, and skips expressions (CHECK, DEFAULT (...), generated
//! columns, partial-index WHERE clauses) by balancing parentheses. The
//! original text of types, defaults and expressions is kept verbatim.
//! The raw backend needs it to map record fields to columns; the engine
//! backend reads the same facts from PRAGMAs instead.

use crate::model::{Column, ForeignKey, Generated, IndexColumn};

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    /// Bare word (identifier or keyword).
    Word(String),
    /// "x", [x] or `x`, dequoted.
    Quoted(String),
    /// 'x', dequoted.
    Str(String),
    Number,
    Blob,
    Punct(char),
}

#[derive(Clone, Debug)]
pub struct Token {
    pub tok: Tok,
    pub start: usize,
    pub end: usize,
}

pub fn tokenize(sql: &str) -> Result<Vec<Token>, String> {
    let b = sql.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let c = b[i];
        let start = i;
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if c == b'-' && b.get(i + 1) == Some(&b'-') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if c == b'/' && b.get(i + 1) == Some(&b'*') {
            i += 2;
            while i < b.len() && !(b[i] == b'*' && b.get(i + 1) == Some(&b'/')) {
                i += 1;
            }
            i = (i + 2).min(b.len());
            continue;
        }
        let tok = match c {
            b'\'' | b'"' | b'`' => {
                let (s, end) = quoted(sql, i, c)?;
                i = end;
                if c == b'\'' {
                    Tok::Str(s)
                } else {
                    Tok::Quoted(s)
                }
            }
            b'[' => {
                let close = sql[i + 1..]
                    .find(']')
                    .ok_or_else(|| format!("unterminated [identifier at {i}"))?;
                let s = sql[i + 1..i + 1 + close].to_string();
                i += close + 2;
                Tok::Quoted(s)
            }
            b'x' | b'X' if b.get(i + 1) == Some(&b'\'') => {
                let (_, end) = quoted(sql, i + 1, b'\'')?;
                i = end;
                Tok::Blob
            }
            b'0'..=b'9' => {
                i = number_end(b, i);
                Tok::Number
            }
            b'.' if b.get(i + 1).is_some_and(|d| d.is_ascii_digit()) => {
                i = number_end(b, i);
                Tok::Number
            }
            _ if c == b'_' || c.is_ascii_alphabetic() || c >= 0x80 => {
                while i < b.len()
                    && (b[i] == b'_'
                        || b[i] == b'$'
                        || b[i].is_ascii_alphanumeric()
                        || b[i] >= 0x80)
                {
                    i += 1;
                }
                Tok::Word(sql[start..i].to_string())
            }
            _ => {
                // Multi-byte UTF-8 is handled above (>= 0x80); this is ASCII.
                i += 1;
                Tok::Punct(c as char)
            }
        };
        out.push(Token { tok, start, end: i });
    }
    Ok(out)
}

fn quoted(sql: &str, i: usize, q: u8) -> Result<(String, usize), String> {
    let b = sql.as_bytes();
    let mut j = i + 1;
    let mut s = Vec::new();
    loop {
        match b.get(j) {
            None => return Err(format!("unterminated quoted text at {i}")),
            Some(&c) if c == q => {
                if b.get(j + 1) == Some(&q) {
                    s.push(q);
                    j += 2;
                } else {
                    return Ok((String::from_utf8_lossy(&s).into_owned(), j + 1));
                }
            }
            Some(&c) => {
                s.push(c);
                j += 1;
            }
        }
    }
}

fn number_end(b: &[u8], mut i: usize) -> usize {
    if b[i] == b'0' && matches!(b.get(i + 1), Some(b'x' | b'X')) {
        i += 2;
        while i < b.len() && (b[i].is_ascii_hexdigit() || b[i] == b'_') {
            i += 1;
        }
        return i;
    }
    while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.' || b[i] == b'_') {
        i += 1;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        if j < b.len() && b[j].is_ascii_digit() {
            i = j;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        }
    }
    i
}

/// A cursor over tokens with keyword helpers.
struct P<'a> {
    sql: &'a str,
    t: &'a [Token],
    i: usize,
}

impl<'a> P<'a> {
    fn peek(&self) -> Option<&'a Tok> {
        self.t.get(self.i).map(|t| &t.tok)
    }
    fn peek_at(&self, k: usize) -> Option<&'a Tok> {
        self.t.get(self.i + k).map(|t| &t.tok)
    }
    fn is_kw(&self, kw: &str) -> bool {
        matches!(self.peek(), Some(Tok::Word(w)) if w.eq_ignore_ascii_case(kw))
    }
    fn is_kw_at(&self, k: usize, kw: &str) -> bool {
        matches!(self.peek_at(k), Some(Tok::Word(w)) if w.eq_ignore_ascii_case(kw))
    }
    fn eat_kw(&mut self, kw: &str) -> bool {
        if self.is_kw(kw) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn expect_kw(&mut self, kw: &str) -> Result<(), String> {
        if self.eat_kw(kw) {
            Ok(())
        } else {
            Err(format!("expected {kw} {}", self.here()))
        }
    }
    fn is_punct(&self, c: char) -> bool {
        self.peek() == Some(&Tok::Punct(c))
    }
    fn eat_punct(&mut self, c: char) -> bool {
        if self.is_punct(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn expect_punct(&mut self, c: char) -> Result<(), String> {
        if self.eat_punct(c) {
            Ok(())
        } else {
            Err(format!("expected '{c}' {}", self.here()))
        }
    }
    fn here(&self) -> String {
        match self.t.get(self.i) {
            Some(t) => format!("at offset {} ({:?})", t.start, &self.sql[t.start..t.end]),
            None => "at end of statement".into(),
        }
    }
    fn at_end(&self) -> bool {
        self.i >= self.t.len()
    }
    /// An identifier: bare word, quoted identifier or string literal (which
    /// SQLite accepts as a name for compatibility).
    fn name(&mut self) -> Result<String, String> {
        match self.peek() {
            Some(Tok::Word(w)) | Some(Tok::Quoted(w)) | Some(Tok::Str(w)) => {
                self.i += 1;
                Ok(w.clone())
            }
            _ => Err(format!("expected a name {}", self.here())),
        }
    }
    /// `name` or `schema.name`; returns the last part.
    fn qualified_name(&mut self) -> Result<String, String> {
        let mut n = self.name()?;
        if self.eat_punct('.') {
            n = self.name()?;
        }
        Ok(n)
    }
    /// Skips a balanced parenthesised group starting at '('; returns the
    /// text inside the parentheses.
    fn group(&mut self) -> Result<&'a str, String> {
        let open = self.t.get(self.i).ok_or("expected '('")?;
        if open.tok != Tok::Punct('(') {
            return Err(format!("expected '(' {}", self.here()));
        }
        let mut depth = 0;
        while let Some(t) = self.t.get(self.i) {
            self.i += 1;
            match t.tok {
                Tok::Punct('(') => depth += 1,
                Tok::Punct(')') => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(self.sql[open.end..t.start].trim());
                    }
                }
                _ => {}
            }
        }
        Err("unbalanced parentheses".into())
    }
    /// Source text from token `a` to token `b` (exclusive).
    fn span(&self, a: usize, b: usize) -> &'a str {
        if a >= b {
            return "";
        }
        &self.sql[self.t[a].start..self.t[b - 1].end]
    }
    fn skip_conflict_clause(&mut self) {
        if self.is_kw("ON") && self.is_kw_at(1, "CONFLICT") {
            self.i += 3;
        }
    }
}

const COLUMN_CONSTRAINT_START: &[&str] = &[
    "CONSTRAINT",
    "PRIMARY",
    "NOT",
    "NULL",
    "UNIQUE",
    "CHECK",
    "DEFAULT",
    "COLLATE",
    "REFERENCES",
    "GENERATED",
    "AS",
];

const TABLE_CONSTRAINT_START: &[&str] = &["CONSTRAINT", "PRIMARY", "UNIQUE", "CHECK", "FOREIGN"];

/// A key constraint in declaration order, for naming automatic indexes.
#[derive(Clone, Debug)]
pub struct KeyConstraint {
    pub primary: bool,
    pub columns: Vec<IndexColumn>,
}

#[derive(Clone, Debug, Default)]
pub struct ParsedTable {
    pub name: String,
    pub columns: Vec<Column>,
    pub without_rowid: bool,
    pub strict: bool,
    pub autoincrement: bool,
    /// Column index of the INTEGER PRIMARY KEY rowid alias (rowid tables).
    pub rowid_alias: Option<usize>,
    pub foreign_keys: Vec<ForeignKey>,
    /// UNIQUE and PRIMARY KEY constraints in declaration order.
    pub keys: Vec<KeyConstraint>,
}

impl ParsedTable {
    /// Columns of the automatic indexes, in the order SQLite numbers them
    /// (`sqlite_autoindex_<table>_<n>`): every UNIQUE constraint and the
    /// PRIMARY KEY unless it is the rowid alias, skipping a constraint
    /// whose columns repeat an earlier one. The first item tells whether
    /// the index belongs to the PRIMARY KEY.
    pub fn auto_indexes(&self) -> Vec<(bool, Vec<IndexColumn>)> {
        let mut out: Vec<(bool, Vec<IndexColumn>)> = Vec::new();
        for k in &self.keys {
            if k.primary && self.rowid_alias.is_some() {
                continue;
            }
            let same = |a: &[IndexColumn], b: &[IndexColumn]| {
                a.len() == b.len()
                    && a.iter().zip(b).all(|(x, y)| {
                        eq_opt(&x.name, &y.name) && eq_opt(&x.collation, &y.collation)
                    })
            };
            if out.iter().any(|(_, c)| same(c, &k.columns)) {
                continue;
            }
            out.push((k.primary, k.columns.clone()));
        }
        out
    }
}

fn eq_opt(a: &Option<String>, b: &Option<String>) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => x.eq_ignore_ascii_case(y),
        (None, None) => true,
        _ => false,
    }
}

pub fn parse_create_table(sql: &str) -> Result<ParsedTable, String> {
    let toks = tokenize(sql)?;
    let mut p = P {
        sql,
        t: &toks,
        i: 0,
    };
    p.expect_kw("CREATE")?;
    if !p.eat_kw("TEMP") {
        p.eat_kw("TEMPORARY");
    }
    p.expect_kw("TABLE")?;
    if p.is_kw("IF") {
        p.i += 1;
        p.expect_kw("NOT")?;
        p.expect_kw("EXISTS")?;
    }
    let mut t = ParsedTable {
        name: p.qualified_name()?,
        ..Default::default()
    };
    if p.is_kw("AS") {
        return Err("CREATE TABLE ... AS SELECT has no column list".into());
    }
    p.expect_punct('(')?;
    let mut pk_desc_on_column = false;
    let mut pk_from_column: Option<usize> = None;
    let mut in_constraints = false;
    loop {
        if !in_constraints && TABLE_CONSTRAINT_START.iter().any(|k| p.is_kw(k)) {
            // A column cannot be named by one of these bare keywords, except
            // "CONSTRAINT"-less names like `primary` would need quoting.
            in_constraints = true;
        }
        if in_constraints {
            table_constraint(&mut p, &mut t)?;
        } else {
            let (col, desc) = column_def(&mut p, &mut t)?;
            if desc.is_some() {
                pk_from_column = Some(t.columns.len());
                pk_desc_on_column = desc == Some(true);
            }
            t.columns.push(col);
        }
        if p.eat_punct(',') {
            continue;
        }
        p.expect_punct(')')?;
        break;
    }
    // Table options.
    while !p.at_end() {
        if p.eat_kw("WITHOUT") {
            p.expect_kw("ROWID")?;
            t.without_rowid = true;
        } else if p.eat_kw("STRICT") {
            t.strict = true;
        } else if p.eat_punct(',') || p.eat_punct(';') {
        } else {
            return Err(format!(
                "unexpected text after the column list {}",
                p.here()
            ));
        }
    }
    // Primary key positions from table constraints.
    let pk_cols: Vec<String> = t
        .keys
        .iter()
        .find(|k| k.primary)
        .map(|k| k.columns.iter().filter_map(|c| c.name.clone()).collect())
        .unwrap_or_default();
    for (n, name) in pk_cols.iter().enumerate() {
        if let Some(c) = t
            .columns
            .iter_mut()
            .find(|c| c.name.eq_ignore_ascii_case(name))
            && c.pk == 0
        {
            c.pk = n as u32 + 1;
        }
    }
    // WITHOUT ROWID primary key columns are implicitly NOT NULL.
    if t.without_rowid {
        for c in t.columns.iter_mut().filter(|c| c.pk > 0) {
            c.not_null = true;
        }
    }
    // Rowid alias: a single-column PRIMARY KEY of type exactly "INTEGER",
    // except the column-constraint form with DESC (a documented quirk).
    if !t.without_rowid {
        let pks: Vec<usize> = (0..t.columns.len())
            .filter(|&i| t.columns[i].pk > 0)
            .collect();
        if pks.len() == 1 {
            let c = &t.columns[pks[0]];
            let integer = c
                .declared_type
                .as_deref()
                .is_some_and(|ty| ty.eq_ignore_ascii_case("INTEGER"));
            let quirk = pk_from_column == Some(pks[0]) && pk_desc_on_column;
            if integer && !quirk {
                t.rowid_alias = Some(pks[0]);
            }
        }
    }
    Ok(t)
}

/// Parses one column definition. The second value is Some(desc) when the
/// column carries a PRIMARY KEY constraint.
fn column_def(p: &mut P, t: &mut ParsedTable) -> Result<(Column, Option<bool>), String> {
    let mut col = Column {
        name: p.name()?,
        ..Default::default()
    };
    // Type: words up to a constraint keyword, then an optional (n[, m]).
    let type_start = p.i;
    while let Some(Tok::Word(w)) = p.peek() {
        if COLUMN_CONSTRAINT_START
            .iter()
            .any(|k| w.eq_ignore_ascii_case(k))
        {
            break;
        }
        p.i += 1;
    }
    if p.i > type_start && p.is_punct('(') {
        p.group()?;
    }
    if p.i > type_start {
        col.declared_type = Some(p.span(type_start, p.i).to_string());
    }
    let mut pk: Option<bool> = None;
    loop {
        if p.at_end() || p.is_punct(',') || p.is_punct(')') {
            break;
        }
        if p.eat_kw("CONSTRAINT") {
            p.name()?;
        } else if p.eat_kw("PRIMARY") {
            p.expect_kw("KEY")?;
            let desc = if p.eat_kw("DESC") {
                true
            } else {
                p.eat_kw("ASC");
                false
            };
            p.skip_conflict_clause();
            if p.eat_kw("AUTOINCREMENT") {
                t.autoincrement = true;
            }
            col.pk = 1;
            pk = Some(desc);
            t.keys.push(KeyConstraint {
                primary: true,
                columns: vec![IndexColumn {
                    name: Some(col.name.clone()),
                    collation: col.collation.clone(),
                    desc,
                    ..Default::default()
                }],
            });
        } else if p.eat_kw("NOT") {
            p.expect_kw("NULL")?;
            col.not_null = true;
            p.skip_conflict_clause();
        } else if p.eat_kw("NULL") {
            p.skip_conflict_clause();
        } else if p.eat_kw("UNIQUE") {
            p.skip_conflict_clause();
            t.keys.push(KeyConstraint {
                primary: false,
                columns: vec![IndexColumn {
                    name: Some(col.name.clone()),
                    collation: col.collation.clone(),
                    ..Default::default()
                }],
            });
        } else if p.eat_kw("CHECK") {
            p.group()?;
        } else if p.eat_kw("DEFAULT") {
            col.default = Some(default_value(p)?);
        } else if p.eat_kw("COLLATE") {
            let c = p.name()?;
            // A COLLATE after UNIQUE/PRIMARY KEY on the same column applies
            // to their index too.
            for k in t.keys.iter_mut() {
                if k.columns.len() == 1 && k.columns[0].name.as_deref() == Some(col.name.as_str()) {
                    k.columns[0].collation = Some(c.clone());
                }
            }
            col.collation = Some(c);
        } else if p.is_kw("REFERENCES") {
            let mut fk = fk_clause(p)?;
            fk.from = vec![col.name.clone()];
            if fk.to.is_empty() {
                fk.to = vec![None];
            }
            t.foreign_keys.push(fk);
        } else if p.eat_kw("GENERATED") {
            p.expect_kw("ALWAYS")?;
            p.expect_kw("AS")?;
            col.generated = Some(generated(p)?);
        } else if p.eat_kw("AS") {
            col.generated = Some(generated(p)?);
        } else {
            return Err(format!(
                "unexpected token in the definition of column {} {}",
                col.name,
                p.here()
            ));
        }
    }
    Ok((col, pk))
}

fn generated(p: &mut P) -> Result<Generated, String> {
    p.group()?;
    if p.eat_kw("STORED") {
        Ok(Generated::Stored)
    } else {
        p.eat_kw("VIRTUAL");
        Ok(Generated::Virtual)
    }
}

/// DEFAULT value text as SQLite's table_info reports it.
fn default_value(p: &mut P) -> Result<String, String> {
    let start = p.i;
    if p.is_punct('(') {
        // table_info reports the expression without its parentheses.
        return Ok(p.group()?.to_string());
    }
    if p.is_punct('+') || p.is_punct('-') {
        p.i += 1;
    }
    match p.peek() {
        Some(Tok::Word(_)) | Some(Tok::Number) | Some(Tok::Str(_)) | Some(Tok::Blob)
        | Some(Tok::Quoted(_)) => {
            p.i += 1;
        }
        _ => return Err(format!("expected a DEFAULT value {}", p.here())),
    }
    Ok(p.span(start, p.i).to_string())
}

fn name_list(p: &mut P) -> Result<Vec<String>, String> {
    p.expect_punct('(')?;
    let mut v = vec![p.name()?];
    while p.eat_punct(',') {
        v.push(p.name()?);
    }
    p.expect_punct(')')?;
    Ok(v)
}

fn fk_clause(p: &mut P) -> Result<ForeignKey, String> {
    p.expect_kw("REFERENCES")?;
    let mut fk = ForeignKey {
        table: p.name()?,
        on_update: "NO ACTION".into(),
        on_delete: "NO ACTION".into(),
        match_: "NONE".into(),
        ..Default::default()
    };
    if p.is_punct('(') {
        fk.to = name_list(p)?.into_iter().map(Some).collect();
    }
    loop {
        if p.is_kw("ON") && !p.is_kw_at(1, "CONFLICT") {
            p.i += 1;
            let upd = if p.eat_kw("UPDATE") {
                true
            } else {
                p.expect_kw("DELETE")?;
                false
            };
            let action = if p.eat_kw("SET") {
                if p.eat_kw("NULL") {
                    "SET NULL"
                } else {
                    p.expect_kw("DEFAULT")?;
                    "SET DEFAULT"
                }
            } else if p.eat_kw("CASCADE") {
                "CASCADE"
            } else if p.eat_kw("RESTRICT") {
                "RESTRICT"
            } else {
                p.expect_kw("NO")?;
                p.expect_kw("ACTION")?;
                "NO ACTION"
            };
            if upd {
                fk.on_update = action.into();
            } else {
                fk.on_delete = action.into();
            }
        } else if p.eat_kw("MATCH") {
            fk.match_ = p.name()?.to_ascii_uppercase();
        } else if p.is_kw("NOT") && p.is_kw_at(1, "DEFERRABLE") {
            p.i += 2;
        } else if p.eat_kw("DEFERRABLE") {
        } else if p.eat_kw("INITIALLY") {
            if !p.eat_kw("DEFERRED") {
                p.expect_kw("IMMEDIATE")?;
            }
        } else {
            break;
        }
    }
    Ok(fk)
}

/// indexed-column list: `( expr [COLLATE name] [ASC|DESC], ... )`.
fn indexed_columns(p: &mut P) -> Result<Vec<IndexColumn>, String> {
    p.expect_punct('(')?;
    let mut out = Vec::new();
    loop {
        let start = p.i;
        let mut depth = 0;
        // The expression runs to COLLATE/ASC/DESC/','/')' at depth 0.
        while let Some(tok) = p.peek() {
            match tok {
                Tok::Punct('(') => depth += 1,
                Tok::Punct(')') if depth == 0 => break,
                Tok::Punct(')') => depth -= 1,
                Tok::Punct(',') if depth == 0 => break,
                Tok::Word(w)
                    if depth == 0
                        && ["COLLATE", "ASC", "DESC"]
                            .iter()
                            .any(|k| w.eq_ignore_ascii_case(k)) =>
                {
                    break;
                }
                _ => {}
            }
            p.i += 1;
        }
        if p.i == start {
            return Err(format!("expected an indexed column {}", p.here()));
        }
        let mut ic = IndexColumn::default();
        if p.i == start + 1 {
            match &p.t[start].tok {
                Tok::Word(w) | Tok::Quoted(w) | Tok::Str(w) => ic.name = Some(w.clone()),
                _ => ic.expression = Some(p.span(start, p.i).to_string()),
            }
        } else {
            ic.expression = Some(p.span(start, p.i).to_string());
        }
        if p.eat_kw("COLLATE") {
            ic.collation = Some(p.name()?);
        }
        if p.eat_kw("DESC") {
            ic.desc = true;
        } else {
            p.eat_kw("ASC");
        }
        out.push(ic);
        if !p.eat_punct(',') {
            break;
        }
    }
    p.expect_punct(')')?;
    Ok(out)
}

fn table_constraint(p: &mut P, t: &mut ParsedTable) -> Result<(), String> {
    if p.eat_kw("CONSTRAINT") {
        p.name()?;
    }
    if p.eat_kw("PRIMARY") {
        p.expect_kw("KEY")?;
        let mut cols = indexed_columns(p)?;
        for c in cols.iter_mut() {
            if c.collation.is_none()
                && let Some(n) = &c.name
                && let Some(col) = t.columns.iter().find(|x| x.name.eq_ignore_ascii_case(n))
            {
                c.collation = col.collation.clone();
            }
        }
        p.skip_conflict_clause();
        if p.eat_kw("AUTOINCREMENT") {
            t.autoincrement = true;
        }
        t.keys.push(KeyConstraint {
            primary: true,
            columns: cols,
        });
    } else if p.eat_kw("UNIQUE") {
        let mut cols = indexed_columns(p)?;
        for c in cols.iter_mut() {
            if c.collation.is_none()
                && let Some(n) = &c.name
                && let Some(col) = t.columns.iter().find(|x| x.name.eq_ignore_ascii_case(n))
            {
                c.collation = col.collation.clone();
            }
        }
        p.skip_conflict_clause();
        t.keys.push(KeyConstraint {
            primary: false,
            columns: cols,
        });
    } else if p.eat_kw("CHECK") {
        p.group()?;
    } else if p.eat_kw("FOREIGN") {
        p.expect_kw("KEY")?;
        let from = name_list(p)?;
        let mut fk = fk_clause(p)?;
        if fk.to.is_empty() {
            fk.to = vec![None; from.len()];
        }
        fk.from = from;
        t.foreign_keys.push(fk);
    } else {
        return Err(format!("expected a table constraint {}", p.here()));
    }
    Ok(())
}

#[derive(Clone, Debug, Default)]
pub struct ParsedIndex {
    pub name: String,
    pub table: String,
    pub unique: bool,
    pub columns: Vec<IndexColumn>,
    pub partial: bool,
}

pub fn parse_create_index(sql: &str) -> Result<ParsedIndex, String> {
    let toks = tokenize(sql)?;
    let mut p = P {
        sql,
        t: &toks,
        i: 0,
    };
    p.expect_kw("CREATE")?;
    let unique = p.eat_kw("UNIQUE");
    p.expect_kw("INDEX")?;
    if p.is_kw("IF") {
        p.i += 1;
        p.expect_kw("NOT")?;
        p.expect_kw("EXISTS")?;
    }
    let name = p.qualified_name()?;
    p.expect_kw("ON")?;
    let table = p.name()?;
    let columns = indexed_columns(&mut p)?;
    let partial = p.eat_kw("WHERE");
    Ok(ParsedIndex {
        name,
        table,
        unique,
        columns,
        partial,
    })
}

/// `CREATE VIRTUAL TABLE name USING module(args)`: (module, args).
pub fn parse_create_virtual(sql: &str) -> Result<(String, Vec<String>), String> {
    let toks = tokenize(sql)?;
    let mut p = P {
        sql,
        t: &toks,
        i: 0,
    };
    p.expect_kw("CREATE")?;
    p.expect_kw("VIRTUAL")?;
    p.expect_kw("TABLE")?;
    if p.is_kw("IF") {
        p.i += 3;
    }
    p.qualified_name()?;
    p.expect_kw("USING")?;
    let module = p.name()?;
    let mut args = Vec::new();
    if p.is_punct('(') {
        p.i += 1;
        let mut depth = 0;
        let mut start = p.i;
        while let Some(t) = p.peek() {
            match t {
                Tok::Punct('(') => depth += 1,
                Tok::Punct(')') if depth == 0 => {
                    if p.i > start {
                        args.push(p.span(start, p.i).to_string());
                    }
                    break;
                }
                Tok::Punct(')') => depth -= 1,
                Tok::Punct(',') if depth == 0 => {
                    args.push(p.span(start, p.i).to_string());
                    start = p.i + 1;
                }
                _ => {}
            }
            p.i += 1;
        }
    }
    Ok((module, args))
}

/// Column names of FTS3/4/5 and R*Tree virtual tables from their module
/// arguments (options such as `tokenize=...` are skipped).
pub fn virtual_columns(module: &str, args: &[String]) -> Option<Vec<String>> {
    let m = module.to_ascii_lowercase();
    if !matches!(m.as_str(), "fts3" | "fts4" | "fts5" | "rtree" | "rtree_i32") {
        return None;
    }
    let mut cols = Vec::new();
    for a in args {
        if a.contains('=') {
            continue;
        }
        let toks = tokenize(a).ok()?;
        match toks.first().map(|t| &t.tok) {
            Some(Tok::Word(w)) | Some(Tok::Quoted(w)) | Some(Tok::Str(w)) => cols.push(w.clone()),
            _ => {}
        }
    }
    Some(cols)
}

/// A DEFAULT text as a value, when it is a literal: what a record that
/// predates `ALTER TABLE ADD COLUMN` holds for the missing field.
pub fn default_literal(text: &str) -> Option<crate::model::Value> {
    use crate::model::Value;
    let t = text.trim();
    let t = t
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .map(str::trim)
        .unwrap_or(t);
    if t.eq_ignore_ascii_case("NULL") {
        return Some(Value::Null);
    }
    if t.eq_ignore_ascii_case("TRUE") {
        return Some(Value::Integer(1));
    }
    if t.eq_ignore_ascii_case("FALSE") {
        return Some(Value::Integer(0));
    }
    if let Some(s) = t.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
        return Some(Value::Text(s.replace("''", "'")));
    }
    if let Some(h) = t
        .strip_prefix("x'")
        .or_else(|| t.strip_prefix("X'"))
        .and_then(|s| s.strip_suffix('\''))
    {
        return crate::text::unhex(h).map(Value::Blob);
    }
    let (neg, num) = match t.as_bytes().first() {
        Some(b'-') => (true, t[1..].trim()),
        Some(b'+') => (false, t[1..].trim()),
        _ => (false, t),
    };
    if let Some(h) = num.strip_prefix("0x").or_else(|| num.strip_prefix("0X")) {
        let v = u64::from_str_radix(h, 16).ok()? as i64;
        return Some(Value::Integer(if neg { v.wrapping_neg() } else { v }));
    }
    if !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) {
        let s = if neg {
            format!("-{num}")
        } else {
            num.to_string()
        };
        return Some(match s.parse::<i64>() {
            Ok(v) => Value::Integer(v),
            Err(_) => Value::Real(s.parse::<f64>().ok()?),
        });
    }
    let f: f64 = num.parse().ok()?;
    if !num.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(Value::Real(if neg { -f } else { f }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens() {
        let t =
            tokenize("CREATE TABLE \"a\"\"b\"([c d] `e`, 'x''y', X'00ff', 1.5e3 -- c\n/* x */)")
                .unwrap();
        let kinds: Vec<&Tok> = t.iter().map(|t| &t.tok).collect();
        assert_eq!(kinds[2], &Tok::Quoted("a\"b".into()));
        assert_eq!(kinds[4], &Tok::Quoted("c d".into()));
        assert_eq!(kinds[5], &Tok::Quoted("e".into()));
        assert_eq!(kinds[7], &Tok::Str("x'y".into()));
        assert_eq!(kinds[9], &Tok::Blob);
        assert_eq!(kinds[11], &Tok::Number);
        assert_eq!(kinds[12], &Tok::Punct(')'));
    }

    #[test]
    fn table() {
        let t = parse_create_table(
            "CREATE TABLE IF NOT EXISTS main.t (\n  id INTEGER PRIMARY KEY AUTOINCREMENT,\n  \
             name VARCHAR ( 20 ) NOT NULL COLLATE NOCASE DEFAULT 'x',\n  \
             price NUMERIC(10, 2) DEFAULT -1.5 CHECK (price > 0),\n  \
             g INT GENERATED ALWAYS AS (price * 2) STORED,\n  \
             v AS (lower(name)),\n  \
             cust INT REFERENCES customers(id) ON DELETE CASCADE,\n  \
             plain,\n  \
             UNIQUE (name, price),\n  \
             FOREIGN KEY (plain) REFERENCES other\n) STRICT",
        )
        .unwrap();
        assert_eq!(t.name, "t");
        assert!(t.strict && !t.without_rowid && t.autoincrement);
        assert_eq!(t.rowid_alias, Some(0));
        let c = &t.columns;
        assert_eq!(c.len(), 7);
        assert_eq!(c[1].declared_type.as_deref(), Some("VARCHAR ( 20 )"));
        assert!(c[1].not_null);
        assert_eq!(c[1].collation.as_deref(), Some("NOCASE"));
        assert_eq!(c[1].default.as_deref(), Some("'x'"));
        assert_eq!(c[2].default.as_deref(), Some("-1.5"));
        assert_eq!(c[3].generated, Some(Generated::Stored));
        assert_eq!(c[4].generated, Some(Generated::Virtual));
        assert_eq!(c[4].declared_type, None);
        assert_eq!(c[6].declared_type, None);
        assert_eq!(t.foreign_keys.len(), 2);
        assert_eq!(t.foreign_keys[0].on_delete, "CASCADE");
        assert_eq!(t.foreign_keys[1].to, vec![None]);
        let auto = t.auto_indexes();
        assert_eq!(auto.len(), 1);
        assert_eq!(auto[0].1[0].collation.as_deref(), Some("NOCASE"));
    }

    #[test]
    fn rowid_alias_quirks() {
        let t = parse_create_table("CREATE TABLE t(x INTEGER PRIMARY KEY DESC, y)").unwrap();
        assert_eq!(t.rowid_alias, None);
        let t = parse_create_table("CREATE TABLE t(x INTEGER, y, PRIMARY KEY(x DESC))").unwrap();
        assert_eq!(t.rowid_alias, Some(0));
        let t = parse_create_table("CREATE TABLE t(x INT PRIMARY KEY, y)").unwrap();
        assert_eq!(t.rowid_alias, None);
        let t =
            parse_create_table("CREATE TABLE t(x INTEGER PRIMARY KEY, y) WITHOUT ROWID").unwrap();
        assert_eq!(t.rowid_alias, None);
        assert!(t.without_rowid);
        let t = parse_create_table("CREATE TABLE t(a, b, PRIMARY KEY(b, a))").unwrap();
        assert_eq!(t.columns[0].pk, 2);
        assert_eq!(t.columns[1].pk, 1);
    }

    #[test]
    fn index() {
        let i = parse_create_index(
            "CREATE UNIQUE INDEX IF NOT EXISTS ix ON t (a COLLATE NOCASE DESC, lower(b), \"c\") WHERE a > 0",
        )
        .unwrap();
        assert!(i.unique && i.partial);
        assert_eq!(i.table, "t");
        assert_eq!(i.columns[0].name.as_deref(), Some("a"));
        assert!(i.columns[0].desc);
        assert_eq!(i.columns[1].expression.as_deref(), Some("lower(b)"));
        assert_eq!(i.columns[2].name.as_deref(), Some("c"));
    }

    #[test]
    fn virtual_table() {
        let (m, a) = parse_create_virtual(
            "CREATE VIRTUAL TABLE docs USING fts5(title, body UNINDEXED, tokenize = 'porter')",
        )
        .unwrap();
        assert_eq!(m, "fts5");
        assert_eq!(virtual_columns(&m, &a).unwrap(), vec!["title", "body"]);
    }

    #[test]
    fn defaults() {
        use crate::model::Value;
        assert_eq!(default_literal("'a''b'"), Some(Value::Text("a'b".into())));
        assert_eq!(default_literal("-5"), Some(Value::Integer(-5)));
        assert_eq!(default_literal("1.5"), Some(Value::Real(1.5)));
        assert_eq!(default_literal("(7)"), Some(Value::Integer(7)));
        assert_eq!(default_literal("7"), Some(Value::Integer(7)));
        assert_eq!(default_literal("X'0aff'"), Some(Value::Blob(vec![10, 255])));
        assert_eq!(default_literal("NULL"), Some(Value::Null));
        assert_eq!(default_literal("CURRENT_TIMESTAMP"), None);
        assert_eq!(default_literal("(1+2)"), None);
    }
}
