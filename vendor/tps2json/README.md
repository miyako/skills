# tps2json

Read-only CLI that reads Clarion TopSpeed database files (`.tps`) --
every table a file holds, their field, MEMO/BLOB and key definitions,
rows and MEMO/BLOB values -- and exports them as JSON, NDJSON, CSV or SQL,
for porting Clarion applications. No Clarion runtime, TopScan or ODBC
driver is involved. Usage for agents is documented in the
[`4dtps` skill](../../4d-skills/skills/4dtps/SKILL.md); `tps2json --help`
lists every option.

```sh
cargo build --release --locked     # target/release/tps2json
cargo test --locked                # unit + end-to-end tests
```

Release binaries are built by `.github/workflows/release.yml` (jobs
`tps2json-linux`, `tps2json-macos`, `tps2json-windows`) and provisioned by
the `4dtools` skill into `tools/4dtps/`.

## Format

TopSpeed is a proprietary, reverse-engineered format. The layout used
here is the one the three independent readers agree on -- Java
[ctrl-alt-dev/tps-parse](https://github.com/ctrl-alt-dev/tps-parse)
(the original reverse-engineering), C#
[Trinitek/TpsParser](https://github.com/Trinitek/TpsParser) and Dart
[topspeed](https://pub.dev/packages/topspeed) -- checked against real
files (see Verification). Module docs carry the byte layouts:

| Module | Content |
|---|---|
| `source.rs` | 0x200-byte header (`tOpS` at 0x0E, root page at 0x1C, 60 page-range slots at 0x20/0x110; page *n* is at `0x200 + n*0x100`), read-only random access, OWNER decryption |
| `page.rs` | 13-byte page header, RLE decompression, B+tree levels (branch pages: raw child page numbers, then keys), prefix-shared record encoding |
| `tps.rs` | tree walk, table discovery, record types (0xF3 data, 0xFA definition, 0xFC MEMO/BLOB, 0xF6 metadata, 0xFB locale, < 0xF3 key entries, 0xFE table name), MEMO/BLOB reassembly, recovery scan |
| `schema.rs` | table definitions: fields, MEMO/BLOB and key definitions, GROUP nesting |
| `value.rs` | field decoding; Clarion standard date/time conversion |
| `crypt.rs` | legacy OWNER-password decryption |

All records of a file live in one B+tree keyed by
`table number . record type . ...`. The tool walks it from the root
(bounded depth, cycle detection, self-offset check on every page), keeps
only the list of leaf pages, and streams rows from them, so memory use
does not grow with the table. MEMO/BLOB blocks are located in a first
pass and read on demand. `--recovery` instead scans every page in the
header's page ranges, as TopScan does, and holds the records found in
memory.

Where the references disagree or are silent, this tool:

* walks the tree like Dart rather than scanning every page like Java/C#
  (freed pages are not mistaken for live ones); both paths give the same
  output on the reference files;
* ignores input bytes left after a page's RLE data is complete (real
  files have them; Java and Dart ignore them too);
* reads key flags as TpsParser does: 0x01 DUP, 0x02 OPT, 0x04 NOCASE,
  0x10 PRIMARY;
* reports `TIME` 0 and `DATE` 0 as null (TpsParser reports 00:00 for
  TIME 0);
* decodes PDECIMAL, BFLOAT4/8 and PICTURE from the Dart reader's
  documented layouts; no real file with those types was available, so
  `schema` marks them `unverified`.

Not supported: the Clarion 11.1 CryptoAPI encryption option (reported as
encrypted), MEMOs stored in external files (the `NAME()` is reported;
values stored in the `.tps` itself are read), writing or repairing files.

## Verification

Besides the synthetic files written by `tests/cli.rs` (multi-table,
multi-level tree, RLE, multi-block definitions and MEMOs, BLOBs, DIM and
GROUP, OWNER encryption, damaged trees, 120 random mutations that must
not panic), the tool was checked against the public sample files of the
reference readers (not redistributed here):

* TpsParser `tests/.../Resources`: `table-with-memos.tps` (MEMO text,
  dates, nulls), `table-with-time.TPS` (TIME), `array-of-groups.TPS`
  (DIM, DIM'd GROUPs), `encrypted-a.tps` (OWNER password `a`; same rows
  as `not-encrypted.tps`) and the key and header test vectors;
  `frb_demo/Products.tps`: all 31 BLOBs byte-identical to the
  `Products_bitmaps` reference files; `INVHIST`, `Vendors`, `Zipcodes`
  (multi-level trees, composite keys, 3834 rows);
* tps-parse `src/test/resources` and tpsread `testdata`
  (`testfile.numeric.tps`: 98,640 rows, 4-level tree, BYTE to DECIMAL).

`verify` reports no errors on any of them, and the tree walk and the
`--recovery` scan export identical data for each.
