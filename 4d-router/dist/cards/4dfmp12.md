## 4dfmp12
Read FileMaker Pro source files (.fmp12, and legacy .fp3/.fp5/.fp7) with the fmptools CLI: dump tables, columns and records as JSON or SQLite to inspect schema and sample data and identify candidate foreign-key columns. Relationships are not extracted.
Rules (extracted):
- If a Blob path is unavoidable, `TEXT TO BLOB($text; $blob; Windows text format)` appends a NUL that must be removed, and `BLOB to text($blob; 3)` avoids the `[59]` error from the named constant. Treat this as a fallback; the string API is shorter and preserves line breaks explicitly.
More: read_section("4dfmp12", id). Sections: scope, why, tool, files-saved-by-filemaker-pro-21-0-1-chunk-code-0x25, usage, interpreting-the-output, verification-workflow, legacy-fixed-width-text-exports-zengin-jis, limitations. Reference files: references/container-pictures.md
