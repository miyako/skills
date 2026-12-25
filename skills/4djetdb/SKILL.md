---
name: 4djetdb
description: >
  Read Microsoft Access database files (.mdb/.accdb, Access 97 through
  2019) with the jetdb CLI: list tables, dump schemas as DDL, export rows
  as CSV, and extract saved queries, VBA modules, forms, reports, macros
  and object properties. Use when porting an Access application to 4D,
  surveying an inherited project that ships an Access database, or
  verifying that a port's schema and seeded data match the original.
---

# Microsoft Access Database Files (jetdb)

## Scope

This skill covers Microsoft Access database files found in or beside a 4D
project:

* `*.accdb` (Access 2007 and later, ACE12–ACE17)
* `*.mdb` (Access 97–2003, Jet3/Jet4)

It does **not** cover 4D artifacts; use the owning skill for those
(`4dcatalog`, `4dform`, ...). Access is read-only here: jetdb cannot write
back to a `.mdb`/`.accdb` file.

## Why

When an Access database file is available, it is the source to inspect. Do not
reconstruct its schema or sample data from screenshots, string dumps or
guesswork: extract it, then verify the extraction and any port against the
source where feasible. Both a reconstruction and an incomplete or lossy
dump can silently diverge (missing rows, invented field types, misread lookup
vs. free-text fields). Unlike FileMaker
(see `4dfmp12`), jetdb also recovers the *application* layer -- saved
queries, VBA code, form/report designs and macros -- which is most of
what a port has to reproduce.

## Tool

`jetdb` (https://github.com/dominion525/jetdb, MIT OR Apache-2.0) is a
pure-Rust, read-only reader. It is vendored as the `vendor/jetdb`
submodule (pinned to the `v0.4.0` tag) and built by this repository's
release workflow into self-contained `jetdb-<platform>-<arch>.tar.xz`
assets (macOS/Linux arm64+x64, Windows x64; the Windows build is the
upstream `x86_64-pc-windows-msvc` target). Provision it through `4dtools`
(destination `tools/4djetdb/`; ARM64 Windows is not built):

```sh
tools/4djetdb/jetdb --version    # jetdb 0.4.0
```

If `4dtools` reports no matching release asset for this machine, build
from the vendored submodule only with explicit user authorization and after
the [4dtools](../4dtools/SKILL.md) provenance and collision checks.
The historical commands below can overwrite
a binary; do not execute them as written. Use an isolated build and preserve
existing files.

```sh
cd vendor/jetdb   # or a clone of https://github.com/dominion525/jetdb
cargo build --release -p jetdb-cli
cp target/release/jetdb <project>/tools/4djetdb/
# Windows: target/x86_64-pc-windows-msvc/release/jetdb.exe
```

Requires a Rust toolchain (MSRV 1.87). jetdb is a single `jetdb` binary
covering every subcommand; there is no separate sqlite/json dumper.

The surveyed `.mdb`/`.accdb` usually belongs to the upstream author or
the client. Establish permission before publication; `.gitignore` does not
untrack committed files. Inspect tracked paths and obtain explicit approval
before untracking. Attribute the original author where appropriate without
implying endorsement.

## Usage

Use a private scratch directory and follow
[safe data-reader exports](../4dtools/SKILL.md#safe-data-reader-exports).

```sh
JETDB="$PROJECT_ROOT/tools/4djetdb/jetdb"

# Engine version: JET3, JET4, ACE12 ... ACE17
"$JETDB" ver "$FILE" -l

# Tables (user tables only by default; -s adds MSys* system tables)
"$JETDB" tables "$FILE"
"$JETDB" tables -s -T "$FILE"        # with type names: table / systable / ...

# Schema: columns (with sizes, NOT NULL, AUTO), indexes, relationships
"$JETDB" schema "$FILE"
"$JETDB" schema "$FILE" -T Orders
"$JETDB" schema "$FILE" --ddl sqlite          # CREATE TABLE / INDEX / FK DDL
"$JETDB" schema "$FILE" --ddl postgres        # also: mysql, access

# Rows as RFC 4180 CSV (hidden Access-maintained columns excluded by default)
"$JETDB" export "$FILE" Orders > orders.csv
"$JETDB" export "$FILE" Orders -s             # include system columns
"$JETDB" export "$FILE" Orders --attachments ./att   # write attachment files to disk

# Saved queries: list names, recover SQL
"$JETDB" queries list "$FILE"
"$JETDB" queries show "$FILE" "Total By Customer"

# VBA modules: list names, extract source
"$JETDB" vba list "$FILE"
"$JETDB" vba show "$FILE" Module1 > Module1.bas

# Forms and reports: names, control tree, design properties, raw blob
"$JETDB" form list "$FILE" [--forms-only|--reports-only]
"$JETDB" form controls "$FILE" "Order Entry"
"$JETDB" form props "$FILE" "Order Entry"
"$JETDB" form dump "$FILE" "Order Entry" > form_blob.bin   # raw design stream

# Macros: named macros, embedded (form/report event) macros, data macros
"$JETDB" macro list "$FILE"
"$JETDB" macro show "$FILE" AutoExec               # SaveAsText text; --xml for XML
"$JETDB" macro embedded "$FILE" "Order Entry"      # per-event OnXxxEmMacro blocks
"$JETDB" macro data "$FILE" Orders                 # table data macros (AfterInsert ...)

# Object properties (LvProp): table/query/form/report/macro/module/... values
"$JETDB" prop "$FILE" Orders
"$JETDB" prop --type form "$FILE" Customers   # disambiguate shared names
```

Global option: `--password <PASSWORD>` before the subcommand opens
password-protected `.accdb` files (Agile, RC4 CryptoAPI, and
Standard/NonStandard AES encryption are supported).
Command-line passwords may be exposed in process listings, shell history,
logs or reports. Do not place real passwords in examples or captured output;
use an approved secure input mechanism if the installed tool supports one,
or disclose the exposure and obtain approval before using this option.

File names may contain spaces and non-ASCII characters; quote them.

## Interpreting the output

* `schema` output marks AutoNumber columns `AUTO` and required columns
  `NOT NULL`; calculated columns (Access 2010+) are marked `CALC` with the
  type of their *result*. Relationships appear both as indexes and, when
  referential integrity is enforced, as `FOREIGN KEY` constraints in DDL.
  A relationship *without* enforced integrity is written as a comment in
  the DDL -- treat it as a logical relation the port must still model.
* `export` writes CSV to stdout, one file per invocation -- loop over
  `jetdb tables` output to dump every table. Booleans print `1`/`0`
  (`-B` for `TRUE`/`FALSE`); NULL prints as empty (`-0` to change); binary
  columns print as hex (`-b` for `strip`/`raw`/`octal`). Dates use
  `%Y-%m-%d`, datetimes `%Y-%m-%d %H:%M:%S` (`-D`/`-T` to change).
* Access hides bookkeeping columns (e.g. the `F___`-style foreign-key
  columns of a multi-value or attachment field, and Jet system columns).
  `export` excludes them by default; `-s` includes them. Do not port them
  as user columns -- they are Access internals.
* Complex columns (Access 2007+): multi-value fields export as
  `;`-joined quoted lists; attachment fields export file *names* (use
  `--attachments <DIR>` to also write the files and get their paths);
  append-only Long Text version history exports the hidden value-table
  ID, not a count. See
  [references/access-to-4d.md](references/access-to-4d.md).
* GUID AutoNumber (Replication ID) columns export as
  `{XXXXXXXX-XXXX-...}` text; the DDL gives them a generator default.
* Jet3 (Access 97 `.mdb`) differences: text is in the database code page
  (jetdb decodes it), `form list`/`form controls`/`form props` produce no
  output because the Access 97 form format is not read, and some
  properties post-date the format. Verify row counts against a known
  Access install before relying on a Jet3 dump.
* `queries show` recovers SQL that can be stale or partly rewritten by
  Access's query engine -- treat it as a strong hint, not gospel; check it
  against `schema` and the data.
* `form props` prints binary values as `(N bytes)`, unknown property IDs
  as `0xXXXX`, and `NotDefault` for value-less Yes/No properties; picture
  data in Image controls is not extracted (only its size).

## Porting workflow

When porting an Access application to 4D, rebuild data only in an approved
isolated target. Preserve existing data and verified independent backups
before making changes.

1. Identify the engine (`ver -l`) and inventory objects (`tables`,
   `queries list`, `vba list`, `form list`, `macro list`, `prop`).
2. Extract the schema (`schema --ddl sqlite` gives a ready-made relational
   model; the plain output gives Access types, sizes and indexes). Map
   each Access table to a 4D table and record renames in the port's
   documentation. Type mapping is in
   [references/access-to-4d.md](references/access-to-4d.md).
3. Export every user table to CSV and rebuild the port's sample data from
   it, preserving the original text verbatim (including typos) unless
   there is a reason not to.
4. Port the application layer: saved queries and VBA modules to 4D
   methods, form/report designs to 4D forms (controls, captions, record
   sources, event procedures -> form methods), macros to methods. Access
   expressions in ControlSource/RowSource/validation rules are SQL-ish;
   translate them deliberately, not mechanically.
5. Count records per table and compare against the port's seeded data --
   both schema (types, free text vs. fixed value sets via RowSource
   combos) and content.
6. Check the dump's dates against the port's "today-relative" screens. If
   the owner approves shifting synthetic demo dates, apply one documented
   offset to a separate derived copy as in `4dfmp12`; retain the original
   extraction.

## Limitations

* Read-only: jetdb cannot modify or convert the `.mdb`/`.accdb` file.
  Conversion to another format is your job (the CSV/DDL exports are the
  bridge).
* No index-based lookups -- reads are full table scans. Fine for dumps;
  do not expect interactive query performance on huge files.
* `.mda` replication databases are untested.
* Access 97 (Jet3) forms and reports are not read at all.
* OLE Object fields export as opaque binary (hex by default); there is no
  renderer. Port them as blob fields or omit them and record the decision.
* Pictures inside Image controls and form/report backgrounds are not
  extracted -- only `(N bytes)` sizes. Re-supply artwork manually.
* Attachment *contents* require `--attachments`; without it only file
  names come through.
* Encrypted files need `--password`; files using encryption jetdb does
  not implement cannot be opened.
* `MSys*` tables are Access internals; `tables -s` exposes them for
  forensics (e.g. `MSysQueries` recovery) but they are not port targets.
