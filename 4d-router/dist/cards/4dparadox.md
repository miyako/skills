## 4dparadox
Read Borland Paradox tables (.DB with .MB memo/BLOB files; Paradox 3.0 to 7, Database Desktop, Delphi / C++Builder / BDE applications) with the px2json CLI: header and schema (field types, primary key, code page, encryption), rows as JSON, NDJSON, CSV or SQL, memos and BLOBs (images, OLE, binary), encrypted tables, directory batches and read-only integrity checks.
Rules (extracted):
- Invalid values** (`{"invalid": reason, "raw": hex}`) are never silently replaced: the reason and the stored bytes are kept, and a warning names the field, the count and the first record.
- Encrypted tables** (password-protected in Paradox) are read without the password: Paradox stores the scrambling key in the header. `info.encrypted` is `true` and a warning says so. Confirm with the data owner that the port may read them; do not try to recover the password itself, it is not needed.
- Index files are listed (type, record count, field names in `.Xnn` headers) but records are never read through them, and index integrity is not checked. `.VAL`, `.TV` and `.FAM` files are not decoded.
More: read_section("4dparadox", id). Sections: scope, why, tool, usage, interpreting-the-output, damaged-tables, porting-workflow, limitations. Reference files: references/paradox-to-4d.md
