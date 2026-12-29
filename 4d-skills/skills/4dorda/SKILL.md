---
name: 4dorda
description: >
  Write 4D ORDA code: queries, entities, relations and joins, saving and
  locking; convert classic QUERY, RELATE and selections to ORDA, including
  tables without a single-field primary key; design data model classes,
  computed and alias attributes, entity events, restrict filters, roles and
  privileges; tune client/server access with contexts, cache, query plans and
  request logs. Also covers null values, order by, formula queries and
  allowFormulas, collection criteria, vector similarity queries, save()
  status, optimistic locking with dk auto merge, lock()/unlock() and bulk
  import with fromCollection(). Use when writing, reviewing, converting or
  debugging .4dm code that reads or writes data through ds.
---

# 4D ORDA

## Scope

Data access through ORDA in `.4dm` code:

* dataclasses (`ds.Employee`), entities (`cs.EmployeeEntity`) and entity
  selections (`cs.EmployeeSelection`)
* `query()` syntax, placeholders, null handling, formulas, vector
  similarity -- `references/queries.md`
* creating, saving, dropping and locking entities
* bulk import with `fromCollection()`
* converting classic `QUERY`, `RELATE` and selection code
* data model classes, attributes, events, filters, roles and privileges
* client/server optimisation, query plans, request logs, parameters

### Not in this skill

| Topic | Skill |
|---|---|
| Tables, fields, relation names, indexes in `catalog.4DCatalog` | `4dcatalog` |
| Exact signature of a class member (`EntitySelection.orderBy`, ...) | `4dlang` |
| Language pitfalls (precedence, `Formula` and `This`, Null vs undefined) | [`4dlang` pitfalls](../4dlang/references/pitfalls.md) |
| Per-language attributes (`nameEN` / `nameJA` → computed `name`) | [`4dlocalise` language attributes](../4dlocalise/references/language-attributes.md) |
| Binding entity selections to list boxes | [`4dform` list boxes](../4dform/references/objects/listbox.md) |
| Validating `.4dm` | `4dlsp` |

## Essentials

* Query with placeholders: `ds.Employee.query("lastName = :1 and salary > :2"; $name; $min)`; never concatenate values.
* Join by relation names, not field names: `query("employer.name = :1"; "Acme")`; list the names with `OB Keys(ds.Employee)`.
* Search null with the literal: `query("manager = null")`; `# :1` skips null rows, so add `or status = null`.
* `=` ignores case and treats `@` as a wildcard; "contains" is `"@"+$text+"@"`.
* Put parentheses around mixed `and` / `or`: 4D reads them left to right.
* `ds.Employee` is the DataClass: write `.all()` before `.first()` or `.orderBy()`; order before taking `.first()`.
* `$status:=$e.save()`, then test `$status.success`: a conflict or refused save raises no error.
* Copy `$sel[$i]` to a variable before changing it; assign an entity, not a key, to a relation.
* A table missing from `ds` has no primary key or a composite one: add a single-field UUID key.

## Route Table

| Task involves | Open |
|---|---|
| Query strings, placeholders, null, `#`, `order by`, formulas, collections, vectors | `references/queries.md` |
| Converting `QUERY`, `RELATE`, sets; joins; missing or composite keys | `references/classic-to-orda.md` |
| Classes, computed and alias attributes, events, `restrict`, roles | `references/data-model-classes.md` |
| Slow code, contexts, cache, query plan, request log, parameters | `references/client-server-and-debugging.md` |
| Bulk import with `fromCollection`, keys, relations and partial failures | `references/bulk-import.md` |
| Entities, saving, locking, null safety, entity classes | this file |

References:
- ORDA overview: https://developer.4d.com/docs/ORDA/overview
- Entities and selections: https://developer.4d.com/docs/ORDA/entities
- Data model classes: https://developer.4d.com/docs/ORDA/ordaClasses
- `DataClass` class: https://developer.4d.com/docs/API/DataClassClass
- `Entity` class: https://developer.4d.com/docs/API/EntityClass
- `EntitySelection` class: https://developer.4d.com/docs/API/EntitySelectionClass


## Basics

```4d
var $all : cs.EmployeeSelection:=ds.Employee.all()
var $one : cs.EmployeeEntity:=ds.Employee.get($id)  // Null if not found

var $new : cs.EmployeeEntity:=ds.Employee.new()
$new.lastName:="Smith"
var $status : Object:=$new.save()
```

* Dataclass, attribute and relation names come from the catalog and are
  case-sensitive in code (`ds.Employee.lastName`).
* A table is visible to ORDA only if it has a single-field primary key
  (`skills/4dcatalog/SKILL.md`); for legacy tables see
  `references/classic-to-orda.md`, "Tables Missing from ds".
* Navigate relations instead of querying foreign keys:
  `$employee.employer` (N→1, an entity or Null) and `$company.employees`
  (1→N, an entity selection) rather than
  `ds.Employee.query("companyID = :1"; ...)`.
* Assign an **entity** to a relation attribute, never a primary key:
  `$item.food := 12` compiles clean under `check-syntax` (the attribute is
  type-agnostic to the analyzer) and aborts at **runtime** with
  `[1508] Wrong value type passed to the "food" attribute in the "LossItems"
  dataclass`. Keep the entity objects themselves in seed-time lookup maps
  (`$foodIds[$uuid]:=$food`, not `$foodIds[$uuid]:=$food.ID`) so the later
  assignment is `$item.food:=$foodIds[$key]`. Setting a relation attribute
  to `Null` is fine and clears the FK. Measured on 21.2 LTS (100695).
* `$sel[$i]` is **not assignable**: it cannot be used directly with
  `.save()`, `.lock()` or attribute assignment. Copy it to a variable
  first:

  ```4d
  var $e : cs.EmployeeEntity:=$sel[0]
  $e.lastName:="Smith"
  $e.save()
  ```

* `.extract("name")` returns flat values (`["a"; "b"]`) -- the shape a
  drop-down `values` collection needs. `.toCollection("name")` returns
  objects (`[{name: "a"}; ...]`).
* A **Time field** (catalog type 9) comes back through ORDA as a **number
  of seconds since midnight** (`Value type` = `Is real`): `String($e.start)`
  is `"36000"`, not `"10:00:00"`, and a time-formatted input bound to it
  renders "10 hours 0m". Format with `Time string(Time($e.start))`. For
  display-only data seeded from another system, a Text field storing the
  string verbatim is another design option, not an instruction to change an
  existing field type without an approved migration. Measured on 21.2 LTS
  (100691).
* `ds.Table` is the **DataClass**, not an entity selection: members such as
  `.first()`, `.last()`, `.orderBy()` or `.slice()` do not exist on it.
  Go through `.all()` first (`ds.Products.all().first()`). A wrong member
  raises `Unknown member method` (-10729) at **runtime only** -- the static
  `checkSyntax` pass reports no diagnostic for it (measured on 21.2 LTS
  build 21.100691). `tool4d-lsp-stdio validate` does flag it (warning 550.2; see
  `skills/4dlang/references/pitfalls.md`, `ds.<Dataclass>.first()`).
* Entity selections are **unordered** unless `orderBy()` (or an `order by`
  query clause) made them ordered; `query()`, `newSelection()`, `or()`,
  `and()` and `minus()` all return unordered ones
  ([Ordered or unordered entity selection](https://developer.4d.com/docs/ORDA/dsMapping#ordered-or-unordered-entity-selection)).
  `.first()` / `.last()` on such a selection are not "oldest" / "latest":
  order first.
* Writing an attribute the dataclass does not have (`$e.createdStamp:=...`
  on a table without that field, or a name that drifted from the catalog)
  aborts the method at **run time**, while `validate`, `check-syntax` and
  `Compile project` all stay clean (21 R5 100227 and 100233). When a GUI save
  fails while tests pass, diff the attributes the code writes against the
  catalog.
* Counting: a DataClass has **`getCount()`**, not `.count()` (-10729 at
  runtime; `skills/4dlang/references/pitfalls.md`, `dataClass.count()` row).
  On an entity selection, `.length` is the number of entities, while
  `.count(attributePath)` counts non-null values and **requires** the
  attribute argument; the LSP does not flag the missing argument.
* `indexOf` is an **entity** method, not a selection method: the receiver
  is the entity and the argument the selection —
  `$menu.indexOf(Form.menus)` is the 0-based position of the entity in the
  selection (add 1 for `LISTBOX SELECT ROW` / `EDIT ITEM` row positions).
  Measured on 21.2 LTS (100695).

## Null Safety

An attribute that was never set is **Null** unless the field has
`never_null="true"` ("Map NULL values to blank values", see
`skills/4dcatalog/SKILL.md`). Reading a property of Null, concatenating
Null with `+`, or comparing it with `<` / `>` raises a runtime error
(observed as error 15, incompatible operands).

```4d
// fails when birthDate is Null
$label:="Born "+String($e.birthDate)

// safe
$label:=($e.birthDate#Null) ? ("Born "+String($e.birthDate)) : ""
```

Test `#Null` before using an attribute value in an expression. The same
applies to N→1 relations: `$e.employer` is Null when the link is empty.
Do not change a field's `never_null` mapping merely to avoid guards: assess
existing NULL values, ORDA behavior and all affected paths, then obtain
explicit approval for each field before any policy change. See
[4dmandatory](../4dmandatory/SKILL.md) and
[4dcatalog](../4dcatalog/SKILL.md).

**Querying for null rows needs the literal in the query string in the
tested builds.** The parameterised form `query("lossEntryID = :1"; Null)`
matched **nothing** (0 rows, no error) on a nullable longint FK; write the null literal into
the string: `query("lossEntryID = null")` (or `query("lossEntryID Is
null")`). Same result either way; the `:1`-bound Null simply never binds.
Measured on 21.2 LTS (100695) against a table where 6 of 34 rows carry a
null FK. The same result was reproduced for a nullable longint field on
21 R5 build 100233 using isolated synthetic data.

**An observed empty-string round trip.** In a 21.2 LTS test, seeding
`"applicationID": ""` from JSON, saving via `$e.save()` and reading the
attribute on a fresh read gives **Null** (`Value type` = 255), not `""`:
`Length($appInfo.applicationID)` then raises `[59] 4D was expecting a
text expression` and assigning it to a typed `Text` variable raises
`[-10718] The 'null' value cannot be assigned…`. The in-memory entity
still reports text (Value type 2) until the row is re-read, so the
round-trip hides in single-process probes. When the test set
`never_null="true"` in the catalog ("Map NULL values to blank values"),
the same seed read back as empty text. Both variants were tested on
21.2 LTS (100695) with a fresh data file per run. This observation does not
justify mapping every non-PK field: mapping changes NULL semantics and is not
recommended by 4D for ORDA developments. Assess and approve any change per
field; prefer explicit Null handling when preserving existing behavior.

BLOB fields are Null until first written, and neither size spelling works
on Null: `$e.attachment.size` raises `[-10716] Object or Collection
Expected` and `Blob size($e.attachment)` raises `[54] Argument types are
incompatible` (returning 0). A stored BLOB attribute reads back as a
`4D.Blob` object (`Value type` = `Is object`), so `.size` works on it —
but the scalar `var $b : Blob` type has no `.size` member at all (see
`skills/4dlang/references/pitfalls.md`). Picture fields behave the same
way: an never-written Picture attribute is Null and
`Picture size($e.qrImage)` raises `[59] 4D was expecting a picture` —
guard `#Null` first, or test `Value type($e.qrImage)=Is picture`, which
Null fails in the same expression. Measured on 21.2 LTS (100691):

```4d
For each ($g; $guests)
    If ($g.invitationPDF#Null)
        $sizes.push(Blob size($g.invitationPDF))
    End if
End for each
```

**Re-read and cache considerations.** In that observed test, saving `""` to a
text attribute leaves the in-memory entity reading `""`, but a **reloaded**
entity reads `Null`. Display paths for nullable values need a Null guard
(`NzText`-style helper), and
any comparison against a reloaded value must be null-safe
(`($v=Null) || ($v="")`) -- a seed-vs-source record match fails without it.
In the observed FileMaker port, empty fields also dumped as NULL or absent
keys; check the actual source and export. Beware the entity cache when
verifying a round trip: `ds.X.all().first()` right after a save can
return the *same* entity object with the in-memory value, so a read-back that
looks non-Null proves nothing about the disk — `ds.X.get($id)` on a fresh
process (or after `CLEAR ENTITY SELECTION`) does. Measured on 21.2 LTS
(100695).

The same cache covers 1-to-N collections: after inserting child rows, an
already-loaded parent's `$e.children.length` can still report the old
count. Earlier guidance suggested re-reading the parent
(`ds.Parent.get($e.ID)`), but another `get` can return an in-memory cached
entity as noted above; do not assume it guarantees a fresh relation.
Preserve unsaved changes before any reload, check its result, and verify
relation counts through an independent read appropriate to the target
runtime. The stale count was observed on 21.2 LTS (100695) while porting
FileMaker join tables.

## Saving and Dropping

`.save()`, `.drop()` and `.lock()` return a status object; locking and stamp
conflicts return failure status. Other errors can be raised: on 21 R5 build
100233, saving a duplicate primary key entered `Catch` before `.save()`
returned. Handle raised errors as well as a returned failure status. Always
check `success` when a status is returned:

```4d
var $status : Object:=$e.save()
If (Not($status.success))
	throw(1001; "Entity save failed: "+$status.statusText)
End if
```

This example uses `throw`, available since 20 R2. Choose an error code and
handling mechanism appropriate to the application's target version; on older
versions use its supported error-handling pattern. Do not continue as though
the save succeeded.

`status` and `statusText` exist **only in case of error**
([entity.save()](https://developer.4d.com/docs/API/EntityClass#save)).
Earlier guidance reported that a log line such as
`"saved: "+$status.statusText` raised error 15 on the success path. Do not
rely on these properties being present after success; read them only inside
the `If (Not($status.success))` branch.

Only the **entity** methods return a status. `EntitySelection.drop()`
returns the entity selection (`JSON Stringify($sel.drop())` is
`"[object EntityCollection]"`), and reading `.success` on it raises
`[1500] The "success" attribute cannot be found in the "X" dataclass` --
attribute access on a selection resolves against the dataclass, so the
error names a table, not the mistake. The returned selection contains the
entities that could not be dropped; check its length and report failures
([entitySelection.drop()](https://developer.4d.com/docs/API/EntitySelectionClass#drop)).
`ds.X.all().drop()` targets **every** row: never use it on user or shared data
as routine cleanup. Even in tests, use a separately authorized disposable
datastore with verified independent backups, limit deletion to owned test
records, and verify the outcome. The return-type observation was measured on
21.2 LTS (100695).

* **Entity selections are shareable (non-alterable) by default**: the
  selections `query()` / `all()` / a relation return refuse in-place edits —
  `.add()` raises `1637 このエンティティセレクションは変更できません` (This
  entity selection cannot be altered). To grow a selection that backs a
  list box, make it alterable once where it is built
  (`ds.Orders.query(...).orderBy(...).copy()`) and keep it inside the
  process that owns the form; `.or(entity)` also works but returns a NEW
  selection, and assigning it back to the dataSource property re-renders
  the list and wipes the current-row highlight — prefer `.add()` on an
  alterable selection. Measured on 21.2 LTS (100695). An isolated 21 R5
  build 100233 test also reproduced the error for a query selection and
  successfully added to its copy; it did not test a list box.
* **A stale long-held entity.** An entity loaded
  at startup and saved much later (or after other code saved the same
  record) fails with `dk status stamp has changed` even though nothing
  "concurrent" is running — earlier saves in the same session advanced the
  stamp. Reloading refreshed the held entity in the observed 21.2 LTS
  (100695) case. `reload()` replaces in-memory content with stored values
  and can discard unsaved edits; do **not** reload immediately before save
  without preserving and reconciling intended changes. Check its returned
  status, handle a missing entity, and explicitly resolve conflicts before
  reapplying approved edits and saving. Consider `dk auto merge` only when
  its documented conflict semantics suit the operation.
* **A relation with `integrity="reject"` refuses `drop()` of a referenced
  parent at the datastore level.** In one 21.2 LTS (100695) test the error
  surfaced as a GUI dialog rather than a status that could be handled
  gracefully there. This held even when child rows kept only snapshot columns
  (a copied name/price), because the *relation* is what is checked, not
  the values. Check `$parent.childSelection.length>0` and refuse in the UI
  before calling `drop()`; handle a failure at deletion too, since the
  pre-check cannot rule out concurrent changes.
* **Optimistic locking** (default): `save()` fails with
  `dk status stamp has changed` when another process saved the entity after
  it was loaded.
* The documented `$e.save(dk auto merge)` behavior merges concurrent changes
  by another process or user to **different** attributes; it fails with
  `dk status automerge failed` when both changed the same attribute. The
  21 R5 beta reference excludes Picture, Object and
  Text attributes stored outside the record from auto merge; concurrent
  changes there can return `dk status stamp has changed`.
  `$status.autoMerged` tells whether a merge happened when the option is used.
  **Single-process observation:** on 21.3 LTS build 100719, an isolated
  sequential test cloned an entity immediately after its first save, changed
  different longint fields through the original and clone, and received
  `success: true` and `autoMerged: true` while the clone's changed field was
  stored as Null. A related run terminated tool4d with signal 11 before
  producing a result. Controls using independently loaded entities or a
  clone of a freshly loaded entity retained both changes. These tests did
  not exercise another process or user, so do not establish a conflict with
  the documented multi-process contract. The cause and scope are unresolved;
  verify the exact target build and entity lifecycle
  on disposable data before relying on auto-merge, and check persisted
  values as well as status. Preserve and reconcile unexpected results rather
  than retrying against user data. In a separate 21.3 LTS synthetic test,
  independently loaded entities changing the same longint returned
  `dk status automerge failed` and kept the first saved value.
* **Pessimistic locking:** `$e.lock()` fails with `dk status locked` when
  another process holds the lock. Call `.unlock()` as many times as
  `.lock()`; a lock is also released when no reference to the entity remains
  in memory.
* **Dropping a 1-to-N relation's children stales the parent's stamp.**
  After `$parent.childSelection.drop()` the parent entity object in memory
  no longer matches the table (its optimistic-lock stamp has advanced), so
  a following `$parent.drop()` fails with
  `Given stamp does not match current one for record# N` /
  `Cannot delete record` — reported in the log, swallowed by the ignored
  status. In that test, reloading the parent **after** dropping its children, then
  dropping the parent, avoided the stale-stamp ordering issue. Only perform
  this destructive sequence on an explicitly authorized selection: check
  the child `.drop()` result for entities not dropped, preserve any unsaved
  parent changes before reload, check the reload status, and check the parent
  `.drop()` status. Stop and report partial results on failure.

  The reload-before-children order still fails. Found in a test harness
  whose cleanup silently left rows behind, so the next run failed on the
  unique index ("Duplicated key") with no visible connection to the
  previous run. Measured on 21.2 LTS (100695).

### Save only on confirmation

Do not save a new entity before an edit dialog opens. A "New" button that
called `.save()` first left a blank record behind whenever the user
cancelled. Create it with `.new()`, pass it to the dialog, and `.save()` in
the OK/Save handler only. Derive anything that needs the primary key (an
order number such as `"SO-"+String(20000+$e.ID)`) right after that first
save, then save again. Check both save results and handle a failed second
save explicitly; the first save may already have persisted a record.

## Bulk Import -- `fromCollection()`

`fromCollection()` creates or updates records; it is not a preview.
Use only authorized data and targets, verify independent backups, test on a
disposable copy, and handle errors and possible partial writes. Do not assume
omitted properties preserve existing values. Load
`references/bulk-import.md` for mapping, keys, relations and the call shape.

## Entity Classes and Computed Attributes

`Project/Sources/Classes/<Dataclass>Entity.4dm`:

```4d
Class extends Entity

Function get fullName() : Text
	return String(This.firstName)+" "+String(This.lastName)
```

* `Class extends Entity` (or `EntitySelection`, `DataClass`,
  `DataStoreImplementation`) must match the parent class name exactly
  (case-sensitive). `DataStore.4dm` extends `DataStoreImplementation`:
  `Class extends DataStore` compiles with *Recursive class inheritance*
  (21 R4 100224, 21 R5 100227, 21.3 LTS 100719).
* **Forgetting the `Class extends Entity` first line fails at runtime, per
  dataclass, and the failure hides itself.** Every entity member call on
  that dataclass (`$e.save()`, `$e.drop()`, computed getters read from a
  form) raises `Unknown member method` (-10729), while dataclasses
  **without** any class file keep working -- so a form that saves a
  Classes entity fine and then fails to save a Children entity looks like
  a data or locking problem, not a class-header problem. The 4dlsp
  validator does flag it ("looks like a data model class but doesn't
  extend the appropriate superclass") -- run `4dlsp` on new entity class
  files instead of trusting the first headless run. Measured on 21.2 LTS
  (100691).
* A computed attribute is read like a stored one, including in forms
  (`Form.employee.fullName`). In `query()` and `orderBy()` it works but is
  evaluated sequentially unless the class also implements
  `Function query fullName($event : Object)` /
  `Function orderBy fullName($event : Object)` mapped to stored, indexed
  attributes.
* Make getters Null-safe: they run for every displayed row.
* Selection and dataclass functions, constructors, alias attributes, events
  (4D 21+), row filters and privileges: `references/data-model-classes.md`.

## Checklist

- [ ] Query values passed through placeholders, never concatenated (`references/queries.md`)
- [ ] Null searched with the literal `null`, not a placeholder
- [ ] Mixed `and` / `or` parenthesised
- [ ] `save()` / `drop()` / `lock()` status checked
- [ ] New entities saved on confirmation, not before the edit dialog
- [ ] Attribute values tested `#Null` before string or arithmetic use
- [ ] `$sel[$i]` copied to a variable before modifying or saving
- [ ] `fromCollection()` property names match attribute names exactly
- [ ] Changed `.4dm` validated with `4dlsp`
