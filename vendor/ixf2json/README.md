# ixf2json

Read-only CLI that reads IBM PC/IXF files (`EXPORT ... OF IXF` in Db2 for
Linux, UNIX and Windows, `db2move`, Control Center / Data Studio) without
any Db2 software and exports their table and column definitions, Db2
index records and rows as JSON, NDJSON, CSV or SQL, for porting Db2
databases and applications. Usage for agents is documented in the
[`4dixf` skill](../../4d-skills/skills/4dixf/SKILL.md);
`ixf2json --help` lists every option. The record layouts, the type
registry and the verification status of each part are in
[FORMAT.md](FORMAT.md).

```sh
cargo build --release --locked     # target/release/ixf2json
cargo test --locked                # unit + end-to-end tests + mutation run
```

Release binaries are built by `.github/workflows/release.yml` (jobs
`ixf2json-linux`, `ixf2json-macos`, `ixf2json-windows`) and provisioned
by the `4dtools` skill into `tools/4dixf/`.

## Commands

| Command | Reads | Output |
|---|---|---|
| `info FILE` | whole file | format, product, code pages, table record, counts, LOB/XML, application records, warnings |
| `schema FILE [--ddl sqlite]` | heading records only | columns (Db2 type, IXF code, nullability, key position, code pages), primary key, Db2 indexes; or `CREATE TABLE` / `CREATE INDEX` |
| `export PATH` | whole file, streamed | rows as JSON / NDJSON / CSV / SQL; a directory exports every `.ixf` file |
| `dump PATHS...` | whole files | one JSON document: schema, indexes, rows and info per file |
| `verify FILE` | whole file | named checks, exit code 2 on failure |
| `records FILE` | record envelopes only | offset, length, type and details of every physical record |

`FILE` may be `-` (standard input) for `info`, `schema`, `export` and
`records`. Exit codes: 0 success, 1 error, 2 output written but
incomplete or lossy (or `verify` failed).

## Design

Pure Rust, no C dependencies, four crates (`clap`, `serde_json` with
`arbitrary_precision` so exact decimals stay exact, `encoding_rs`,
`yore`). The layered structure follows the specification this tool was
written from:

| Module | Role |
|---|---|
| `record.rs` | Record envelope: 6-digit length indicator, type byte, bounded body; truncation and garbage detection. Record boundaries come only from validated lengths. |
| `ixf.rs` | H, T and C records; schema checks (counts, positions, overlaps, D record identifiers); the streaming walk over D records and the **logical-row assembler** (rows spanning several D records, missing or stray records); column decoding dispatch; LOB/XML resolution |
| `application.rs` | A records: identifier and raw data always kept; Db2 index records decoded when self-consistent |
| `types.rs` | IXF type-code registry |
| `value.rs` | Integer, packed DECIMAL, FLOAT, DATE/TIME/TIMESTAMP and text decoders; values never pass through `f64` unless they are floats |
| `decfloat.rs` | DECFLOAT (IEEE 754 decimal64/128, DPD) |
| `encoding.rs` | IBM CPGID -> encoding (single-byte, mixed SBCS/DBCS, pure DBCS graphic, UTF-8/UTF-16) |
| `lob.rs` | LOB location specifiers, XML data specifiers, confined file resolution |
| `output.rs` | info / schema / rows (JSON, NDJSON, CSV, SQL) / SQLite DDL |

Deviations from the specification, and why:

* **Name.** The specification calls the tool `ixf-extract`; it is
  `ixf2json` here, like the repository's other readers (`px2json`,
  `tps2json`, `dbf2json`), so that the skills and `4dtools` treat them
  alike. Likewise `dump` is the multi-file JSON dump those tools have, and
  the specification's diagnostic record dump is `records`.
* **No parser-combinator crate.** PC/IXF records are fixed-width ASCII
  fields inside already-bounded records; a bounds-checked field cursor
  (`record::Fields`) does that job with no dependency, and the record
  reader alone decides record boundaries, so no parser can read into the
  next record. (`winnow` was the recommended option, `nom` the
  alternative; neither adds safety here.)
* **No `chrono`, `rust_decimal`, `base64`, `csv` crates.** Dates are
  validated and reformatted as text, DECIMAL is converted digit by digit
  to an exact string (31 digits exceed `rust_decimal` anyway), and the
  CSV and base64 writers are a few lines each, as in the sibling tools.

Memory does not grow with the file: records are read one at a time (at
most 999,999 bytes by construction of the length indicator), a row is
emitted as soon as its last D record arrives, and JSON arrays are written
incrementally. 2 million rows (138 MB) export in about 1.5 s with a peak
of 13 MB. BLOBs in LOB files are copied to `--blobs DIR` without being
loaded; LOB/XML values read into memory are capped by `--max-lob-size`.

## Not implemented

Writing IXF files or importing into Db2; the System/370 IXF variant; Db2
application records other than indexes (listed, not decoded); typed-table
hierarchies; BOOLEAN, ARRAY and structured types (exported as raw bytes);
EBCDIC code pages (raw bytes; `--encoding` overrides).

## Verification

The test suite builds IXF files from the documented record layouts
(`tests/fixture/mod.rs`) and reads them back through the binary: every
supported type with values, NULLs, zeros and negatives; 31-digit
DECIMALs; CHAR padding and `--trim`; UTF-8, UTF-16 graphic, Shift-JIS
(including NEC extensions) names and data; FOR BIT DATA; unsupported code
pages and types; rows spread over three D records, missing and stray D
records; application records between rows; Db2 index records; truncated
files; inline LOBs; LOB location specifiers (CLOB text, BLOB to hex /
base64 / files, NULL LOBs, missing files, `--resource-dir`,
`--no-resolve`); XML data specifiers; path traversal, absolute paths and
symbolic links out of the resource directory; FLOAT byte-order detection;
NaN and infinities; malformed lengths, sign nibbles, dates and null
indicators; standard input; directory export and dump. A mutation run
(3,000 corrupted variants of a file using every feature, in `cargo
test`) produces no panic.

**Not yet verified against files exported by a real Db2.** IBM's
documentation could not be consulted while writing this tool; the
layouts come from the PC/IXF reference as summarised in the
specification and were cross-checked with an independent open-source
reader (db2ixf, for field widths only). [FORMAT.md](FORMAT.md) lists the parts that are certain and the
ones that need a real export to confirm (FLOAT byte order, DECFLOAT,
DBCLOB length units, the Db2 index record, the XML type code), and how
to produce the fixtures.
