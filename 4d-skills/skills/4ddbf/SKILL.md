---
name: 4ddbf
description: >
  Read dBase, Clipper, FoxBASE, FoxPro and Visual FoxPro tables (.dbf with
  .dbt/.fpt memo files) with the dbf2json CLI: dump schemas, export rows
  as JSON, NDJSON, CSV or SQL, read Visual FoxPro database containers
  (.dbc: long names, captions, primary keys, relations, views, stored
  procedures) and index key expressions (.cdx/.idx/.ndx/.ntx). Use when
  porting an xBase application to 4D, surveying an inherited project that
  ships .dbf files, or verifying that a port's schema and seeded data
  match the original.
---

# dBase / FoxPro Tables (dbf2json)

## Scope

This skill covers xBase data files found in or beside a 4D project:

* `*.dbf` tables: dBase II, dBase III/III+, dBase IV, dBase 7, Clipper,
  FoxBASE, FoxPro 2.x and Visual FoxPro 3–9, with their memo files
  (`.dbt` for dBase/Clipper, `.fpt` for FoxPro)
* `*.dbc` Visual FoxPro database containers (with `.dct` memo and `.dcx`
  index)
* index files: `.cdx` (FoxPro compound; the structural one has the
  table's name), `.idx` (FoxPro single), `.ndx` (dBase III), `.ntx`
  (Clipper). `.mdx` (dBase IV) is detected but not decoded.

It does **not** cover 4D artifacts; use the owning skill for those
(`4dcatalog`, `4dform`, ...). The files are read-only here: dbf2json
never writes to them.

Application source code (`.prg`, `.fmt`, `.frg`, `.qpr`) is plain text in
an application-specific encoding, which may differ from a table's code
page. Preserve the original bytes and verify the encoding before converting
with `iconv` or another tool.

## Why

When the original `.dbf` files are available, they are authoritative. Do
not reconstruct the schema or sample data from screenshots, string dumps
or guesswork: extract them, then verify the port against the extraction.
Unlike FileMaker (see `4dfmp12`), an xBase application usually ships as a
*directory* of independent tables -- the relational model lives in the
code (`SET RELATION`, `SEEK`, index expressions) or, for Visual FoxPro, in
the `.dbc`. dbf2json recovers both the data and the parts of that model
that are stored in files.

## Tool

`dbf2json` is maintained in this repository (`vendor/dbf2json`, MIT), a
Rust CLI built on the [`dbase`](https://crates.io/crates/dbase) crate. It
is built by the release workflow into self-contained
`dbf2json-<platform>-<arch>.tar.xz` assets (macOS/Linux arm64+x64,
Windows x64). Provision it through `4dtools` (destination `tools/4ddbf/`;
ARM64 Windows is not built):

```sh
tools/4ddbf/dbf2json --version    # dbf2json 0.1.0
```

If `4dtools` reports no matching release asset for this machine, build
from source only with explicit user authorization and after the
[4dtools](../4dtools/SKILL.md) provenance and collision checks.
The historical commands below can overwrite a binary;
do not execute them as written. Use an isolated build and preserve existing
files.

```sh
cd vendor/dbf2json   # in a clone of the skills repository
cargo build --release --locked
cp target/release/dbf2json <project>/tools/4ddbf/
```

Requires a Rust toolchain (1.85 or later).

The surveyed `.dbf` files usually belong to the upstream author or the
client. Establish permission before publication; `.gitignore` does not
untrack committed files. Inspect tracked paths and obtain explicit approval
before untracking. Attribute the original author where appropriate without
implying endorsement.

## Usage

Use a private scratch directory and follow
[safe data-reader exports](../4dtools/SKILL.md#safe-data-reader-exports).

```sh
DBF="$PROJECT_ROOT/tools/4ddbf/dbf2json"

# Header: version, record counts (active/deleted), code page, memo file,
# owning .dbc, structural index tags with key expressions, warnings
"$DBF" info "$FILE"

# Fields: name, type letter, typeName, length, decimals, nullable,
# autoIncrement, system; longName when the .dbc provides one
"$DBF" schema "$FILE"
"$DBF" schema "$FILE" --ddl sqlite            # CREATE TABLE for SQLite

# Rows (deleted records excluded by default)
"$DBF" export "$FILE"                          # JSON array of objects
"$DBF" export "$FILE" -f ndjson                # one object per line
"$DBF" export "$FILE" -f csv -o table.csv      # RFC 4180, header row
"$DBF" export "$FILE" -f sql                   # INSERT statements
"$DBF" export "$FILE" --deleted include --recno   # adds _deleted, _recno
"$DBF" export "$FILE" --blobs ./blobs          # write General/Picture/Blob values to files
"$DBF" export "$FILE" --limit 20               # first rows only

# A whole application directory (every *.dbf, -r for subfolders) as one
# JSON document: {"tables": [{"table", "file", "fields", "rows", "info"}]}
"$DBF" dump ./data -o dump.json
"$DBF" dump ./data --no-rows                   # schemas and info only

# Visual FoxPro database container
"$DBF" dbc ./data/sales.dbc

# Index definitions from any index file
"$DBF" index ./data/CUSTOMER.CDX
"$DBF" index ./data/CUSTNAME.NTX

# SQLite for ad-hoc queries
"$DBF" schema "$FILE" --ddl sqlite > t.sql && "$DBF" export "$FILE" -f sql >> t.sql
sqlite3 t.sqlite < t.sql
```

Global options, before or after the subcommand:

* `--encoding NAME` (`-e`): decode text with this code page instead of
  the one in the header -- `cp437`, `cp850`, `cp852`, `cp866`, `cp1250`
  ... `cp1258`, `cp932`/`shift_jis`, `cp936`, `cp949`, `cp950`,
  `utf-8`, or any WHATWG label.
* `--short-names`: keep the 10-character DBF field names even when the
  `.dbc` provides long names.

Warnings (missing memo file, unknown code page, truncated file, invalid
dates, numeric overflow) go to stderr for `export`/`dump` and into the
`warnings` array of `info`. Read them: each one is a place where the data
is not what the schema promises.

File names may contain spaces and non-ASCII characters; quote them.
Memo and index files are found beside the table regardless of case
(`CUSTOMER.DBF` + `customer.fpt`).

## Interpreting the output

* **Code page.** Text is decoded with the code page recorded in the
  header (language driver byte, reported as `info.codePage`). Many
  dBase III and DOS-era files record none (`languageDriver: "0x00"`):
  dbf2json then decodes as cp1252 and warns. If names or memos show
  mojibake (`penedŠs` for `penedès`, `“ú–{` for `日本`), re-run with
  `--encoding` -- `cp437`/`cp850` for DOS Western European data, `cp932`
  for Japanese, `cp936`/`cp950`/`cp949` for Chinese/Korean. Verify and
  record the encoding for each table and relevant memo; do not assume every
  file in an application uses the same one.
* **Character** values have trailing padding removed; **leading spaces
  are kept** (xBase code often right-aligns key fields, e.g. `"  0042"`,
  and `SEEK` depends on it). A blank Character value exports as `""`.
* **Numeric/Float** values export as JSON numbers with the stored digits
  and scale preserved (`1234.50`, not `1234.5`); blank exports as
  `null`, asterisk overflow (`*****`) as `null` with a warning, and
  unparseable text as a string with a warning. **Currency** keeps four
  decimals (`18.0000`). Parse them as decimals, not floats, if exactness
  matters.
* **Date** exports as `YYYY-MM-DD`; blank as `null`; an invalid stored
  date (e.g. `20241399`) as the stored text, with a warning. **DateTime**
  exports as `YYYY-MM-DDTHH:MM:SS[.mmm]` (no time zone: xBase has none).
* **Logical** exports `true`/`false`; `?` or blank as `null`.
* **Memo** columns export their full text (multi-block memos included).
  **General** (OLE), **Picture**, **Blob**, **Varbinary** and binary memos
  export as `{"bytes": N}` by default; `--blobs hex|base64|DIR` includes
  the content.
* **NULL** only exists in Visual FoxPro tables with nullable fields
  (`schema` shows `nullable: true`); those values export as `null`.
  In other cases `null` can represent a blank or a decoding problem such
  as numeric overflow; inspect warnings and the source before mapping it.
* **Deleted records** are rows marked for deletion but not yet `PACK`ed.
  They are excluded by default; `info.records.deleted` counts them. Check
  whether the old application ran with `SET DELETED OFF` and decide with
  the owner whether any deleted records belong in the port or a separate
  recovery archive. Do not silently discard them.
* **Record numbers** (`--recno`, `_recno`) are the physical order. xBase
  screens often show records in index order or rely on `RECNO()`; record
  numbers are not stable keys after a `PACK`.
* **Long names.** A Visual FoxPro table that belongs to a database
  carries a backlink to its `.dbc` (`info.database.backlink`). When that
  file is found, `schema` adds `longName` and `export`/`dump` use the long
  names as keys; `info.database.table` is the long table name. If the
  `.dbc` is missing, only 10-character names are available -- ask for it.
* `system: true` marks the hidden `_NullFlags` column; it is never
  exported.

## Visual FoxPro database containers

`dbc` lists, per table, its stored path, primary key tag, fields with
captions and index names; `relations` (child table and tag, parent table
and tag, `riinfo`); views with their SQL; connections; and the
`storedProcedures` source. `objects` holds every container object with
all of its raw properties (`id`, decoded `value`; `name` for the ids
confirmed against real containers: path, primaryKey, caption, isPrimary,
childTag, parentTable, parentTag). Field validation rules, default
values and triggers are among the unnamed ids -- read their values, which
are VFP expressions.

`riinfo` is the referential-integrity setting of a relation: three
letters for update, delete, insert -- `C`ascade, `R`estrict, `I`gnore
(e.g. `CRI`). Port `C`/`R` rules as 4D relation properties or trigger
logic; `I` means nothing is enforced.

Index key expressions (`index`, or `info.indexes` for the structural
`.cdx`) are xBase expressions such as `UPPER(LASTNAME)+DTOS(BORN)`. They
tell you which columns the application searches and sorts on, and which
ones are candidate keys (`unique`, or the DBC's primary key tag).

## Porting workflow

When porting a dBase/FoxPro application to 4D, rebuild data only in an
approved isolated target. Preserve existing data and verified independent
backups before making changes.

1. Inventory: `dump <dir> --no-rows` for every table's schema, record
   counts and index expressions; `dbc` for each `.dbc`. Check every
   `warnings` entry, and settle the code page first.
2. Model: map each table to a 4D table and each field to a 4D field (see
   [references/dbase-to-4d.md](references/dbase-to-4d.md)). Use long names
   when the DBC has them; otherwise rename 10-character names
   deliberately and record the mapping. Derive relations from the DBC's
   `relations`, or for free tables from index expressions and the code
   (`SET RELATION TO`, `SEEK`, lookups on matching key fields).
3. Data: `export` (or `dump`) every table and rebuild the port's sample
   data from it, preserving text verbatim (leading spaces in keys
   included) unless there is a reason not to.
4. Application layer: port `.prg` code, screen (`.scx`/`.fmt`) and report
   logic deliberately; xBase work-area code (`SELECT`, `SCATTER`,
   `REPLACE`) maps to ORDA entities and selections, not line by line.
5. Verify: compare record counts for the selected population, including
   any deliberately retained deleted records, and spot-check values per
   table against the port's seeded data.
6. Check dates against "today-relative" screens. Shift only an approved
   synthetic demo dataset in a separate derived copy, preserving the original
   extraction, as in `4dfmp12`.

## Limitations

* Read-only: dbf2json does not modify, `PACK` or convert files.
* Index *keys* are not exported, only definitions; `.mdx` definitions
  are not decoded. The data is read in physical order, never through an
  index.
* dBase 7 (`0x04`/`0x8C`) tables are read, but Timestamp (`@`) columns
  export as raw bytes, and dBase 7 support is less tested than the other
  versions -- verify counts and values.
* OLE objects in General fields export as opaque bytes; there is no
  renderer. Picture fields hold the raw image data.
* Encrypted tables (header flag set) are reported but not decrypted.
* Other Visual FoxPro DBF-format files (`.scx`/`.vcx` forms and classes,
  `.frx` reports, `.mnx` menus, `.pjx` projects, with their `.sct`/`.vct`/
  `.frt`/`.mnt`/`.pjt` memos) are tables too, and `export` reads them as
  such (one row per object, properties and method code in memo columns),
  but their column semantics are not interpreted and this has not been
  checked against real files -- verify before relying on it.
* The whole table is held in memory while reading. Estimate available
  memory and expansion overhead before processing large tables.
