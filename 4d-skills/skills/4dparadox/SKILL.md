---
name: 4dparadox
description: >
  Read Borland Paradox tables (.DB with .MB memo/BLOB files; Paradox 3.0
  to 7, Database Desktop, Delphi / C++Builder / BDE applications) with the
  px2json CLI: header and schema (field types, primary key, code page,
  encryption), rows as JSON, NDJSON, CSV or SQL, memos and BLOBs (images,
  OLE, binary), encrypted tables, directory batches and read-only
  integrity checks. Use when porting a Paradox or Delphi/BDE application
  to 4D, surveying an inherited project that ships .DB/.PX/.MB files, or
  verifying that a port's schema and seeded data match the original.
---

# Paradox Tables (px2json)

## Scope

This skill covers Paradox data files found in or beside a 4D project:

* `*.DB` tables: Paradox 3.0, 3.5, 4.x, 5.x and 7 (also written by
  Paradox 8/9, Database Desktop and the Borland Database Engine used by
  Delphi and C++Builder), keyed and unkeyed, encrypted or not
* `*.MB` memo/BLOB files (Memo, Formatted Memo, Binary, OLE, Graphic)
* associated files, reported but not decoded: `.PX` (primary index),
  `.Xnn`/`.Ynn`/`.XGn`/`.YGn` (secondary indexes; their field names are
  listed), `.VAL` (validity checks, lookups, referential integrity),
  `.TV`/`.FAM`, lock files (`.LCK`, `PDOXUSRS.NET`)

`.DB` is a generic extension: px2json decides from the binary header, so
SQLite or other `.db` files are reported as "not a Paradox table" and
skipped in directory runs (read SQLite databases with `4dsqlite`). It does **not** cover 4D artifacts; use the
owning skill for those (`4dcatalog`, `4dform`, ...). Files are only read:
px2json never writes, repairs, re-indexes or unlocks them.

Delphi/C++Builder application source (`.pas`, `.dfm` in text form,
`.dpr`) is plain text in the Windows code page; read it directly. Binary
`.dfm` files need converting (Delphi's `convert.exe`) before reading.

## Why

When the original `.DB` files are available, they are authoritative. Do
not reconstruct the schema or sample data from screenshots, reports or
guesswork: extract them, then verify the port against the extraction.
A Paradox application ships as a *directory* of tables; the primary key
lives in each table header (the first *n* fields), secondary indexes and
referential integrity in sibling files, and the rest of the relational
model in the application code (Delphi `TTable.MasterSource`/`MasterFields`,
`TQuery` SQL, lookup fields in `.dfm` files).

## Tool

`px2json` is maintained in this repository (`vendor/px2json`, MIT), a
pure-Rust CLI with no C dependencies. It is built by the release workflow
into self-contained `px2json-<platform>-<arch>.tar.xz` assets (macOS/Linux
arm64+x64, Windows x64). Provision it through `4dtools` (destination
`tools/4dparadox/`; ARM64 Windows is not built):

```sh
tools/4dparadox/px2json --version    # px2json 0.1.0
```

If `4dtools` reports no matching release asset for this machine, build
from source only with explicit user authorization and after the
[4dtools](../4dtools/SKILL.md) provenance and collision checks.
The historical commands below can overwrite a binary;
do not execute them as written. Use an isolated build and preserve existing
files.

```sh
cd vendor/px2json   # in a clone of the skills repository
cargo build --release --locked
cp target/release/px2json <project>/tools/4dparadox/
```

Requires a Rust toolchain (1.85 or later).

The surveyed `.DB` files usually belong to the upstream author or the
client. Establish permission before publication; `.gitignore` does not
untrack committed files. Inspect tracked paths and obtain explicit approval
before untracking. Attribute the original author where appropriate without
implying endorsement. Work on a consistent copy with companion files:
coordinate with the application or use a supported snapshot procedure.
Copying a live directory is not necessarily a consistent snapshot.

## Usage

Use a private scratch directory and follow
[safe data-reader exports](../4dtools/SKILL.md#safe-data-reader-exports).

```sh
PX="$PROJECT_ROOT/tools/4dparadox/px2json"

# Header: version, keyed/unkeyed, records (declared/read), primary key,
# code page, sort order, encryption, autoincrement counter, associated
# files (.MB, indexes with their fields, .VAL, locks), warnings
"$PX" info "$FILE"

# Fields: name, type symbol (A, N, $, D, ...), typeName, size, scale (BCD),
# width, offset, key
"$PX" schema "$FILE"
"$PX" schema "$FILE" --ddl sqlite             # CREATE TABLE ... PRIMARY KEY

# Rows, in table order (primary key order for keyed tables)
"$PX" export "$FILE"                          # JSON array of objects
"$PX" export "$FILE" -f ndjson                # one object per line (alias: jsonl)
"$PX" export "$FILE" -f csv -o table.csv      # RFC 4180, header row
"$PX" export "$FILE" -f csv --delimiter ';' --null NULL
"$PX" export "$FILE" -f sql                   # INSERT statements
"$PX" export "$FILE" --recno                  # adds _recno (position in table order)
"$PX" export "$FILE" --blobs ./blobs          # images/BLOBs to files, referenced by path
"$PX" export "$FILE" --blobs base64           # or inline (hex|base64)
"$PX" export "$FILE" --limit 20               # first rows only

# A whole application directory
"$PX" export ./data -f jsonl -o ./export      # one file per table + JSON report on stdout
"$PX" dump ./data -o dump.json                # one JSON document, rows included
"$PX" dump ./data --no-rows                   # schemas and info only (-r: subfolders)

# Integrity check (read-only); exit code 2 when a check fails
"$PX" verify "$FILE"

# Damaged tables
"$PX" export "$FILE" --recover                # also read blocks outside a broken chain
"$PX" export "$FILE" --deleted only --location   # stale records left in block slack

# SQLite for ad-hoc queries
"$PX" schema "$FILE" --ddl sqlite > t.sql && "$PX" export "$FILE" -f sql >> t.sql
sqlite3 t.sqlite < t.sql
```

Global option, before or after the subcommand: `--encoding NAME` (`-e`)
decodes Alpha, Memo and field names with this code page instead of the
one in the header -- `cp437`, `cp850`, `cp852`, `cp866`, `cp1250` ...
`cp1258`, `cp932`/`shift_jis`, `cp936`, `cp949`, `cp950`, `utf-8`, or any
WHATWG label.

Exit codes: `0` success; `1` error (not a Paradox table, unreadable
header, bad option); `2` the output was written but is **incomplete**
(broken block chain, BLOBs that could not be read, tables that failed in
a directory run) or `verify` found a problem. Never treat exit code 2 as
success. Warnings go to stderr for `export`, and into the `warnings`
array of `info`, `dump` and `verify`: read them -- each one is a place
where the data is not what the schema promises.

File names may contain spaces and non-ASCII characters; quote them. The
`.MB` and index files are found beside the table regardless of case
(`CUSTOMER.DB` + `customer.mb`).

## Interpreting the output

* **Code page.** Paradox 4.0+ tables record a DOS/Windows code page
  (`info.codePage.header`: 437, 850, 852, 866, 1252, 932 ...) and text is
  decoded with it. Paradox 3.x tables record none (decoded as cp437, with
  a warning), and some later tables record 0 (cp1252, with a warning). If
  names or text show mojibake (`ÄΓ¼ÑΓ¬á` for `Отметка`, `ŽR“c` for
  `山田`), re-run with `--encoding` -- `cp866` for Russian DOS data,
  `cp850`/`cp437` for Western European DOS data, `cp932` for Japanese.
  Decide once per application and record it. Field names are decoded the
  same way and can be non-ASCII (`Währung`, `顧客名`); the export keys
  are those names.
* **Japanese tables** normally record code page 932; px2json decodes it
  as Windows-31J (the Microsoft variant of Shift_JIS,
  with NEC and IBM extensions such as `①` and `髙`), which is what those
  tables contain. `info.sortOrder.name` shows the BDE language driver's
  sort order.
* **Blank is not zero.** Paradox has no SQL NULL, but every type has a
  blank value, distinct from 0, `false` or an empty date: blank exports
  as `null`, a stored 0 as `0`. An empty Alpha value is blank (`null`).
  When seeding 4D, decide per field whether blank means 0 / empty.
* **Alpha** values are exported as stored (no trimming; Paradox pads with
  NUL bytes, which are removed). The size is in bytes: with cp932 an
  `A10` field holds at most 5 double-byte characters.
* **Number** and **Money** (`$`) are binary doubles in the file, exported
  as the shortest decimal that round-trips (`13.002`, `19.68503937007874`).
  Money is *not* fixed-point in Paradox, so no precision is lost in the
  export, but sums may not add up to the cent -- see the reference.
  **BCD** (`#`) is exact decimal: exported with its stored scale
  (`1234.50`); parse it as a decimal, not a float, if exactness matters.
* **Short**, **Long Integer**, **Autoincrement** (`+`) export as integers.
  `info.autoIncrement` is the table's last assigned value.
* **Date** exports as `YYYY-MM-DD`, **Time** as `HH:MM:SS[.mmm]`,
  **Timestamp** as `YYYY-MM-DDTHH:MM:SS[.mmm]` (no time zone: Paradox has
  none). A date before 0001-01-01 is exported as `{"invalid": ..., "raw"}`
  with a warning; 4D accepts years 100 to 32,767, so check early dates.
* **Logical** exports `true`/`false`; blank as `null`.
* **Memo** (`M`) exports its full text. The first bytes are kept in the
  record and the rest in the `.MB` file; without the `.MB` file only
  memos short enough to fit in the record are read, the others export as
  `{"invalid": "... not found", "raw": ...}` and the exit code is 2.
* **Binary** (`B`), **Graphic** (`G`), **OLE** (`O`), **Formatted Memo**
  (`F`) and **Bytes** (`Y`) export as `{"bytes": N, "format": "bmp"}` by
  default (`format` when the content is a recognised image or document:
  bmp, jpg, png, gif, tif, wmf, pdf, rtf, ole); `--blobs hex|base64|DIR`
  includes the content. With a directory, files are named
  `<DIR>/<table>/<field>/<recno>.<ext>` and the JSON holds that path
  relative to `DIR`. Formatted Memo content is Paradox's own rich-text
  format; it is exported as bytes, not as text. OLE values are the stored
  OLE object, not a rendered file.
* **Invalid values** (`{"invalid": reason, "raw": hex}`) are never
  silently replaced: the reason and the stored bytes are kept, and a
  warning names the field, the count and the first record.
* **Order.** Rows come in table order: the data block chain, which for a
  keyed table is primary key order. `_recno` is the position in that
  order (what Paradox shows as the record number); it is not a stable
  key.
* **Primary key.** `schema.primaryKey` / `info.primaryKey`: a keyed table's
  first *n* fields form its primary key (unique, compound when *n* > 1).
  Unkeyed tables have none.
* **Encrypted tables** (password-protected in Paradox) are read without
  the password: Paradox stores the scrambling key in the header.
  `info.encrypted` is `true` and a warning says so. Confirm with the data
  owner that the port may read them; do not try to recover the password
  itself, it is not needed.
* **Deleted records.** Paradox removes deleted records by compacting the
  block, so there is no deletion flag. `--deleted include|only` exports
  non-empty slots after the last live record of each block
  (`_deleted: true`); they may be deleted records *or* stale copies of
  moved ones. Use them for forensics only, never as port data.
* **Lock files** (`PDOXUSRS.LCK`, `PARADOX.LCK`, `PDOXUSRS.NET`, `*.LCK`)
  mean the table may be open in the original application; the export
  may then not be a consistent snapshot. Coordinate with the application or
  use a supported snapshot procedure before reading a copy; copying a live
  directory alone does not establish consistency.

## Damaged tables

`verify` checks the header and schema, the block chain (bounds, cycles),
the declared vs. read record count, every BLOB reference and every value,
and reports each check. When the block chain is broken, `export` writes
the records it reached, warns `OUTPUT IS INCOMPLETE` with the last good
record and block, and exits with 2. `--recover` then also reads the
blocks outside the chain in file order (rows marked `_recovered: true`):
they can include free blocks with stale data and are not in key order --
review them before use. Compare `info.records.declared` with
`records.read`.

## Porting workflow

When porting a Paradox / Delphi BDE application to 4D, rebuild data only in
an approved isolated target. Preserve existing data and verified independent
backups before making changes.

1. Inventory: `dump <dir> --no-rows` for every table's schema, record
   counts, primary key, indexes and warnings; `verify` each table. Settle
   the code page first. Note the tables that have a `.VAL` file: their
   validity checks, defaults, lookups and referential integrity rules
   are not decoded -- ask for them (Database Desktop's *Restructure*
   dialog shows them) or read them from the application code.
2. Model: map each table to a 4D table and each field to a 4D field (see
   [references/paradox-to-4d.md](references/paradox-to-4d.md)). Port the
   primary key, add 4D indexes for the secondary indexes listed in
   `info.files.indexes`, and derive relations from the application code
   (master/detail datasets, lookup fields, SQL joins) and matching key
   fields.
3. Data: `export` every table (`--blobs DIR` when there are pictures or
   documents) and rebuild the port's sample data from it, preserving text
   verbatim unless there is a reason not to.
4. Application layer: port Delphi forms (`.dfm`), data modules and event
   code deliberately; `TTable`/`TQuery` navigation (`First`, `Next`,
   `FindKey`, `SetRange`) maps to ORDA entity selections, not line by line.
5. Verify: compare record counts and spot-check values per table against
   the port's seeded data.
6. Check dates against "today-relative" screens. Shift only an approved
   synthetic demo dataset in a separate derived copy, preserving the original
   extraction, as in `4dfmp12`.

## Limitations

* Read-only: px2json does not modify, repair, re-index or unlock files.
* Index files are listed (type, record count, field names in `.Xnn`
  headers) but records are never read through them, and index integrity
  is not checked. `.VAL`, `.TV` and `.FAM` files are not decoded.
* Formatted Memo text is not extracted; OLE objects are not rendered.
* Auxiliary passwords (per-field rights) of encrypted tables are not
  interpreted; the whole table is read.
* Paradox 8/9 and later BDE versions are expected to use the Paradox 7
  format, but have not been checked against real files; a version byte
  newer than Paradox 7 is read with the Paradox 7 layout and a warning.
* Text that is not valid in the chosen code page is replaced (U+FFFD) and
  reported as a warning per field; there is no strict or raw-bytes mode.
