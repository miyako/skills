## 4djetdb
Read Microsoft Access database files (.mdb/.accdb, Access 97 through 2019) with the jetdb CLI: list tables, dump schemas as DDL, export rows as CSV, and extract saved queries, VBA modules, forms, reports, macros and object properties. Use when porting an Access application to 4D, surveying an inherited project that ships an Access database, or verifying that a port's schema and seeded data match the original.
Rules (extracted):
- Access hides bookkeeping columns (e.g. the `F___`-style foreign-key columns of a multi-value or attachment field, and Jet system columns). `export` excludes them by default; `-s` includes them. Do not port them as user columns -- they are Access internals.
- No index-based lookups -- reads are full table scans. Fine for dumps; do not expect interactive query performance on huge files.
More: read_section("4djetdb", id). Sections: scope, why, tool, usage, interpreting-the-output, porting-workflow, limitations. Reference files: references/access-to-4d.md
