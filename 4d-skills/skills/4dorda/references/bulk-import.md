# ORDA bulk import

Load this reference when creating or updating entities with
`fromCollection()`. For general entity and save guidance, see `../SKILL.md`.
Verify the API and behavior on the target 4D version.

`ds.<Dataclass>.fromCollection($objects)` creates or updates one entity per
object and returns the entity selection. It does not return a status:
wrap it in `Try` / `Catch`.

This is a write operation, not a read-only import preview: supplied existing
keys can update records. Use only the authorized target and data, verify
independent backups, review the intended keys and changes, and test first on a
disposable copy. Handle errors and possible partial results explicitly; do
not assume that catching an error rolls back earlier writes. The
[21 R5 beta API reference](https://developer.4d.com/docs/API/DataClassClass#fromcollection)
states that an attribute not defined in the collection is Null; do not
assume an omitted property preserves an existing value. Verify mappings
and update behavior against representative records before importing.

* Property names must equal attribute names **exactly** (case included).
  Unknown properties are ignored; a property whose type does not match the
  attribute is not filled; a missing property leaves the attribute Null --
  which then fails on a `not_null` field.
* Primary key omitted → entity created, key generated. Key given and
  existing → entity updated. `__NEW: true` forces creation and errors if the
  key exists. `__KEY` is considered only when `__NEW` is false or omitted
  and a matching entity exists; otherwise supply the primary-key attribute
  itself when a key is required.
* If `__STAMP` is supplied, 4D checks it against the datastore stamp and
  can return a mismatch error. Plan how to handle concurrent updates.
* Link a related entity in the same pass with a nested object holding its
  key: `{lastName: "Smith"; employer: {__KEY: 121}}`. The related entity
  itself is not created or updated this way.
* When related keys are not known in advance (auto-generated), import in
  two passes: create parents and children, then link each child to its
  parent through a helper property of the source objects (e.g.
  `departmentName`) and save.
* Iterate parsed JSON with `Object` variables, not
  `cs.<Dataclass>Entity`: helper properties do not exist on entities.

The following illustrates the call shape only: an empty table is not
authorization or a concurrency lock. Replace the catch placeholder with
explicit error reporting and partial-result handling before use.

```4d
var $data : Collection:=JSON Parse(File("/RESOURCES/employees.json").getText())
If (ds.Employee.all().length=0)
	Try
		ds.Employee.fromCollection($data)
	Catch
		// Report Last errors and reconcile any partial writes.
	End try
End if
```
