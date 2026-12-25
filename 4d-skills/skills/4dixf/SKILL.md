---
name: 4dixf
description: >
  Read IBM PC/IXF files (.ixf, written by Db2 EXPORT ... OF IXF, Db2
  Control Center / Data Studio exports and other IBM tools) with the
  ixf2json CLI, without Db2: table and column definitions (Db2 types,
  nullability, primary key, code pages), Db2 index records, rows as JSON,
  NDJSON, CSV or SQL, external LOB files (lobsinfile) and XML files, and
  read-only consistency checks. Use when porting a Db2 application or
  database to 4D from IXF exports, surveying an inherited project that
  ships .ixf files, or verifying that a port's schema and seeded data
  match the original.
---

# IBM PC/IXF Files (ixf2json)

## Scope

This skill covers PC/IXF files found in or beside a 4D project:

* `*.ixf` files in the PC version of the Integrated Exchange Format
  (format version `0002`), as written by `EXPORT TO file.ixf OF IXF` in
  Db2 for Linux, UNIX and Windows, and by tools built on it (Control
  Center, Data Studio, `db2move ... export`, which writes `tabN.ixf`
  files plus a `db2move.lst` index)
* the files an IXF export refers to: LOB files (`file.001.lob`, written
  with `LOBS TO ... MODIFIED BY lobsinfile`) and XML files
  (`file.001.xml`)

One IXF file holds one table. It is **not** the System/370 IXF format,
and it is not a database: it is an export. ixf2json reads it without any
Db2 software. It does **not** cover 4D artifacts; use the owning skill for
those (`4dcatalog`, `4dform`, ...). Files are only read: ixf2json never
writes or modifies them.

Other files in a Db2 export or project:

* `db2move.lst` (plain text): which `tabN.ixf` holds which
  `"SCHEMA"."TABLE"` -- read it first in a `db2move` export.
* `db2look` output (`.ddl`/`.sql`, plain text): the full DDL --
  constraints, foreign keys, check constraints, triggers, views,
  sequences. IXF files carry neither foreign keys nor triggers, so ask
  for a `db2look -d DB -e -a -x` output when it is not present.
* `DEL` (`.del`) and `ASC` exports are plain delimited/positional text;
  read them directly with their DDL.

## Why

When the original export files are available, they are authoritative. Do
not reconstruct the schema or sample data from screenshots, reports or
guesswork: extract them, then verify the port against the extraction.
The IXF file has the column definitions and the primary key; Db2 also
writes its indexes into it (application records). Relations live in the
database's foreign keys (`db2look`) and the application code.

## Tool

`ixf2json` is maintained in this repository (`vendor/ixf2json`, MIT), a
pure-Rust CLI with no C dependencies. It is built by the release
workflow into self-contained `ixf2json-<platform>-<arch>.tar.xz` assets
(macOS/Linux arm64+x64, Windows x64). Provision it through `4dtools`
(destination `tools/4dixf/`; ARM64 Windows is not built):

```sh
tools/4dixf/ixf2json --version    # ixf2json 0.1.0
```

If `4dtools` reports no matching release asset for this machine, build
from source only with explicit user authorization and after the
[4dtools](../4dtools/SKILL.md) provenance and collision checks.
The historical commands below can overwrite a binary;
do not execute them as written. Use an isolated build and preserve existing
files.

```sh
cd vendor/ixf2json   # in a clone of the skills repository
cargo build --release --locked
cp target/release/ixf2json <project>/tools/4dixf/
```

Requires a Rust toolchain (1.85 or later).

The surveyed `.ixf` files usually belong to the client. Establish permission
before publication; `.gitignore` does not untrack committed files. Inspect
tracked paths and obtain explicit approval before untracking. Attribute the
original author where appropriate without implying endorsement.

## Usage

Use a private scratch directory and follow
[safe data-reader exports](../4dtools/SKILL.md#safe-data-reader-exports).

```sh
IXF="$PROJECT_ROOT/tools/4dixf/ixf2json"

# Summary (reads the whole file): format version, product, creation date,
# code pages, table record, column count, D records per row, rows,
# NULL/invalid counts, LOB/XML references, application records, warnings
"$IXF" info "$FILE"

# Columns: name, Db2 type (DECIMAL(9,2), VARCHAR(40) FOR BIT DATA ...),
# IXF type code, nullable, default, keyPosition, code pages and encoding;
# primaryKey; Db2 indexes (name, unique, columns with ASC/DESC)
"$IXF" schema "$FILE"
"$IXF" schema "$FILE" --ddl sqlite            # CREATE TABLE + CREATE INDEX

# Rows, in file order
"$IXF" export "$FILE"                         # JSON array of objects
"$IXF" export "$FILE" -f ndjson               # one object per line (alias: jsonl)
"$IXF" export "$FILE" -f csv -o table.csv     # RFC 4180, header row
"$IXF" export "$FILE" -f csv --null '\N' --delimiter ';'
"$IXF" export "$FILE" -f sql                  # INSERT statements
"$IXF" export "$FILE" --trim                  # strip CHAR/GRAPHIC padding
"$IXF" export "$FILE" --recno --location      # adds _recno, _offset
"$IXF" export "$FILE" --blobs ./blobs         # BLOBs to files, referenced by path
"$IXF" export "$FILE" --blobs base64          # or inline (hex|base64)
"$IXF" export "$FILE" --limit 20              # first rows only
cat "$FILE" | "$IXF" export - -f jsonl        # standard input

# LOB / XML files elsewhere than beside the .ixf file
"$IXF" export "$FILE" --resource-dir ./lobs
"$IXF" export "$FILE" --no-resolve            # keep the references only

# A whole export directory (db2move)
"$IXF" export ./export -f jsonl -o ./out      # one file per .ixf + JSON report on stdout
"$IXF" dump ./export --no-rows                # schemas, indexes and info only (-r: subfolders)

# Consistency check (read-only); exit code 2 when a check fails
"$IXF" verify "$FILE"

# Physical records, for diagnosis and bug reports
"$IXF" records "$FILE"                        # offset, length, type, details
"$IXF" records "$FILE" --json --raw
```

Global options, before or after the subcommand: `--encoding NAME` (`-e`)
for character data and names (`ibm-943`, `cp1252`, `utf-8`, `euc-jp`,
...), `--graphic-encoding NAME` for GRAPHIC/VARGRAPHIC/DBCLOB data
(`utf-16be`, `ibm-941`), `--float-order auto|little|big`,
`--resource-dir DIR`, `--no-resolve`, `--max-lob-size BYTES`, `--trim`.

Exit codes: `0` success; `1` error (not a PC/IXF file, unreadable
heading records, bad option); `2` the output was written but is
**incomplete or lossy** (truncated file, rows with missing D records,
values that could not be decoded, types or code pages that are not
supported, LOB/XML references that could not be resolved, files that
failed in a directory run) or `verify` found a problem. Never treat exit
code 2 as success. Warnings go to stderr for `export`, and into the
`warnings` array of `info`, `dump` and `verify`: read them -- each one is
a place where the data is not what the schema promises.

## Interpreting the output

* **Names.** `table` is the table name, `schema` its schema (Db2
  "creator"/qualifier). Column names are exported exactly as stored
  (Db2 folds unquoted names to upper case: `CUSTNO`). Names are decoded
  with the header's code page; `rawName` (hex) appears when they are not
  ASCII.
* **Code pages.** Each character column records a single-byte and a
  double-byte code page (`codePage.sbcs`/`dbcs`). 1208/1200 is UTF-8 (a
  Unicode database); 943/941 (or 932, 897/301) is Japanese Shift-JIS,
  decoded as Windows-31J (NEC/IBM extensions included); 954 is EUC-JP;
  1252, 850, 437, 819 ... are Western single-byte pages. A column with
  both code pages 0 is **FOR BIT DATA**: binary, exported as hex
  (`{"bytes": 16, "hex": "..."}`; `--binary base64`). EBCDIC and other
  unknown code pages are never guessed: values come out as
  `{"invalid": "unsupported code page 37/0", "raw": ...}` and `--encoding`
  names the right one. Text that is not valid in its code page comes out
  as `{"invalid": ..., "text": <with U+FFFD>, "raw": ...}`.
* **NULL** is real SQL NULL: `null` in JSON and SQL, the `--null` text in
  CSV (empty by default, which an empty string also produces unless the
  consumer reads quoting -- pass `--null '\N'` when the difference
  matters). Only nullable columns can hold NULL.
* **CHAR/GRAPHIC** values are fixed-length and padded with blanks in the
  file; they are exported as stored unless `--trim` is given. VARCHAR
  values are never trimmed.
* **Numbers.** SMALLINT/INTEGER/BIGINT are exact integers. **DECIMAL** is
  exact, exported with its declared scale (`12345.67`, `0.00`): JSON
  numbers keep every digit, but parse them as decimals, not doubles, when
  exactness matters (DECIMAL(31) holds 31 digits). REAL/DOUBLE export as
  the shortest decimal that round-trips; NaN and infinities as the
  strings `"NaN"`, `"Infinity"`, `"-Infinity"`. **DECFLOAT** is exported
  exactly but its decoding is not yet verified against Db2 output: a
  warning says so; spot-check a few values against the source.
* **Floating-point byte order.** The byte order of FLOAT in PC/IXF is
  not settled from the documentation available here, so `--float-order
  auto` decides per column from the first value that is plausible in
  one order only (business values between 1e-30 and 1e30), and `schema`
  shows `byteOrder` (`little-endian (detected)` ...). A warning appears
  when values look wrong in the chosen order; then re-run with
  `--float-order big` or `little`. Plausibility is not proof: compare
  representative values with the source, retain raw data and report the
  byte order as unresolved if it cannot be confirmed.
* **DATE** exports as `YYYY-MM-DD`, **TIME** as `HH:MM:SS`, **TIMESTAMP**
  as `YYYY-MM-DDTHH:MM:SS.ffffff` (as many fraction digits as stored; no
  time zone). Values that are not valid dates come out as
  `{"invalid": ..., "text": "2024-13-01", ...}`.
* **LOBs.** BLOB/CLOB/DBCLOB values are either inline (exported without
  `lobsinfile`, in which case Db2 may truncate long LOBs -- compare
  `lobLength` in the schema with the longest exported value) or in LOB files
  referred to by a *LOB location specifier* `file.001.lob.<offset>.<length>/`.
  CLOB/DBCLOB text is resolved and exported as a string; BLOBs as
  `{"bytes": N, "lls": ..., "file": "file.001.lob", ...}` plus content
  with `--blobs hex|base64`, or written to
  `<DIR>/<table>/<column>/<recno>.<ext>` with `--blobs DIR` (`path` in the
  JSON; images are recognised: png, jpg, gif, bmp, tif, pdf ...). A
  reference that cannot be resolved stays a reference with a `problem`
  and the exit code is 2; nothing is replaced by empty content.
* **XML** columns hold an *XML data specifier* (`<XDS FIL='x.001.xml'
  OFF='0' LEN='144' SCH='S.N' />`); the document is read from the XML
  file and exported as a string. `--no-resolve` keeps the specifier.
* **Resource files** are looked up only in the resource directory (the
  `.ixf` file's directory by default): a reference naming a path, `..`,
  an absolute path or a symbolic link leading outside is refused.
* **Primary key.** `schema.primaryKey` lists the key columns in key order
  (from each column's key position); `primaryKeyName` is the
  constraint name.
* **Indexes.** Db2 writes one application record per index; `schema`
  shows them (`unique`, `primaryKey`, columns with `ASC`/`DESC`) and
  `--ddl sqlite` turns them into `CREATE INDEX`. The record layout is
  checked for consistency before use; an index record that does not
  match is reported and kept as raw data.
* **Rows across D records.** A wide row is stored in several D records
  (`info.dataRecordsPerRow`); ixf2json reassembles them. A row with
  missing D records is exported with `"_incomplete": true` and its
  missing columns as `invalid`; stray continuation records are skipped
  with a warning.

## Damaged files

`verify` checks the header and table record, record/column/heading
counts, the column layout (positions, overlaps, D record identifiers),
every record length, the D record size limit, row assembly, every value,
and every LOB/XML reference, and reports each check. A truncated file is
read up to the last complete record: `export` writes those rows, warns
`OUTPUT IS INCOMPLETE` and exits with 2. `records` lists the physical
records and stops with `ERROR` where the structure breaks -- include its
output (and `info`) when reporting a problem.

## Porting workflow

When porting a Db2 database or application to 4D from IXF exports, rebuild
data only in an approved isolated target. Preserve existing data and verified
independent backups before making changes.

1. Inventory: `dump <dir> --no-rows` for every table's columns, primary
   key, indexes, row counts and warnings; `verify` each file. Map
   `tabN.ixf` to table names with `db2move.lst` (or `info.table`). Settle
   the code page first (`info.codePage`, `schema.columns[].codePage`).
   Ask for `db2look` DDL for foreign keys, check constraints, defaults,
   identity columns, sequences, views and triggers.
2. Model: map each table to a 4D table and each column to a 4D field (see
   [references/ixf-to-4d.md](references/ixf-to-4d.md)). Port the
   primary key and the indexes, and the relations from the foreign keys.
3. Data: `export` every table (`--blobs DIR` when there are BLOBs; give
   `--resource-dir` when the LOB/XML files are elsewhere) and rebuild the
   port's sample data from it, preserving text and CHAR padding by default.
   Use `--trim` only after confirming that removing padding is acceptable.
4. Application layer: port SQL and stored procedures deliberately (to
   ORDA queries and methods), not statement by statement.
5. Verify: compare row counts and spot-check values per table against
   the port's seeded data.
6. Check dates against "today-relative" screens. Shift only an approved
   synthetic demo dataset in a separate derived copy, preserving the original
   extraction, as in `4dfmp12`.

## Limitations

* Read-only: ixf2json does not write or import IXF files.
* Verified against synthetic files built from the PC/IXF record layouts,
  not yet against files exported by a real Db2: the record envelope,
  heading records, integers, DECIMAL, character data and row assembly
  follow the documented layout; FLOAT byte order (detected per column),
  DECFLOAT, DBCLOB length units and the Db2 index record layout are the
  least certain parts. Report discrepancies with `records --json --raw`
  output.
* Db2 application records other than indexes (hierarchy, subtable,
  identity, SQLCA ...) are listed with their identifier and subtype
  letter, not decoded. Typed tables and hierarchies are not reassembled.
* BOOLEAN, ARRAY/structured types and other type codes not in the
  registry come out as `{"unsupported": code, "raw": hex}` (exit code 2).
* EBCDIC and other unlisted code pages are not decoded (raw bytes,
  `--encoding` to override).
* The System/370 IXF variant and the Db2 for z/OS UNLOAD formats are not
  supported.
