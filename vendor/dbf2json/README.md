# dbf2json

Read-only CLI that exports dBase / Clipper / FoxPro / Visual FoxPro tables
(`.dbf` + `.dbt`/`.fpt`), Visual FoxPro database containers (`.dbc`) and
index definitions (`.cdx`/`.idx`/`.ndx`/`.ntx`) as JSON, NDJSON, CSV or
SQL, for porting xBase applications. Usage for agents is documented in the
[`4ddbf` skill](../../4d-skills/skills/4ddbf/SKILL.md); `dbf2json --help`
lists every option.

```sh
cargo build --release --locked     # target/release/dbf2json
cargo test --locked                # unit + end-to-end tests
```

Release binaries are built by `.github/workflows/release.yml` (jobs
`dbf2json-linux`, `dbf2json-macos`, `dbf2json-windows`) and provisioned by
the `4dtools` skill into `tools/4ddbf/`.

## Design

Rows are decoded by the [`dbase`](https://crates.io/crates/dbase) crate
(pinned to 0.8.0) where it is exact, and by this crate elsewhere:

| Decoded by `dbase` | Decoded here, and why |
|---|---|
| Character (≤ 255 bytes, code pages the crate supports), Logical, Integer, VFP Double | Numeric / Float (crate parses to `f64`/`f32`; exported here as the stored digits) |
| | Currency (VFP stores a scaled `i64`; the crate reads it as `f64`) |
| | Date / DateTime (crate aborts the record on blank VFP DateTimes and invalid dates) |
| | Memo / General / Picture / Blob (crate reads a block pointer of 0 as block 0, reads at most one 512-byte block of a dBase III memo, and cuts binary memos at the first NUL) |
| | Varchar / Varbinary / `_NullFlags` NULLs, dBase II and dBase 7 layouts, Clipper long Character (crate rejects them) |

To let the crate iterate every record without tripping over the cases
above, `table.rs` hands it a normalized in-memory copy of the table that
contains only the crate-decoded columns and has every deletion flag
cleared; deletion status is tracked separately. Header and field
descriptors (decimals, flags, auto-increment, `_NullFlags` bit
allocation, DBC backlink) are parsed in `header.rs`, because the crate
does not expose them.

Format references: Microsoft's Visual FoxPro "Table File Structure"; the
Harbour project's DBF and CDX drivers (`_NullFlags` bit order, Clipper
long fields, CDX page layout); the dBase III/IV memo layouts.

## Verification

Besides the synthetic fixtures in `tests/cli.rs`, the tool was checked
against the public sample files of the Ruby
[`dbf`](https://github.com/infused/dbf) gem (versions 0x02, 0x03, 0x30,
0x31, 0x32, 0x83, 0x8B, 0x8C, 0xF5; record counts and a multi-block memo
record match the gem's expected values) and the Visual FoxPro database
container and table of
[`go-dbase`](https://github.com/Valentin-Kaiser/go-dbase) (DBC objects,
property ids, relations, and the `.dcx` compound index). Those files are
not redistributed here.
