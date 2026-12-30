# Tool Catalog

Tools covered by the `4dtools` provisioning guidance include:

- `xmllint`
- `boon` (JSON Schema validator)
- `tool4d-lsp-stdio` (4D LSP bridge for validation and code intelligence;
  macOS arm64/x64 signed and notarized, Windows arm64/x64 signed, Linux
  arm64/x64 unsigned, published separately by `miyako/tool4d-lsp-stdio`)
- `dependencies-cli` (experimental component staging for tool4d; its
  releases are published separately in `miyako/dependencies-cli`)
- `4d-language-classic` (natural-language lookup service for 4D
  classic-language commands)
- `4d-language-oop` (natural-language lookup service for the 4D object
  (OOP) language class reference)
- `4d-catalog-diagram` (renders a `.4DCatalog` as an HTML diagram, SVG or
  PNG)
- `fourdform` (static `.4DForm` to PNG reference previews, macOS/Windows
  arm64/x64; not real 4D runtime captures or native screenshots)
- `fmp2json` / `fmp2sqlite` (FileMaker `.fmp12` table/record dumps for
  ports and surveys; macOS/Linux arm64/x64, Windows x64)
- `jetdb` (Microsoft Access `.mdb`/`.accdb` reader: tables, schema, CSV
  export, queries, VBA, forms/reports, macros; macOS/Linux arm64/x64,
  Windows x64)
- `dbf2json` (dBase / Clipper / FoxPro / Visual FoxPro `.dbf` reader:
  schema, JSON/CSV/SQL export, `.dbc` containers, index expressions;
  macOS/Linux arm64/x64, Windows x64)
- `px2json` (Borland Paradox `.DB`/`.MB` reader: schema, primary keys,
  JSON/CSV/SQL export, memos and BLOBs, encrypted tables, integrity
  checks; macOS/Linux arm64/x64, Windows x64)
- `tps2json` (Clarion TopSpeed `.tps` reader: every table in a file,
  schema with keys, JSON/CSV/SQL export, MEMO/BLOB extraction, OWNER
  passwords; macOS/Linux arm64/x64, Windows x64)
- `ixf2json` (IBM PC/IXF `.ixf` reader for Db2 exports: columns, primary
  key, Db2 indexes, JSON/CSV/SQL export, LOB and XML files, consistency
  checks; macOS/Linux arm64/x64, Windows x64)
- `sqlite2json` (SQLite 3 database reader: schema, keys, indexes, foreign
  keys, views and triggers, JSON/CSV/SQL export, column storage profiles,
  WAL and journal handling, integrity checks with an independent raw
  parser; macOS/Linux arm64/x64, Windows x64)
- `4dcompile-errors` (4D compiler diagnostic lookup and statement context;
  macOS universal, Linux x64/arm64 and Windows x64 releases from the
  separate `miyako/4d-compile-errors-cli` repository)
- `4dref` (versioned 4D Form schema and Catalog DTD queries, read-only
  non-authoritative `.4DSettings` lookup, deterministic form geometry, and
  optional language-reference adapters; macOS universal, Windows x64 and
  Linux x64/arm64 from the separate `miyako/4dref` repository)
- `4d-debugger` (DAP bridge to the 4D debugger for live debugging
  sessions; macOS universal, Linux x64/arm64 and Windows x64 from the
  separate `miyako/tool4d-dap-stdio` repository)
