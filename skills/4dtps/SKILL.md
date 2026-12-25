---
name: 4dtps
description: >
  Read Clarion TopSpeed database files (.tps) with the tps2json CLI: list
  the tables a file holds, dump field, MEMO/BLOB and key definitions,
  export rows as JSON, NDJSON, CSV or SQL, extract MEMO text and BLOB
  files, open OWNER-password files, and verify or recover damaged files.
  Use when porting a Clarion application to 4D, surveying an inherited
  project that ships .tps files, or verifying that a port's schema and
  seeded data match the original.
---

# Clarion TopSpeed Files (tps2json)

## Scope

This skill covers Clarion TopSpeed data files found in or beside a 4D
project:

* `*.tps` files written by the Clarion TopSpeed driver (Clarion for
  DOS/Windows 2.x through 11.x). A file usually holds one table; a
  "superfile" holds several (`NAME('DATA.TPS\!ORDERS')` in Clarion
  source) and tps2json reads each of them.
* files protected with the legacy `OWNER('password')` attribute, when
  the password is known.

It does **not** cover 4D artifacts; use the owning skill for those
(`4dcatalog`, `4dform`, ...). The files are read-only here: tps2json never
writes to them, not even in recovery mode.

Clarion application files are not data files:

* `.clw`/`.inc`/`.equ` source and `.txa` (application text export) /
  `.txd` (dictionary text export) are plain text in the ANSI code page:
  read them directly. **The `.txd` is the most valuable artifact after
  the data**: it holds the dictionary -- field descriptions, picture
  formats, which LONG fields are dates/times, relations between files,
  validation rules, initial values.
* `.dct` (dictionary) and `.app` (application) are binary IDE files.
  They cannot be read without Clarion; ask the owner for a `.txd`/`.txa`
  export (Clarion IDE: *Export Text*) when they are present.

## Why

When the original `.tps` files are available, they are authoritative. Do
not reconstruct the schema or sample data from screenshots, reports or
guesswork: extract them, then verify the port against the extraction.
Relations, however, are **not stored in TopSpeed files**: they live in
the dictionary and the code (see "Keys and relations" in the reference).

## Tool

`tps2json` is maintained in this repository (`vendor/tps2json`, MIT), a
Rust CLI with an in-tree TopSpeed parser. It is built by the release
workflow into self-contained `tps2json-<platform>-<arch>.tar.xz` assets
(macOS/Linux arm64+x64, Windows x64). Provision it through `4dtools`
(destination `tools/4dtps/`; ARM64 Windows is not built):

```sh
tools/4dtps/tps2json --version    # tps2json 0.1.0
```

If `4dtools` reports no matching release asset for this machine, build
from source only with explicit user authorization and after the
[4dtools](../4dtools/SKILL.md) provenance and collision checks.
The historical commands below can overwrite a binary;
do not execute them as written. Use an isolated build and preserve existing
files.

```sh
cd vendor/tps2json   # in a clone of the skills repository
cargo build --release --locked
cp target/release/tps2json <project>/tools/4dtps/
```

Requires a Rust toolchain (1.85 or later).

The surveyed `.tps` files usually belong to the upstream author or the
client. Establish permission before publication; `.gitignore` does not
untrack committed files. Inspect tracked paths and obtain explicit approval
before untracking. Attribute the original author where appropriate without
implying endorsement.

## Usage

Use a private scratch directory and follow
[safe data-reader exports](../4dtools/SKILL.md#safe-data-reader-exports).

```sh
TPS="$PROJECT_ROOT/tools/4dtps/tps2json"

# File summary: encryption, page tree, every table with row counts and
# key entry counts, warnings
"$TPS" info "$FILE"
"$TPS" tables "$FILE"                          # short list

# Definitions: fields (type, offset, length, dim, places, picture, group),
# MEMO/BLOB columns, keys (unique/optional/nocase/primary, fields, order)
"$TPS" schema "$FILE"                          # every table
"$TPS" schema "$FILE" -t ORDERS                # one table
"$TPS" schema "$FILE" --ddl sqlite             # CREATE TABLE + CREATE INDEX

# Rows (one table; --table/-t is required when the file holds several)
"$TPS" export "$FILE"                          # JSON array of objects
"$TPS" export "$FILE" -f ndjson                # one object per line
"$TPS" export "$FILE" -f csv -o table.csv      # RFC 4180, header row
"$TPS" export "$FILE" -f sql                   # INSERT statements
"$TPS" export "$FILE" --recno                  # adds _recno (record number)
"$TPS" export "$FILE" --nested                 # GROUPs as objects
"$TPS" export "$FILE" --blobs ./blobs          # BLOBs to files + manifest.json
"$TPS" export "$FILE" --no-memos --limit 20    # quick look

# LONG fields the dictionary declares as dates/times (never automatic)
"$TPS" export "$FILE" --clarion-date ORDDATE,SHIPDATE --clarion-time ORDTIME

# A whole application directory (every *.tps, -r for subfolders) as one
# JSON document: {"tables": [{"table", "file", "number", "schema", "rows"}]}
"$TPS" dump ./data -o dump.json
"$TPS" dump ./data --no-rows                   # schemas and counts only

# Structure check: pages, tree order, key entries vs rows, MEMO/BLOB
# completeness, value decoding. Exit status 3 when it finds errors
"$TPS" verify "$FILE"

# Low level: one page, or one row with its raw bytes
"$TPS" inspect "$FILE" --page 0
"$TPS" inspect "$FILE" -t ORDERS --record 42

# SQLite for ad-hoc queries
"$TPS" schema "$FILE" --ddl sqlite > t.sql && "$TPS" export "$FILE" -f sql >> t.sql
sqlite3 t.sqlite < t.sql
```

Global options, before or after the subcommand:

* `--encoding NAME` (`-e`): TopSpeed files do not record their code
  page. The default is `cp1252` (Windows Western). Use `cp850`/`cp437`
  for DOS-era applications, `cp932` (Japanese), `cp1250`/`cp1251`
  (Central European/Cyrillic), ... or any WHATWG label.
* `--password-file FILE` (or the `TPS_PASSWORD` environment variable):
  the `OWNER` password of an encrypted file. Never put the password on
  the command line, in the repository or in logs; keep the file `chmod
  600`. There is no password recovery -- ask the owner.
* `--recovery`: read a damaged file by scanning every page (see below).
* `--clarion-date` / `--clarion-time COLUMNS`: see "Dates and times".

Warnings go to stderr for `export`/`dump`/`schema`/`tables` and into the
`warnings` array of `info` (`diagnostics` of `verify`). Read them: each
one is a place where the data is not what the schema promises.

## Interpreting the output

* **Tables.** `info.tables[].name` is the stored table name, or the file
  name for a file's only table (Clarion stores `UNNAMED` there). In a
  superfile, export each table with `-t NAME` (or its `number`).
* **Columns.** One column per field, named by its *label* (the name
  without the `PRE:` prefix; `schema` keeps the full `name`, the
  `prefix` and the export `column`). GROUP fields are structure, not
  data: their members are columns (`--nested` keeps the hierarchy).
  Labels that occur twice are qualified with their GROUP path
  (`BILLTO.CITY`, `SHIPTO.CITY`).
* **Record numbers** (`--recno`, `_recno`) identify a row within the
  file (Clarion's `POSITION()`), but they are not a business key and a
  rebuild (TPSFIX, `BUILD`) may change them. Rows come out in
  record-number order, not key order.
* **Numbers.** BYTE/SHORT/USHORT/LONG/ULONG export as JSON integers,
  SREAL/REAL as JSON numbers with the shortest exact text. **DECIMAL**
  keeps its stored digits and scale (`12.50`, not `12.5`): parse it as a
  decimal, not a float, if exactness matters.
* **Strings.** STRING/PICTURE have trailing spaces removed; **leading
  spaces are kept**. CSTRING stops at the first NUL, PSTRING uses its
  length byte. A blank string exports as `""`.
* **DATE / TIME** fields export as `YYYY-MM-DD` / `HH:MM:SS.cc`; 0 (no
  date/time) as `null`. An impossible stored value exports as its hex
  (`"0x07e7021d"`) with a warning.
* **DIM** fields export as arrays (multi-dimensional `DIM(2,3)` arrays are
  flattened to 6 elements in storage order); a DIM'd GROUP's members
  become arrays, or with `--nested` an array of objects.
* **MEMO** columns export their text (trailing padding removed), `null`
  when the row has none. **BLOB** columns (and MEMOs with the `BINARY`
  attribute) export as `{"bytes": N}` by default; `--blobs hex|base64`
  inlines them, `--blobs DIR` writes `DIR/<table>/<column>/<recno>.bin`
  plus `DIR/<table>/manifest.json` (record, file, bytes, sha256).
  Identify image formats from the bytes (`file`), not the column name.
* **Unknown field types** export as hex strings, with a warning; nothing
  is guessed. `schema` marks PDECIMAL, BFLOAT4/8 and PICTURE
  `unverified`: their layouts come from documentation, not from real
  files -- spot-check those values against the old application.
* **Keys.** `schema.keys[]`: `unique` (no `DUP`), `optional` (`OPT`:
  rows whose key fields are all blank are left out), `nocase`,
  `primary` (`PRIMARY`), `fields[]` with `descending`, and `entries`
  (the number of key entries stored). `--ddl sqlite` turns them into
  indexes (`UNIQUE` for primary and non-`OPT` unique keys).

## Dates and times

TopSpeed `DATE`/`TIME` fields are decoded automatically. Many Clarion
applications, however, store dates and times in **LONG** fields holding
Clarion standard values (days since 1800-12-28; hundredths of a second
since midnight plus one), formatted by a picture such as `@D6` in the
dictionary or the window. Nothing in the `.tps` marks them, so tps2json
exports them as integers.

Identify them from the `.txd` (field type `LONG` with a `@D`/`@T`
picture) or from the code (`FORMAT(CUS:SINCE, @D2)`, `TODAY()`,
`CLOCK()`). Values around 70000–85000 could represent dates in
1992–2033, but a value range alone is not proof; confirm ambiguous columns
with the owner before converting. Re-export confirmed columns with
`--clarion-date COL,...` / `--clarion-time COL,...` (case-insensitive
labels). 0 becomes `null`; out-of-range values stay numbers with a warning.
Record the list in the port's notes and preserve the original extraction.

## Damaged files

`info` fails with "the page tree is damaged, rerun with --recovery" when
the tree cannot be walked. `--recovery` scans every page in the file's
page ranges instead (like TopScan): rows can then be missing, or appear
twice in old and new versions (reported as `recovery-conflicts`). Use it
to salvage data, compare its row counts with the old application, and
say in the port's notes that the data came from a recovered file.
`verify` on a healthy file reports `ok: true`; key entries pointing to
missing rows, rows missing from a non-`OPT` key, incomplete MEMOs and
out-of-order records are errors or warnings there.

## Porting workflow

When porting a Clarion application to 4D, rebuild data only in an approved
isolated target. Preserve existing data and verified independent backups
before making changes.

1. Inventory: `dump <dir> --no-rows` for every table's schema, keys and
   row counts; `verify` each file. Collect the `.txd`/`.txa` exports and
   `.clw` sources. Settle the code page first (look for mojibake in
   names and text).
2. Model: map each table and field to 4D (see
   [references/clarion-to-4d.md](references/clarion-to-4d.md)). Take
   relations from the `.txd` (`RELATION` entries) or the code; keys give
   the candidates. Decide which LONG fields are dates/times.
3. Data: `export` (or `dump`) every table with the date/time conversions
   and rebuild the port's sample data from it, preserving text verbatim
   (leading spaces included) unless there is a reason not to. Extract
   BLOBs with `--blobs DIR`.
4. Application layer: port procedures, browses and forms deliberately;
   Clarion `SET`/`NEXT`/`GET` file loops map to ORDA queries and entity
   selections, not line by line.
5. Verify: compare row counts and spot-check values per table against
   the port's seeded data, and BLOB checksums against the manifest.
6. Check dates against "today-relative" screens. Shift only an approved
   synthetic demo dataset in a separate derived copy, preserving the original
   extraction, as in `4dfmp12`.

## Limitations

* Read-only: tps2json does not modify, repair, rebuild keys or convert
  files.
* Key *values* are not exported, only definitions and entry counts; rows
  are read in record-number order, never through a key.
* Files encrypted with the Clarion 11.1 CryptoAPI option are reported as
  encrypted and cannot be read; only the legacy `OWNER` encryption is
  supported.
* MEMOs stored in separate files (`NAME()` on the MEMO pointing to
  another file) are reported in `info` warnings but not read; MEMOs
  stored in the `.tps` itself are.
* Field types outside BYTE…GROUP (e.g. future driver types) export as
  raw bytes; a definition that uses one with extra metadata bytes fails
  to parse and is reported.
