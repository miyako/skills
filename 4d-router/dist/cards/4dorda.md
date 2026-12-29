## 4dorda
Write 4D ORDA code: queries, entities, relations and joins, saving and locking; convert classic QUERY, RELATE and selections to ORDA, including tables without a single-field primary key; design data model classes, computed and alias attributes, entity events, restrict filters, roles and privileges; tune client/server access with contexts, cache, query plans and request logs.
Essential facts (extracted):
- Query with placeholders: `ds.Employee.query("lastName = :1 and salary > :2"; $name; $min)`; never concatenate values.
- Join by relation names, not field names: `query("employer.name = :1"; "Acme")`; list the names with `OB Keys(ds.Employee)`.
- Search null with the literal: `query("manager = null")`; `# :1` skips null rows, so add `or status = null`.
- `=` ignores case and treats `@` as a wildcard; "contains" is `"@"+$text+"@"`.
- Put parentheses around mixed `and` / `or`: 4D reads them left to right.
- `ds.Employee` is the DataClass: write `.all()` before `.first()` or `.orderBy()`; order before taking `.first()`.
- `$status:=$e.save()`, then test `$status.success`: a conflict or refused save raises no error.
- Copy `$sel[$i]` to a variable before changing it; assign an entity, not a key, to a relation.
- A table missing from `ds` has no primary key or a composite one: add a single-field UUID key.
- `QUERY([Employee]; [Employee]lastName="S@")`: `$sel:=ds.Employee.query("lastName = :1"; "S@")`
- `QUERY(...; *)` lines: one string: `query("(a = :1 or a = :2) and b > :3"; $x; $y; $z)`
- `[Company]name="Acme"` (a join): relation path: `ds.Employee.query("employer.name = :1"; "Acme")`
- `QUERY SELECTION`: `$sel.query("salary > :1"; $min)`
- `QUERY WITH ARRAY`: `query("ID in :1"; $collection)`
- `ORDER BY([Employee]; [Employee]lastName; <)`: `$sel.orderBy("lastName desc")`
- `RELATE ONE`, `RELATE MANY`: `$employee.employer`, `$company.employees`
- `RELATE ONE SELECTION`: `$sel.employer` (each company once)
- `Records in selection`: `$sel.length`
- `CREATE RECORD` + `SAVE RECORD`: `$e:=ds.Employee.new()`, then `$status:=$e.save()`
- Logic for one record: `EmployeeEntity.4dm`: `Class extends Entity`
- Logic for a selection: `EmployeeSelection.4dm`: `Class extends EntitySelection`
- Finding or creating records: `Employee.4dm`: `Class extends DataClass`
- Login, cross-table services: `DataStore.4dm`: `Class extends DataStoreImplementation`
- Default values: `Class constructor()` in the entity class (4D 20 R10+)
- Refuse a save: `Function event validateSave($event : Object) : Object` returning `{errCode: 1; message: "…"}` (4D 21+)
- React to a save: `Function event afterSave($event : Object)` (4D 21+)
- Limit visible rows per user: `Function event restrict() : cs.EmployeeSelection` in `Employee.4dm`
- Allow a call from REST, Qodly or a remote datastore: `exposed Function …`
Rules (extracted):
- An attribute that was never set is **Null** unless the field has `never_null="true"` ("Map NULL values to blank values", see `skills/4dcatalog/SKILL.md`). Reading a property of Null, concatenating Null with `+`, or comparing it with `<` / `>` raises a runtime error (observed as error 15, incompatible operands).
- This example uses `throw`, available since 20 R2. Choose an error code and handling mechanism appropriate to the application's target version; on older versions use its supported error-handling pattern. Do not continue as though the save succeeded.
- [ ] Query values passed through placeholders, never concatenated (`references/queries.md`)
Routes (extracted): …
More: read_section("4dorda", id). Sections: scope, essentials, route-table, basics, null-safety, saving-and-dropping, bulk-import-fromcollection, entity-classes-and-computed-attributes, checklist. Reference files: references/bulk-import.md, references/classic-to-orda.md, references/client-server-and-debugging.md, references/data-model-classes.md, references/queries.md
