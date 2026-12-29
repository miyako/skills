# From Classic QUERY to ORDA

Load this when converting `QUERY`, `RELATE`, sets, `APPLY TO SELECTION` or
record-by-record code to ORDA, or when a table does not appear in `ds`.

Results marked *measured* were run with `tool4d` 21 R4 (100224), 21 R5
(100227) and 21.3 LTS (100719) on one data file queried both ways. The
examples use `Employee` (`lastName`, `salary`, `companyID`), `Company`,
`Project` and the link table `Assignment`.

## Equivalents

| Classic | ORDA |
|---|---|
| `QUERY([Employee]; [Employee]lastName="S@")` | `$sel:=ds.Employee.query("lastName = :1"; "S@")` |
| `QUERY(...; *)` lines | one string: `query("(a = :1 or a = :2) and b > :3"; $x; $y; $z)` |
| `[Company]name="Acme"` (a join) | relation path: `ds.Employee.query("employer.name = :1"; "Acme")` |
| `QUERY SELECTION` | `$sel.query("salary > :1"; $min)` |
| `QUERY WITH ARRAY` | `query("ID in :1"; $collection)` |
| `ORDER BY([Employee]; [Employee]lastName; <)` | `$sel.orderBy("lastName desc")` |
| `RELATE ONE`, `RELATE MANY` | `$employee.employer`, `$company.employees` |
| `RELATE ONE SELECTION` | `$sel.employer` (each company once) |
| `Records in selection` | `$sel.length` |
| `CREATE RECORD` + `SAVE RECORD` | `$e:=ds.Employee.new()`, then `$status:=$e.save()` |

## More Equivalents

| Classic | ORDA |
|---|---|
| `ALL RECORDS`, `Records in table` | `ds.Employee.all()`, `ds.Employee.getCount()` |
| `QUERY BY FORMULA` | `query("salary > :1 and :2"; $min; Formula(Length(This.lastName)=5))` |
| `QUERY BY ATTRIBUTE` | `query("info.city = :1"; "Paris")` |
| `REDUCE SELECTION([Employee]; 10)` | `$sel.slice(0; 10)` (a new selection) |
| `SELECTION TO ARRAY` | `$sel.extract("lastName")`, or `$sel.toCollection("lastName, employer.name")` |
| `DISTINCT VALUES` | `$sel.distinct("lastName")`; with counts: `distinct("lastName"; dk count values)` |
| `Sum`, `Average`, `Min`, `Max` | `$sel.sum("salary")`, `.average()`, `.min()`, `.max()` |
| `UNION`, `INTERSECTION`, `DIFFERENCE` | `$a.or($b)`, `$a.and($b)`, `$a.minus($b)` |
| `COPY NAMED SELECTION`, `CREATE SET` | keep the selection in a variable |
| `NEXT RECORD` loop, `APPLY TO SELECTION` | `For each ($e; $sel)`, checking every `$e.save()` |
| `DELETE SELECTION` | `$sel.drop()`; what it returns could **not** be deleted |
| `Old([Employee]salary)` | `$old:=$e.clone()`, `$old.reload()`, `$old.salary` |
| `Modified record` | `$e.touched()`, `$e.touchedAttributes()` |
| `READ WRITE` + `Locked` | nothing on reading; `$e.lock()` or the `save()` status |
| `START TRANSACTION` | `ds.startTransaction()` (same transaction as the command) |

## Multi-line QUERY to One String

```4d
// classic
QUERY([Employee]; [Employee]firstName="Anna"; *)
QUERY([Employee];  | ; [Employee]firstName="Bob"; *)
QUERY([Employee];  & ; [Employee]salary>1500)

// ORDA
$sel:=ds.Employee.query("(firstName = :1 or firstName = :2) and salary > :3"; "Anna"; "Bob"; 1500)
```

**Keep the parentheses.** Both languages read criteria left to right:
without them `A or B and C` still means `(A or B) and C`, not the
`A or (B and C)` that SQL and most languages give (*measured*; the query plan
shows `And[C, Or[A, B]]`). Parentheses make the intent visible either way.

A search form that added `QUERY(...; *)` lines only for the filled-in fields
becomes a collection of criteria with named placeholders:

```4d
var $criteria : Collection:=[]
var $values : Object:={}
If ($name#"")
	$criteria.push("lastName = :name")
	$values.name:=$name+"@"
End if
If ($min>0)
	$criteria.push("salary >= :min")
	$values.min:=$min
End if
var $sel : cs.EmployeeSelection
If ($criteria.length=0)
	$sel:=ds.Employee.all()
Else
	$sel:=ds.Employee.query($criteria.join(" and "); {parameters: $values})
End if
```

Test for the empty case: `query("")` does not return a selection (*measured*).

## Relation Names and Joins

* A join is a **path of relation names**, not of table or field names. Each
  relation has two: the N→1 name (`employer`, on the many side, gives one
  entity) and the 1→N name (`employees`, on the one side, gives a selection).
* Find the names instead of guessing: `OB Keys(ds.Employee)` lists them, and
  `ds.Employee.employer` describes one (`kind: "relatedEntity"`,
  `relatedDataClass: "Company"`, `inverseName: "employees"`). In the project
  they are `name_Nto1` and `name_1toN` in `catalog.4DCatalog`
  ([4dcatalog](../../4dcatalog/SKILL.md)).
* Names are **case-sensitive**: `ds.employee` is Null,
  `query("LASTNAME = :1")` raises 1500, and `$e.lastname` silently reads Null
  (*measured*).
* The manual / automatic setting of a relation has no effect in ORDA; no
  `SET AUTOMATIC RELATIONS` is needed.
* The one side may be a unique field that is not the primary key
  (`Company.countryCode` → `Country.code`): the path works (*measured*).

| Join wanted | Write |
|---|---|
| Several levels | `ds.Employee.query("employer.country.label = :1"; "Japan")` |
| One → many, "has at least one" | `ds.Company.query("employees.salary > :1"; 5000)` |
| "Has none that…" | `ds.Company.query("not(employees.salary > :1)"; 5000)` |
| Many-to-many through `Assignment` | `ds.Employee.query("assignments.project.title = :1"; "Alpha")` |
| On Alpha **and** on Beta | `query("assignments.project.title = :1 and assignments{2}.project.title = :2"; "Alpha"; "Beta")` |
| No related rows (outer join) | `ds.Employee.query("assignments = null")` |
| Rows with optional parent | `ds.Employee.all().toCollection("lastName, employer.name")` keeps employees without one |
| Tables without a relation | `ds.Company.query("countryCode in :1"; ds.Country.query("label = :1"; "Fr@").extract("code"))` |

Without `{2}`, "on Alpha and on Beta" asks for **one** assignment that is both,
and returns nothing.

Aggregates and `distinct()` take attributes of the dataclass itself:
`$sel.sum("employer.revenues")` and `$sel.distinct("employer.name")` raise
1574. Project first, and mind that projection removes duplicates:

```4d
$names:=$sel.employer.distinct("name")
$once:=$sel.employer.sum("revenues")  // each company counted once
$perRow:=$sel.extract("employer.revenues").sum()  // once per employee
```

## Tables Missing from ds

A table with **no primary key**, or with a **composite (multi-field) primary
key**, is left out of `ds` without any error: `ds.LegacyTable` is undefined,
and `Create entity selection([LegacyTable])` gives Null (*measured*). ORDA has
no composite-key syntax. Options:

1. **Add a single-field key** (preferred). Add a UUID field with
   auto-generation, make it the primary key with a unique index, and keep the
   former key fields as ordinary fields. Keep their rule with a composite
   index, and enforce uniqueness in `validateSave` if it mattered.
2. **Leave the table classic** and use `QUERY` for it, next to ORDA code.
3. **Copy it** into a new table with a proper key when the structure cannot
   change.

This changes the structure and every record: get approval, and test on a copy
of the data with a verified backup.

*Measured* on two populated tables: a UUID key (`autogenerate`) was filled in
for every existing record when the data file was opened with the new
structure. A Longint `autosequence` key was filled in one table and stayed
**null for every record** in the table that had had the composite key. Check
before going on:

```4d
ASSERT(ds.LegacyTable.query("pk = null").length=0)
```

After that, look records up by the old key as plain criteria, and use a
relation on the new key for new links:

```4d
$line:=ds.LegacyTable.query("orderNo = :1 and lineNo = :2"; $order; $no).first()
```

A relation joins one field to one field, so a former two-field join needs
either the new key stored on the many side or both criteria in the query.

## Differences That Bite

* **No current record or current selection.** A query returns a value; it does
  not touch `[Employee]`, and `[Employee]lastName` does not follow `$e`. Forms
  and methods that read the current record need the bridge below, or `Form.x`.
* **Null.** `status # "closed"` skips null rows in ORDA and also in classic
  when the field stores Null. `not(status = :1)` skips them too. Add
  `or status = null` (*measured*). Reading a Null attribute gives Null, not
  `""` or `0`.
* **Text comparison** is the same: `=` ignores case and accents and `@` is a
  wildcard. `===` makes `@` literal but still ignores case (*measured*).
* **Loading does not lock.** Two processes can hold the same entity; the second
  `save()` fails with *Stamp has changed* instead of waiting. Inside a
  transaction no stamp conflict is reported (*measured*).
* **Classic and ORDA locks see each other.** A record held by `READ WRITE`
  makes `$e.save()` and `$e.lock()` return `dk status locked`, with the
  process and user in `lockInfo` (*measured*).
* **Triggers still run** for ORDA saves. The reverse is not true: ORDA events
  and constructors do not run for `SAVE RECORD`
  (`data-model-classes.md`). While both styles write to a table, keep its
  rules in the trigger. The entity in memory picks up what a trigger changed
  during `save()` (*measured*).
* **Nothing is saved for you.** Assigning a related attribute
  (`$e.employer.name:=…`) changes another entity: save that one too.

## Moving Step by Step

Two commands connect the styles for one table, so a project can move one
method at a time:

```4d
USE ENTITY SELECTION(ds.Employee.query("salary > :1 order by salary desc"; $min))
LOAD RECORD([Employee])  // current selection set; the first record is not loaded otherwise

ALL RECORDS([Employee])
$sel:=Create entity selection([Employee]).copy()
```

* Without `.copy()` the entity selection stays connected to the current
  selection: a later `REDUCE SELECTION` shortens it as well (*measured*).
* Do not reuse or change an entity selection after `USE ENTITY SELECTION`.
* Neither command works with a remote datastore.

Suggested order: queries that only read → display and export → creation and
updates (add status checks) → triggers to events, last, when no classic code
writes to the table any more.

References:
- Structure mapping: https://developer.4d.com/docs/ORDA/dsMapping
- Entity locking: https://developer.4d.com/docs/ORDA/entities#entity-locking
