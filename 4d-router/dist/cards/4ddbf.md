## 4ddbf
Read dBase, Clipper, FoxBASE, FoxPro and Visual FoxPro tables (.dbf with .dbt/.fpt memo files) with the dbf2json CLI: dump schemas, export rows as JSON, NDJSON, CSV or SQL, read Visual FoxPro database containers (.dbc: long names, captions, primary keys, relations, views, stored procedures) and index key expressions (.cdx/.idx/.ndx/.ntx).
Rules (extracted):
- It does **not** cover 4D artifacts; use the owning skill for those (`4dcatalog`, `4dform`, ...). The files are read-only here: dbf2json never writes to them.
- `system: true` marks the hidden `_NullFlags` column; it is never exported.
- Index *keys* are not exported, only definitions; `.mdx` definitions are not decoded. The data is read in physical order, never through an index.
More: read_section("4ddbf", id). Sections: scope, why, tool, usage, interpreting-the-output, visual-foxpro-database-containers, porting-workflow, limitations. Reference files: references/dbase-to-4d.md
