## 4dsqlite
Read SQLite 3 database files (.db, .sqlite, .sqlite3, .db3 and application files of any extension, with their -wal and -journal sidecars) with the sqlite2json CLI: header, schema (tables, columns, declared types …
Rules (extracted):
- `--recover-journal`: apply a hot rollback journal -- to a private copy, never to the original.
- Booleans** are commonly represented as integers 0/1 (`profile.integer.only0and1`), but those values alone do not establish that a column is Boolean; verify its intended use.
- Virtual tables need their module: FTS3/4/5 and R*Tree are built in; others are reported and skipped (their shadow tables, if any, are exported with `--include-internal`). The raw backend never reads virtual tables and exports VIRTUAL generated columns as NULL (with a warning); use the engine for both.
More: read_section("4dsqlite", id). Sections: scope, why, tool, usage, interpreting-the-output, wal-journals-and-consistency, damaged-databases, porting-workflow, limitations. Reference files: references/sqlite-to-4d.md
