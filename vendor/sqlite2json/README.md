# sqlite2json

Read-only CLI that exports SQLite 3 databases (any extension: `.db`,
`.sqlite`, `.sqlite3`, `.db3`, `.s3db`, application files such as
`.anki2`, `.mbtiles` ...) as JSON, NDJSON, CSV or SQL, for porting
applications built on SQLite to 4D. Usage for agents is documented in the
[`4dsqlite` skill](../../4d-skills/skills/4dsqlite/SKILL.md);
`sqlite2json --help` lists every option.

```sh
cargo build --release --locked     # target/release/sqlite2json
cargo test --locked                # unit, differential, WAL, corruption and CLI tests
```

Release binaries are built by `.github/workflows/release.yml` (jobs
`sqlite2json-linux`, `sqlite2json-macos`, `sqlite2json-windows`) and
provisioned by the `4dtools` skill into `tools/4dsqlite/`.

## Design

Two independent readers behind one interface (`backend::Backend`):

* **engine** (default): the SQLite library, compiled into the binary from
  the amalgamation bundled by `rusqlite` (no system `libsqlite3`, so the
  version is fixed and known: `info.read.sqliteVersion`). It is the
  reference for what SQLite itself returns.
* **raw**: a parser of the documented file format written in Rust, with
  no SQLite code. It reads files the engine refuses (bad header fields,
  damaged pages, malformed schema rows), skips the damaged parts with a
  precise location instead of failing the whole table, and is the second
  opinion for `verify`.

`auto` uses the engine and falls back to the raw parser when the engine
cannot open the file. Both produce the same `model::Schema` and the same
row values, so every output format is written by shared code.

Crates: `rusqlite` (bundled SQLite), `clap`, `serde_json`, `encoding_rs`.
The file format is fixed-offset big-endian structures plus varints, so
the raw parser reads it with bounds-checked slice accessors rather than a
parser-combinator library (as `px2json` and `tps2json` do); nothing is
transmuted, and every offset, length, page number and count read from the
file is checked before use. The raw parser contains no `unsafe` code.

| Module | Role |
|---|---|
| `detect.rs` | Signature, the 100-byte header (validation, warnings), `-wal` / `-shm` / `-journal` sidecars, hot-journal detection, reasons a file is not SQLite (WAL or journal opened by mistake, SQLite 2, encrypted-looking) |
| `backend.rs` | Options, the `Backend` trait, opening (`auto` fallback, stdin through a private copy), scan statistics |
| `engine.rs` | Opening strategy (below), schema through `sqlite_schema` and `pragma_*` table-valued functions, row scans, `integrity_check` |
| `raw/pager.rs` | Pages from the main file with a committed-WAL overlay; lock-byte page |
| `raw/wal.rs` | WAL header, salts, cumulative checksums, commit frames, the committed snapshot |
| `raw/btree.rs` | Page headers, cell pointers, freeblocks, local payload size, overflow chains, an iterative B-tree walker (depth, page, payload and cycle limits) |
| `raw/record.rs`, `raw/varint.rs` | Record header and serial types; varints |
| `raw/schema.rs` | `sqlite_schema` read from page 1, autoindex mapping, `sqlite_sequence` |
| `raw/mod.rs` | The raw backend: row decoding with column affinity, defaults for rows written before `ALTER TABLE ADD COLUMN`, WITHOUT ROWID record layout |
| `raw/verify.rs` | Structural checks: WAL, every B-tree, every record, index entry counts, overflow chains, freelist, pointer-map and lock-byte pages, page accounting |
| `sqlparse.rs` | Tokenizer and the parts of `CREATE TABLE` / `CREATE INDEX` / `CREATE VIRTUAL TABLE` the raw backend needs (it has no SQLite to ask) |
| `model.rs` | Schema and value types shared by both backends |
| `text.rs` | UTF-8 / UTF-16le / UTF-16be decoding with a lossy, strict or preserve policy, a legacy fallback encoding, hex / base64, BLOB format sniffing |
| `output.rs` | info / schema / rows (JSON, NDJSON, CSV, SQL), BLOB files, the extraction report |
| `profile.rs` | Per-column storage-class statistics |

### Opening a database without changing it

* No WAL: `file:...?mode=ro&immutable=1`. SQLite takes no locks and
  creates no files.
* A `-wal` file: SQLite cannot read a WAL database read-only without a
  `-shm` file it may create, so the database and its WAL are copied into a
  private temporary directory, opened there and read in one transaction
  (`--in-place` reads beside the original instead, with `mode=ro`).
* A possibly hot rollback journal: SQLite would roll it back on open,
  which writes the database. By default it is not applied (the file is
  read immutably and a warning says the content may be mid-transaction);
  `--recover-journal` copies both files and lets SQLite roll back the copy.
* Every connection is `query_only`, with `SQLITE_DBCONFIG_DEFENSIVE` on
  and `trusted_schema` off. Source files and directories are never
  written, which `tests/wal.rs` checks byte for byte and by listing the
  directory.

## Format notes

Source: the [SQLite database file format](https://www.sqlite.org/fileformat2.html)
and [WAL format](https://www.sqlite.org/walformat.html) documents. Where
SQLite's behaviour goes beyond them, the rule below was settled against
the engine by differential tests.

* **Header.** Page size at offset 16 (value 1 = 65536), usable size =
  page size − reserved bytes (≥ 480), in-header page count valid only when
  the version-valid-for number equals the change counter (otherwise the
  file size is used), text encoding 1/2/3, read/write versions 1 (rollback)
  or 2 (WAL). Every field is validated; out-of-range values are warnings
  or errors in `info.header` / `warnings`.
* **Pages.** Page 1 holds the header in its first 100 bytes. B-tree page
  types 0x02, 0x05, 0x0A, 0x0D; the lock-byte page (the page holding file
  offset 2^30) is never part of a tree. Local payload: X = U − 35 for
  table leaves, X = (U − 12) × 64 / 255 − 23 for index pages, M = (U − 12)
  × 32 / 255 − 23, K = M + (P − M) mod (U − 4).
* **Records.** Serial types 0–9 and 12+; 10 and 11 are reserved and
  reported as invalid. A record with fewer fields than the table has
  columns was written before `ALTER TABLE ADD COLUMN`: the missing values
  are the column's `DEFAULT` literal (or NULL).
* **Affinity on read.** In a REAL-affinity column SQLite stores integral
  values as integers to save space; they are read back as REAL
  (`7.0`), as the engine does.
* **Rowid alias.** A single-column `INTEGER PRIMARY KEY` (exact type name,
  not `INT`, not `... PRIMARY KEY DESC` in a column definition) is the
  rowid; the record holds NULL in its place. If `rowid`, `oid` and
  `_rowid_` are all column names, the engine cannot address the rowid and
  `_rowid` is not exported.
* **WITHOUT ROWID** tables are stored as index B-trees whose records hold
  the primary key columns first, then the other columns in table order;
  their primary key columns are implicitly NOT NULL.
* **Generated columns.** STORED ones are in the record; VIRTUAL ones are
  not, so the raw backend exports them as NULL with a warning (the engine
  computes them).
* **WAL.** Magic 0x377f0682 / 0x377f0683 (the low bit selects big-endian
  checksums). The valid log ends at the first frame with different salts
  or a checksum mismatch (cumulative over all frames); the snapshot is
  every frame up to the last valid commit frame, latest frame per page,
  pages beyond the committed database size dropped. Uncommitted frames are
  counted, never applied. The `-shm` file is not read: it is only an index
  derived from the WAL, which is re-scanned instead.
* **Text** is UTF-8 or UTF-16 as the header says; there is no per-value
  encoding. Bytes that are not valid in that encoding are replaced
  (default), kept as `{"invalid", "raw"}` (`--text preserve`), or abort
  the read (`--text strict`). `--fallback-encoding cp932` decodes
  non-UTF-8 TEXT written by legacy applications that ignored the header.

## Output conventions

* Integers stay integers, including values beyond 2^53 (JSON numbers with
  all digits; `profile` counts them). REAL values keep a decimal point
  (`7.0`); infinities are `{"real": "Infinity"}` / `"-Infinity"` (NaN
  cannot be stored).
* BLOBs: `{"bytes": N, "format": "png"}` by default in JSON; hex in CSV;
  `X'..'` literals in SQL; `--blobs hex|base64|DIR` includes the content,
  DIR writes `<DIR>/<table>/<column>/<rowid>.<ext>` and puts the relative
  path in the row.
* Table and column names are used as-is in JSON keys; in file names they
  are sanitized (`/`, `:`, control characters, Windows reserved names) with
  a short hash suffix when that changed them, so two tables never write
  to the same file.
* SQL output quotes every identifier, writes TEXT containing NUL as
  `CAST(X'..' AS TEXT)`, and omits generated columns from `INSERT`.
* Exit codes: `0` complete; `1` error; `2` output written but incomplete
  (rows skipped, a table that failed, a limit reached) or a `verify`
  problem.

## Not implemented

Writing, repairing or vacuuming databases; encrypted databases
(SEE, SQLCipher, ...: detected as "not SQLite, possibly encrypted");
SQLite 2 files (detected, not read); reading through the `-shm` index;
virtual tables whose module is not compiled in (FTS3/4/5 and R*Tree
are; others are reported and skipped by the engine, and the raw backend
exports their shadow tables with `--include-internal`); evaluating
VIRTUAL generated columns in the raw backend; recovering deleted rows
from freeblocks or free pages (the freelist is checked, not mined);
`sqlite_stat*` interpretation (exported as internal tables on request).

## Verification

* **Differential tests** (`tests/differential.rs`): fixtures built with the
  bundled SQLite are read by both backends and compared value by value,
  with their schemas: empty databases, every storage class and edge
  integers, overflow chains at every page size from 512 to 65536, a
  30,000-row multi-level tree, WITHOUT ROWID, STRICT, generated columns,
  AUTOINCREMENT, composite and DESC keys, partial and expression indexes,
  foreign keys, `ALTER TABLE ADD/RENAME/DROP COLUMN`, UTF-16le/be
  databases, auto-vacuum with a freelist, FTS5 and R*Tree tables, REAL
  affinity.
* **WAL tests** (`tests/wal.rs`): copies taken while the writer is still
  open, with several commits and rewritten pages, uncommitted frames, a
  truncated last frame, a corrupted checksum, a wrong salt, a damaged
  header, a checkpointed and a missing WAL, a hot rollback journal; both
  backends must agree with what SQLite reads, and source files must not
  change.
* **Corruption tests** (`tests/corruption.rs`): targeted damage (truncated
  file and invalid headers, a child pointer out of range and a B-tree
  cycle, a cell offset out of the page, a reserved serial type, a broken
  overflow chain and freelist, a payload over `--max-payload`) and random
  mutation runs over a database (2,000 variants in release builds, 600 in
  debug) and a WAL: the raw backend must never panic, loop or allocate
  without bound, and must report every skip.
* **CLI tests** (`tests/cli.rs`): every command and format, the SQL dump
  re-imported into SQLite and compared, BLOB files, refusal to overwrite
  the database or its sidecars, exit codes.
