# px2json

Read-only CLI that exports Borland Paradox tables (`.DB` with their `.MB`
memo/BLOB files; Paradox 3.0 to 7 and the BDE) as JSON, NDJSON, CSV or
SQL, for porting Paradox, Delphi and C++Builder applications. Usage for
agents is documented in the
[`4dparadox` skill](../../4d-skills/skills/4dparadox/SKILL.md);
`px2json --help` lists every option.

```sh
cargo build --release --locked     # target/release/px2json
cargo test --locked                # unit + end-to-end tests
```

Release binaries are built by `.github/workflows/release.yml` (jobs
`px2json-linux`, `px2json-macos`, `px2json-windows`) and provisioned by
the `4dtools` skill into `tools/4dparadox/`.

## Design

Pure Rust, no C dependencies, four crates (`clap`, `serde_json`,
`encoding_rs`, `yore`). The format is fixed-offset little-endian
structures, so it is read with bounds-checked slice accessors rather than
a parser-combinator library; nothing is transmuted and every offset,
length and block number from the file is checked before use. The
`.DB` file is read block by block and rows are streamed to the output, so
memory use does not grow with the table.

| Module | Role |
|---|---|
| `header.rs` | Fixed header, Paradox 4+ data header, field descriptors, table and field names; version detection; schema validation (field widths must add up to the record size) |
| `table.rs` | Opening a table, associated files, code page, walking the block chain (cycle and bounds checks, `--recover`), record decoding |
| `value.rs` | Field value decoding; blank vs. zero |
| `blob.rs` | BLOB trailers and `.MB` blocks (inline, type 2, type 3, Graphic prefix) |
| `crypt.rs` | Descrambling encrypted tables and `.MB` files |
| `encoding.rs` | Code pages (DOS/Windows single-byte via `yore`, CJK and UTF-8 via `encoding_rs`) |
| `output.rs` | info / schema / rows (JSON, NDJSON, CSV, SQL) / SQLite DDL |

## Format notes

Sources: Randy Beck, *The PARADOX File Structure* (in
[serbod/DBReader](https://github.com/serbod/DBReader/blob/main/docs/paradox.txt));
the [pxlib](https://pxlib.sourceforge.net/) C library (read through the
copy vendored by [Rparadox](https://github.com/celebithil/Rparadox)).
Where they disagree, the behaviour below was settled against real tables.

* **Version.** Byte `0x39` (not `0x36` as some summaries say): 3 = 3.0,
  4 = 3.5, 5..9 = 4.x, 10..11 = 5.x, 12 = 7. Nothing newer is known
  after 12 (Beck knows of no change after Paradox 7; Paradox 8/9 tables
  have not been checked here); 13..15 are read with the Paradox 7 layout
  and a warning. Table types: 0 keyed `.DB`, 2 unkeyed
  `.DB`; 1 and 3..8 are index files.
* **Header layout.** Descriptors start at `0x78` for 4.0+ data files (a
  second header at `0x58..0x78` holds the code page at `0x6A` and
  `encryption2` at `0x5C`), at `0x58` before. Then 4 + 4 × fields bytes of
  run-time pointers, the table name (79 bytes; 261 from version 12), the
  ASCIIZ field names, an undocumented `cryptInfo` area (encrypted tables),
  2 bytes per field and the ASCIIZ sort order (`ascii`, `intl850`,
  `ANSIINTL`...).
* **Block size** = `maxTableSize` (`0x05`) × 1 KB. Beck lists 1..4; pxlib
  accepts 1..32 (the BDE offers larger blocks for level 7 tables). Accepted
  here: 1..32, with a warning for values other than 1, 2, 3, 4, 8, 16, 32.
* **Data block header** = next block, **previous block** (Beck: "block
  number"; pxlib and the files: the predecessor in the chain), and
  `addDataSize` (`records = addDataSize / recordSize + 1`, negative =
  empty). Blocks are numbered from 1 at `headerSize`. Table order is the
  chain from `firstBlock` (`0x0E`), which for keyed tables is primary key
  order; it need not be file order.
* **Deleted records** have no flag: Paradox compacts the block, so the
  slack after the last live record may hold stale copies of deleted *or
  moved* records (`--deleted include|only` exports them, unreliable by
  nature).
* **Values** are big-endian with the sign bit inverted; all-zero is blank.
  Short/Long/Autoincrement: integers. Number/Money: IEEE doubles (negative
  values have every bit inverted). Money is a double, not a fixed-point
  number, so it is exported like Number. Date: day count, 1 =
  0001-01-01 (proleptic Gregorian, Delphi's `TTimeStamp.Date`; Beck's
  "days since Jan-0-0000" is off by the definition of day 0). Time:
  milliseconds since midnight. Timestamp: a double, milliseconds since day
  0 of the Date count. Logical: 0x80/0x81. BCD: 17 bytes, byte 0 = sign
  (bit 7 set = positive), bit 6 set when not blank, scale (bits 0..5);
  then 32 digit nibbles, inverted for negative values. A blank BCD is the
  scale byte alone (`06 00 ...`), which pxlib decodes as `-??????`.
  Bytes: raw. pxlib reports blank Number/Money/Timestamp as 0; px2json
  reports them as blank.
* **BLOBs**: see the comment at the top of `blob.rs`. Type 2 blocks hold
  one value, type 3 blocks up to 64 values in 16-byte units; Graphic
  values carry an 8-byte prefix counted in their length (checked in type 2
  blocks; for a Graphic in a type 3 slot the same prefix is assumed, which
  pxlib does not do and no real file has confirmed). Formatted Memo
  content is exported as bytes: its rich-text layout is not decoded.
* **Encryption.** The 32-bit value at `0x25` (or `0x5C` when `0x25` holds
  0xFF00FF00) is a checksum of the password, and its low 16 bits key a
  table-driven scrambling of each 256-byte chunk of the data blocks and of
  the `.MB` file; the header itself is not encrypted. So encrypted tables
  are read without the password, as pxlib does. Auxiliary passwords
  (field-level rights) are not interpreted.
* **Code page** at `0x6A` for 4.0+ tables (437, 850, 852, 866, 1252, 932
  ...). Paradox 3.x records none (decoded as cp437 with a warning), and
  some later tables hold 0 (cp1252 with a warning). Field names use the
  table's code page too.

## Not implemented

Writing, repairing or re-indexing tables; reading records through `.PX`
or secondary indexes (index files are only listed, with the field names
their headers carry); `.VAL` validity checks, lookups and referential
integrity (the file is reported, not decoded); `.TV`/`.FAM` and other
Database Desktop files; Formatted Memo text extraction; strict / raw
text-decoding modes (invalid bytes are replaced and reported as warnings).

## Verification

Besides the synthetic fixtures in `tests/` (every field type, blanks,
negative values, chain order, empty blocks, slack records, cycles and
truncation with `--recover`, inline / type 2 / type 3 / Graphic BLOBs, a
missing `.MB`, an encrypted 200-record table with its `.MB`, CP932 names
and text, Paradox 3 layout, directory batches with a non-Paradox `.db`),
the tool was compared value by value against pxlib on the public sample
tables shipped with Rparadox: Paradox 3.5, 4 and 7 tables in cp437, cp850,
cp866 and cp1252, keyed and unkeyed, Memo BLOBs in type 3 blocks and
Graphic BLOBs in type 2 blocks, and the encrypted variants with their `.MB` files (all
values identical, apart from the blank handling above). A mutation run
(1,800 corrupted variants of those files) produced no crash. Those sample
files are not redistributed here.
