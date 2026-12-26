## 4dorda
Write 4D ORDA code: ds dataclasses, entities and entity selections, query() strings with indexed and named placeholders, null queries, the # comparator and null values, order by inside the query, formula queries …
Rules (extracted):
- An attribute that was never set is **Null** unless the field has `never_null="true"` ("Map NULL values to blank values", see `skills/4dcatalog/SKILL.md`). Reading a property of Null, concatenating Null with `+`, or comparing it with `<` / `>` raises a runtime error (observed as error 15, incompatible operands).
- This example uses `throw`, available since 20 R2. Choose an error code and handling mechanism appropriate to the application's target version; on older versions use its supported error-handling pattern. Do not continue as though the save succeeded.
- `Class extends Entity` (or `EntitySelection`, `DataClass`, `DataStore`) must match the parent class name exactly (case-sensitive).
- [ ] Query values passed through placeholders, never concatenated (`references/queries.md`)
Routes (extracted):
- Task involves -> Open
- Query strings, placeholders, null, `#`, `order by`, formulas, collections, vectors -> `references/queries.md`
- Bulk import with `fromCollection`, keys, relations and partial failures -> `references/bulk-import.md`
- Entities, saving, locking, null safety, entity classes -> this file
More: read_section("4dorda", id). Sections: scope, route-table, basics, null-safety, saving-and-dropping, bulk-import-fromcollection, entity-classes-and-computed-attributes, checklist. Reference files: references/bulk-import.md, references/queries.md
