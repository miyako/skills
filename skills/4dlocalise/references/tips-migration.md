# Migrating legacy tooltip references

Load this reference when asked to migrate tooltips from `tips.json`. For
XLIFF generation and validation, first read `../SKILL.md`.

Older projects localise tooltips through `Project/Sources/tips.json`: a form
object carries `"tooltip": {"$ref": "/SOURCES/tips.json#/<key>"}` and 4D
resolves the key at runtime. If conversion is requested, replace approved
references with plain `":xliff:<ID>"` strings in the form JSON and consider
retiring `tips.json` only if explicitly approved.

Before converting, audit the file and all consumers, including possible
dynamic references: `$ref` keys that name nothing in `tips.json` or keys with
no known form reference need investigation, not automatic deletion. Map
resolvable references and preserve their translations in the string table.
Retain `tips.json` until all needed references have been migrated and
verified; keep an independent backup before an approved removal.

Prefer a JSON-aware edit: a regex that replaces the `$ref` object with a
string can consume the preceding `"tooltip":` key and produce invalid JSON.
Run `jq empty` on every touched form, then validate with `4dform`.
