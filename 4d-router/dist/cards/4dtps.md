## 4dtps
Read Clarion TopSpeed database files (.tps) with the tps2json CLI: list the tables a file holds, dump field, MEMO/BLOB and key definitions, export rows as JSON, NDJSON, CSV or SQL, extract MEMO text and BLOB files, open OWNER-password files, and verify or recover damaged files.
Rules (extracted):
- It does **not** cover 4D artifacts; use the owning skill for those (`4dcatalog`, `4dform`, ...). The files are read-only here: tps2json never writes to them, not even in recovery mode.
- `--encoding NAME` (`-e`): TopSpeed files do not record their code page. The default is `cp1252` (Windows Western). Use `cp850`/`cp437` for DOS-era applications, `cp932` (Japanese), `cp1250`/`cp1251` (Central European/Cyrillic), ... or any WHATWG label.
- `--password-file FILE` (or the `TPS_PASSWORD` environment variable): the `OWNER` password of an encrypted file. Never put the password on the command line, in the repository or in logs; keep the file `chmod 600`. There is no password recovery -- ask the owner.
- Key *values* are not exported, only definitions and entry counts; rows are read in record-number order, never through a key.
More: read_section("4dtps", id). Sections: scope, why, tool, usage, interpreting-the-output, dates-and-times, damaged-files, porting-workflow, limitations. Reference files: references/clarion-to-4d.md
