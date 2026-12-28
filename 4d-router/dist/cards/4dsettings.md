## 4dsettings
Inspect and carefully edit 4D settings files (.4DSettings), including read-only queries against a user-supplied default.4DSettings reference.
Rules (extracted):
- Do not infer support, validity, or runtime behavior from this lookup.
- No `.4DSettings` schema or settings-specific validator is included. Generic XML well-formedness checks do not validate 4D settings.
- Treat `.4DSettings` as a 4D-specific artifact, not merely generic XML. Preserve existing structure and unknown elements/attributes, make the smallest necessary changes, and do not invent schema rules or semantics. Do not modify the schema collection to make a file pass validation.
- Do not generate or auto-populate settings files from the reference, and do not bundle `default.4DSettings` or other example settings content with this skillset. Query the user's own file when available; otherwise leave settings unknown.
More: read_section("4dsettings", id). Sections: scope, read-only-lookup, interpret-cautiously, editing
