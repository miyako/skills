---
name: 4dsqlite
description: >
  Read SQLite 3 database files (.db, .sqlite, .sqlite3, .db3 and
  application files of any extension, with their -wal and -journal
  sidecars) with the sqlite2json CLI: header, schema (tables, columns,
  declared types and affinity, keys, indexes, foreign keys, views,
  triggers, original SQL), rows as JSON, NDJSON, CSV or SQL, BLOBs,
  per-column storage profiles for choosing 4D field types, read-only
  integrity checks, and an independent raw parser for damaged files. Use
  when porting an application built on SQLite (desktop, mobile, Electron,
  Python, PHP, embedded) to 4D, surveying an inherited project that ships
  SQLite files, or verifying that a port's schema and seeded data match
  the original.
---

# SQLite Databases (sqlite2json)

## Scope

This skill covers SQLite 3 database files found in or beside a 4D project
or a source application:

* database files of any extension: `.db`, `.sqlite`, `.sqlite3`, `.db3`,
  `.s3db`, `.sdb`, and application formats that are SQLite inside
  (`.anki2`, `.mbtiles`, `.gpkg`, browser and messaging profiles, iOS /
  Android app containers, Core Data stores)
* their sidecars: `-wal` (write-ahead log; committed transactions are
  included), `-shm` (reported by the reader; SQLite may use, create or
  update it with `--in-place`), `-journal` (rollback journal; a hot one is
  detected and, by default, not applied)

Files are recognised by their 16-byte header (`SQLite format 3\0`), never
by extension: a Paradox, dBase or Access `.db`/`.dbf` is reported as "not
SQLite" (use `4dparadox`, `4ddbf`, `4djetdb`). It does **not** cover 4D's
own data files (`.4DD`) or 4D artifacts. Encrypted databases (SQLCipher,
SEE) and SQLite 2 files are detected and refused. Database contents are
read-only; outputs are written separately, and `--in-place` may create or
update a `-shm` sidecar.

Application code (SQL strings, ORM models and migrations: Django,
SQLAlchemy, Core Data `.xcdatamodeld`, Room, Entity Framework, Prisma,
Laravel) is plain text: read it directly.

## Why

When the original database is available, it is authoritative. Do not
reconstruct the schema or sample data from screenshots, ORM classes or
guesswork: extract them, then verify the port against the extraction.
SQLite is dynamically typed: a column's declared type is only a hint
(its *affinity*), and any column may hold integers, reals, text, BLOBs or
NULL in any row. The schema alone does not tell you which 4D type fits;
`profile` reports what each column *actually* stores.

## Tool

`sqlite2json` is maintained in this repository (`vendor/sqlite2json`,
MIT), a Rust CLI with the SQLite engine compiled in (no system
`libsqlite3`) plus an independent parser of the file format. It is built
by the release workflow into self-contained
`sqlite2json-<platform>-<arch>.tar.xz` assets (macOS/Linux arm64+x64,
Windows x64). Provision it through `4dtools` (destination
`tools/4dsqlite/`; ARM64 Windows is not built):

```sh
tools/4dsqlite/sqlite2json --version    # sqlite2json 0.1.0
```

If `4dtools` reports no matching release asset for this machine, build
from source only with explicit user authorization and after the
[4dtools](../4dtools/SKILL.md) provenance and collision checks.
The historical commands below can overwrite a binary;
do not execute them as written. Use an isolated build and preserve existing
files.

```sh
cd vendor/sqlite2json   # in a clone of the skills repository
cargo build --release --locked
cp target/release/sqlite2json <project>/tools/4dsqlite/
```

Requires a Rust toolchain (1.85 or later) and a C compiler (the SQLite
amalgamation is compiled by the build).

The surveyed database usually belongs to the upstream author or the
client and may hold personal data. Establish permission before publication;
`.gitignore` does not untrack committed files. Inspect tracked paths and
obtain explicit approval before untracking. Attribute the original author
where appropriate without implying endorsement.
If the original application may be running, coordinate a consistent
snapshot using a supported procedure such as SQLite's online backup API,
or stop the application safely first. Copying a live database and its
`-wal` or `-journal` independently is not necessarily consistent. Preserve
the source and relevant sidecars and verify the resulting copy before use.
The [online backup API](https://www.sqlite.org/backup.html) replaces the
destination's contents; use a new destination, never an existing backup.

## Usage

Use a private scratch directory and follow
[safe data-reader exports](../4dtools/SKILL.md#safe-data-reader-exports).

```sh
SQ="$PROJECT_ROOT/tools/4dsqlite/sqlite2json"

# Header (page size, encoding, journal mode, user_version, application
# id), sidecars, how it was read, object counts, tables with row counts
"$SQ" info "$DB"
"$SQ" info "$DB" --no-count                    # skip row counts (large files)

# Schema: tables (columns, declared type, affinity, NOT NULL, DEFAULT,
# collation, primary key, rowid alias, AUTOINCREMENT and its sequence,
# WITHOUT ROWID, STRICT, generated columns), indexes, foreign keys,
# views, triggers, each with its original SQL
"$SQ" schema "$DB"
"$SQ" schema "$DB" --ddl sqlite                # the original CREATE statements

# What the columns really hold (storage classes, ranges, text lengths,
# date-like text, BLOB formats) -- read this before choosing 4D types
"$SQ" profile "$DB"
"$SQ" profile "$DB" -t orders --limit 100000   # one table, up to 100000 rows

# Row order is not guaranteed; do not assume a representative sample
"$SQ" export "$DB" -t customer                 # JSON array of objects
"$SQ" export "$DB" -t customer -f ndjson       # one object per line (alias: jsonl)
"$SQ" export "$DB" -t customer -f csv -o customer.csv
"$SQ" export "$DB" -t customer -f csv --delimiter ';' --null NULL
"$SQ" export "$DB" -t customer -f sql          # INSERT statements
"$SQ" export "$DB" -t customer --rowid         # adds _rowid
"$SQ" export "$DB" -t photo --blobs ./blobs    # BLOBs to files, referenced by path
"$SQ" export "$DB" -t photo --blobs base64     # or inline (hex|base64)
"$SQ" export "$DB" -t customer --limit 20      # up to 20 rows

# Every table (-t/-x select; --include-internal adds sqlite_sequence,
# sqlite_stat* and virtual-table shadow tables)
"$SQ" export "$DB" -f ndjson -o ./export       # one file per table + JSON report on stdout
"$SQ" export "$DB" -o ./export --report report.json
"$SQ" dump "$DB" -o dump.json                  # one JSON document, rows included
"$SQ" dump "$DB" --no-rows                     # schema and counts only
"$SQ" dump "$DB" -f sql -o dump.sql            # SQL script that recreates the database

# Find databases in an application folder, whatever their extension
"$SQ" scan ./app -r

# Integrity check (read-only); exit code 2 when a check fails
"$SQ" verify "$DB"
```

Global options, before or after the subcommand:

* `--backend auto|engine|raw` (`-b`): `engine` is the SQLite library
  built into the binary; `raw` is the independent parser (no SQLite
  code). `auto` (default) uses the engine and falls back to `raw` when
  the engine cannot open the file. `info.read.backend` says which one
  answered.
* `--wal auto|ignore|require`: apply the committed transactions of a
  `-wal` file (default), read the main file alone, or fail without a
  valid WAL. `--in-place` lets the engine read a WAL database beside the
  original instead of from a private copy (SQLite may then create or
  update a `-shm` file there).
* `--recover-journal`: apply a hot rollback journal -- to a private copy,
  never to the original.
* `--text lossy|strict|preserve` for TEXT bytes that are not valid in the
  database encoding; `--fallback-encoding NAME` (`cp932`, `cp1252`,
  `gbk`, `big5`, `euc-kr`, any WHATWG label) decodes them with a legacy
  code page instead.
* Raw backend limits: `--strict` (stop at the first structural error),
  `--max-depth`, `--max-pages`, `--max-payload`. `--quiet` (`-q`) drops
  warnings from stderr.

Exit codes: `0` success; `1` error (not SQLite, encrypted, unreadable
header, bad option); `2` the output was written but is **incomplete**
(rows skipped by the raw parser, a table that failed or was skipped) or
`verify` found a problem; `--limit` alone does not make it incomplete. Never treat exit code 2 as
success. Warnings go to stderr for `export`, and into the `warnings`
array of `info`, `dump`, `profile`, `verify` and the export report: read
them.

`"-"` reads the database from stdin (through a private temporary copy).
File names may contain spaces and non-ASCII characters; quote them.
sqlite2json refuses to write its output onto the database or its
sidecars.

## Interpreting the output

* **Declared type vs. storage.** `schema` gives each column's
  `declaredType` (whatever the `CREATE TABLE` said: `VARCHAR(20)`,
  `DATETIME`, `BOOLEAN`, `MONEY`, or nothing) and its `affinity`
  (`INTEGER`, `REAL`, `NUMERIC`, `TEXT`, `BLOB`), derived by SQLite's
  rules. Neither restricts the values unless the table is `STRICT`.
  `profile` gives the per-column `counts` by storage class and a
  `storage` summary (`integer`, `real`, `text`, `blob`, `mixed`,
  `null`). A `mixed` column needs a decision before it can become one 4D
  field -- see [references/sqlite-to-4d.md](references/sqlite-to-4d.md).
* **Values.** INTEGER exports as a JSON integer (all 64 bits, also beyond
  2^53 -- `profile.integer.beyond2pow53` counts them; parse them as
  64-bit integers, not doubles). REAL keeps a decimal point (`7.0`):
  integral values stored compactly in REAL columns are restored as REAL,
  as SQLite returns them. Infinity is `{"real": "Infinity"}`. TEXT is a
  string. NULL is `null`.
* **Dates and times** have no storage class of their own. Applications
  store them as ISO-8601 TEXT (`2024-01-31`, `2024-01-31 10:00:00`,
  with `T`, fractions or a zone), as Unix epoch INTEGER (seconds or
  milliseconds), as Julian day REAL, or as Core Data / Cocoa REAL seconds
  since 2001-01-01. `profile.text.looksLike` counts ISO dates, datetimes
  and times; for numbers, check the range (`profile.integer.min/max`) and
  the application code. Ranges alone do not prove a date convention.
  Record the confirmed convention per column and preserve ambiguous values.
* **Booleans** are commonly represented as integers 0/1
  (`profile.integer.only0and1`), but those values alone do not establish
  that a column is Boolean; verify its intended use.
* **BLOBs** export as `{"bytes": N, "format": "png"}` by default in JSON
  (`format` when the content is a recognised image, document, archive,
  plist or nested SQLite database), hex in CSV, `X'..'` literals in SQL;
  `--blobs hex|base64|DIR` includes the content. With a directory, files
  are `<DIR>/<table>/<column>/<rowid>.<ext>` and the JSON holds that path
  relative to `DIR`. `profile.blob.formats` summarises a column.
* **Text encoding.** `info.header.textEncoding` is UTF-8, UTF-16le or
  UTF-16be, for the whole database. Invalid bytes are replaced with U+FFFD
  and counted in warnings by default. Legacy applications sometimes wrote
  Shift_JIS or Windows-1252 bytes into a UTF-8 database: if warnings
  report invalid text, re-run with `--fallback-encoding cp932` (or the
  right code page) and check the result; `--text preserve` keeps the exact
  bytes as `{"invalid": reason, "raw": hex}`.
* **Rowid and primary key.** Every ordinary table has a 64-bit `rowid`.
  A single `INTEGER PRIMARY KEY` column *is* the rowid
  (`schema.rowidAlias`); otherwise `--rowid` exports it as `_rowid`, but
  it is not stable across `VACUUM` unless the application uses it as a
  key. `primaryKey` lists the declared key columns (compound when there
  are several). `autoincrement: true` and `sequence` (the highest value
  ever assigned, from `sqlite_sequence`) matter when seeding a 4D
  auto-sequence. `WITHOUT ROWID` tables have no rowid.
* **Indexes** (`origin`: `create index`, `unique` constraint, `primary
  key`) with their columns, sort order, collation, `partial` (a `WHERE`
  clause) and expression columns (`"expression"` holds the expression
  instead of `"name"`).
* **Foreign keys** are reported as declared (`references`,
  `referencedColumns`, `onUpdate`, `onDelete`). SQLite only enforces them
  when the application turns `PRAGMA foreign_keys` on, so existing data
  may violate them: `verify` runs `foreign_key_check`.
* **Collations.** `NOCASE` and `RTRIM` columns compare case- or
  trailing-space-insensitively; custom collations (`collation` names
  other than those) were defined by the application and are needed to
  reproduce its sort order.
* **Generated columns** (`"generated": "stored"` or `"virtual"`; the
  expression is in the table's `sql`) are computed: port them as computed
  attributes, not stored fields. They are exported with their values but omitted from
  `-f sql` INSERTs.
* **Views and triggers** are listed with their SQL; they are application
  logic to port (ORDA queries, computed attributes, 4D triggers or entity
  class events), not data.
* **Virtual tables** (FTS3/4/5 full-text indexes, R*Tree) are listed as
  `type: "virtual"` with their module. The engine exports an FTS table's
  content; their shadow tables (`_content`, `_data`, `_idx`, ...) are
  internal and hidden unless `--include-internal`. Full-text indexes are
  usually rebuilt from a base table, not ported as data.
* **Internal tables**: `sqlite_sequence` (AUTOINCREMENT counters, shown
  as `sequence`), `sqlite_stat1..4` (planner statistics, not data).
* **user_version / application_id** (`info.header`) identify the
  application's schema version and file type; migrations in the source
  code are keyed on `user_version`.

## WAL, journals and consistency

* A `-wal` file beside the database holds recent committed transactions
  that may not be in the main file yet. They are applied by default
  (`info.read.walApplied`), into a private copy for the engine and by the
  raw parser's own WAL reader; uncommitted frames are ignored.
  `info.sidecars.wal` reports frames, commits and why the valid log ends
  early, if it does. Copying only the main file of a WAL database loses
  those transactions. A consistent snapshot must account for the WAL;
  copying the main file and WAL separately while writes continue is not
  enough to guarantee consistency.
* A **hot rollback journal** (`-journal` with content,
  `info.sidecars.journal.state: "possibly hot"`) means a transaction was interrupted: the main file may
  be half-written. It is not applied by default (a warning says so);
  `--recover-journal` rolls the transaction back on a private copy, which
  is what SQLite would do on the next open. Compare both readings.
* sqlite2json does not create, delete or change files beside the database
  except `-shm` with `--in-place`; use that option only with approval.
  An in-place read transaction can also delay WAL checkpoint progress;
  see [SQLite WAL concurrency](https://www.sqlite.org/wal.html#concurrency).
  A database being written during a read may yield an inconsistent result.
  Use the supported snapshot procedure above, not an ordinary live-file copy.

## Damaged databases

`verify` runs SQLite's `integrity_check` and `foreign_key_check` (engine)
and the raw parser's checks (header, schema, every B-tree page and
record, index entry counts against their tables, overflow chains,
freelist, pointer-map and lock-byte pages, page accounting, WAL), and
cross-checks row counts between the two readers. Each check has `ok` and
a `detail`; exit 2 on any problem.

When the engine refuses a file ("database disk image is malformed") or
stops mid-table, use `--backend raw`: it reads every page it can reach,
skips damaged cells, pages and overflow chains with a warning naming the
page and offset, and reports the table as incomplete (`complete: false`,
`rowsSkipped`, exit 2). Compare `info.tables[].rows` between `-b engine`
and `-b raw`. Rows from a damaged table are evidence, not clean data:
review them before seeding a port. Deleted rows are not recovered.

## Porting workflow

When porting an application built on SQLite to 4D, rebuild data only in an
approved isolated target. Preserve existing data and verified independent
backups before making changes.

1. Inventory: `scan` the application folder for every database; for
   each, `info`, `verify` and `dump --no-rows`. Note the encoding,
   `user_version`, WAL/journal state and warnings. Find where the
   application opens each file (connection strings, ORM settings) to
   learn which ones are live data and which are caches or bundled
   reference data.
2. Profile: `profile` every table. Decide per column the 4D type, the
   date/time convention, how to handle `mixed` storage, and which TEXT
   columns need a length limit (`text.maxChars`).
3. Model: map each table to a 4D table and each column to a 4D field (see
   [references/sqlite-to-4d.md](references/sqlite-to-4d.md)). Port the
   primary key, unique constraints and indexes, and model foreign keys as
   4D relations after checking the data with `verify`
   (`foreign_key_check`). Views become ORDA queries or computed
   attributes; triggers and CHECK constraints become 4D triggers or
   entity class code.
4. Data: `export` every table (`--blobs DIR` when there are pictures or
   documents, `-f ndjson` for large tables) and rebuild the port's sample
   data from it, converting dates and booleans by the conventions chosen
   in step 2. Set each 4D auto-sequence above the table's `sequence` (or
   maximum key).
5. Application layer: port SQL statements deliberately -- most become
   ORDA `query()`/`orderBy()`; SQLite-specific functions (`strftime`,
   `json_extract`, `group_concat`, `ifnull`, `||`) and `LIKE` /
   `COLLATE NOCASE` semantics need explicit equivalents.
6. Verify: compare row counts and spot-check values per table against the
   port's seeded data. For "today-relative" screens, shift only an approved
   synthetic demo dataset in a separate derived copy, preserving the original
   extraction, as in `4dfmp12`.

## Limitations

* Database contents are read-only: sqlite2json does not repair, vacuum or
  checkpoint them. Outputs are written separately; `--in-place` may create
  or update a `-shm` sidecar and delay checkpoint progress.
* Encrypted databases (SQLCipher, SEE, wxSQLite3, ...) and SQLite 2
  files are detected but not read.
* Virtual tables need their module: FTS3/4/5 and R*Tree are built in;
  others are reported and skipped (their shadow tables, if any, are
  exported with `--include-internal`). The raw backend never reads
  virtual tables and exports VIRTUAL generated columns as NULL (with a
  warning); use the engine for both.
* The raw parser scans the WAL directly without reading `-shm`. With
  `--in-place`, the SQLite engine may use, create or update the shared-memory
  index beside the database.
* Deleted rows in free pages or freeblocks are not recovered.
* Custom collations, functions and extensions loaded by the application
  are not available: views, triggers and indexes that need them are
  reported, and the engine may refuse to read through them.
