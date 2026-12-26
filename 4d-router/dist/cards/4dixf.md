## 4dixf
Read IBM PC/IXF files (.ixf, written by Db2 EXPORT ... OF IXF, Db2 Control Center / Data Studio exports and other IBM tools) with the ixf2json CLI, without Db2: table and column definitions (Db2 types, nullability, primary key, code pages), Db2 index records, rows as JSON, NDJSON, CSV or SQL, external LOB files (lobsinfile) and XML files, and read-only consistency checks.
Rules (extracted):
- One IXF file holds one table. It is **not** the System/370 IXF format, and it is not a database: it is an export. ixf2json reads it without any Db2 software. It does **not** cover 4D artifacts; use the owning skill for those (`4dcatalog`, `4dform`, ...). Files are only read: ixf2json never writes or modifies them.
- CHAR/GRAPHIC** values are fixed-length and padded with blanks in the file; they are exported as stored unless `--trim` is given. VARCHAR values are never trimmed.
More: read_section("4dixf", id). Sections: scope, why, tool, usage, interpreting-the-output, damaged-files, porting-workflow, limitations. Reference files: references/ixf-to-4d.md
