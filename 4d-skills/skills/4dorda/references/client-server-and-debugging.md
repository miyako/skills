# Client/Server, Performance, Debugging, Parameters

Load this when ORDA code is slow, sends too many requests, must be inspected,
or needs a non-default setting.

*Measured* means run with `tool4d` 21 R4 (100224), 21 R5 (100227) and 21.3 LTS
(100719). Client/server behaviour comes from the 4D documentation; measure it
on your own server with the request log below.

## Which Tool for Which Symptom

| Symptom | Use |
|---|---|
| Slow query | `queryPlan` / `queryPath`: is an index used? |
| Slow list or loop on a client | request log, then an optimization context |
| Client shows old values | `$sel.refresh()`, `$e.reload()`, cache timeout |
| Slow function on an entity, client side | default (server) or `local` execution |
| Wrong result from a query | plan, then each criterion's `recordsfounds` in the path |

## Inspecting a Query

```4d
var $sel : cs.EmployeeSelection
$sel:=ds.Employee.query("salary > :1 and employer.name = :2"; 1500; "Acme"; {queryPlan: True; queryPath: True})
File("/LOGS/plan.json").setText(JSON Stringify({plan: $sel.queryPlan; path: $sel.queryPath}; *))
```

Both are **objects** on the resulting selection (*measured*):

| In the plan | Meaning |
|---|---|
| `[index : Employee.salary ] > 1500` | the index is used |
| `Company.name === Acme` | no index: every record is read |
| `Join on Table : Company : Employee.companyID = Company.ID` | the join, with its own `subquery` |
| `[index : Employee.lastName ] LIKE @mi@` | the index is used, but a leading `@` cannot jump to a position in it |

`queryPath` adds `time` (ms) and `recordsfounds` per step. 4D may choose a
sequential search on small tables, so judge on realistic data. For classic
code: `DESCRIBE QUERY EXECUTION(True)`, then `Last query plan`.

## Small Evaluation Helpers

```4d
// what does this dataclass offer?
$attributes:=OB Keys(ds.Employee)
$about:=ds.Employee.employer  // kind, relatedDataClass, inverseName, indexed…

// look at data without a form
$rows:=ds.Employee.all().slice(0; 5).toCollection("lastName, employer.name")

// what would save() write, and what changed since?
$changed:=$e.touchedAttributes()
$conflicts:=$e.diff(ds.Employee.get($e.ID))  // attributeName, value, otherValue

// time one expression
$start:=Milliseconds
$n:=ds.Employee.query("salary > :1"; 1500).length
$elapsed:=Milliseconds-$start
```

To test code that writes, run it in `ds.startTransaction()` …
`ds.cancelTransaction()`. A headless run needs a data file:
`tool4d --project … --startup-method … --create-data --data …`
([4dcli](../../4dcli/SKILL.md)); use a scratch data file, not the user's.

## Seeing the Requests

```4d
// on the client: in memory
ds.startRequestLog(50)
// … the code to examine …
ds.stopRequestLog()
$log:=ds.getRequestLog()  // index 0 is the most recent
$slowest:=$log.max("duration")
```

* On the server, pass a file: `ds.startRequestLog(File("/LOGS/orda.jsonl"))`.
* In single-user mode there are no requests to log: a number raises 1646
  *Expecting a file*, and a file is never written (*measured*). Use
  `queryPath` there.
* The server log can leave out response bodies: `srl log no response`,
  `srl log response without body`. Logs contain user data; delete them.
* One request per loop turn is the usual finding: see the next section.

## Optimization Contexts

In client/server, 4D learns during the first iteration which attributes the
code reads from a selection, then loads only those, 80 entities at a time. This
is automatic for list boxes and `For each`. Help it in these cases:

```4d
// same screen, new search: reuse what was learned
var $settings : Object:={context: "employeeList"}
$sel:=ds.Employee.query("lastName = :1"; $name+"@"; $settings)

// skip the learning phase: declare the attributes at startup, on the client
ds.setRemoteContextInfo("employeeList"; ds.Employee; "lastName, salary, employer.name"; "main"; 40)
```

* **One context per screen or job.** A context grows with every attribute read
  through it; sharing one between a list and a detail page loads everything
  for both.
* In a list box use the **Current item** expression for the detail panel, not
  `$sel[$i]`: it has its own context, which `"currentItem"` as fourth argument
  configures.
* Collect learned contexts with `ds.getAllRemoteContexts()` and paste them into
  the startup code. `$sel.getRemoteContextAttributes()` shows one selection's.
* Limit children per parent: `"name, employees:20, employees.lastName"`.
* `queryPlan` and a context can be passed in the same settings object.

## Fewer Requests

* Ask for the result, not the entities: `toCollection("lastName, employer.name")`,
  `extract()`, `sum()` or `length` instead of a loop that adds up entities.
* Do not query inside a loop. Read relations from the parent, or fetch all rows
  once with `query("ID in :1"; $ids)`.
* Data model functions run **on the server** by default: one request for the
  call, however many queries it makes. Put multi-step work there.
* `local Function` runs on the client. Use it only when everything it reads is
  already loaded, such as an age from a birth date or a check before `save()`.
  A `local` function that queries is slower than the default.
* Server-side functions run preemptively when compiled: they must be
  thread-safe, and the compiler does not report it.

## Cache and Freshness

Entities read by a client stay in its ORDA cache for 30 seconds.

| Goal | Write |
|---|---|
| Reload one entity | `$status:=$e.reload()` (drops unsaved changes) |
| Expire a selection's data | `$sel.refresh()` |
| Drop deleted entities from a selection | `$sel:=$sel.clean()` |
| See new matching records | run the query again |
| Rarely changing table | `ds.Country.setRemoteCacheSettings({timeout: 600; maxEntries: 1000})` |
| Empty the cache | `ds.Country.clearRemoteCache()` |

A selection is a fixed list. An entity deleted elsewhere stays in `length` and
reads as Null (*measured*): test for Null in loops.

## Selections Between Processes

* `query()`, `all()` and relations return **shareable** selections: they can be
  put in `Storage` or passed to a worker, but `.add()` raises 1637.
* `newSelection()`, `Create entity selection()` and `.copy()` return
  **alterable** ones: `.add()` works, storing in `Storage` raises -10721.
* `$sel.copy(ck shared)` makes a shareable copy.
* On a client, a selection received from the server is always shareable; call
  `.copy()` on the client to alter it.
* `ds.makeSelectionsAlterable()` changes the default for the whole
  application. It exists for old projects; avoid it in new code.

## Parameters You Can Change

| Where | Property | Default |
|---|---|---|
| `query()` settings | `parameters`, `attributes`, `args` | none |
| `query()` settings | `allowFormulas` | True: pass False for text typed by users |
| `query()` settings | `context`, `queryPlan`, `queryPath` | none, False, False |
| `all()`, `get()` settings | `context` | none |
| `setRemoteContextInfo` | page length | 80 |
| `setRemoteCacheSettings` | `timeout`, `maxEntries` | 30 s, 30,000 (minimum 300) |
| `newSelection(dk keep ordered)` | ordered selection | unordered |
| `extract("status"; ck keep null)` | keep Null values | nulls dropped |
| `toCollection(…; dk with primary key+dk with stamp)` | add `__KEY`, `__STAMP` | left out |
| `save(dk auto merge)` | merge changes to different attributes | fail on any change |
| `drop(dk force drop if stamp changed)` | ignore the stamp | fail |
| `lock(dk reload if stamp changed)` | reload before locking | fail |
| `Open datastore` | `hostname`, `idleTimeout`, `tls` | port required, 60 min, False: set `tls: True` |

`extract()` drops nulls by default, so two extracted lists may not line up: use
`ck keep null`, or extract both attributes in one call
(`extract("lastName"; "name"; "status"; "status")`).

## Remote Datastores

```4d
var $remote : 4D.DataStoreImplementation
$remote:=Open datastore({hostname: "erp.example.com:443"; tls: True}; "erp")
If ($remote#Null)
	$answer:=$remote.authentify($credentials)
	$sel:=$remote.Employee.query("lastName = :1"; "S@")
End if
```

Only tables, fields and functions exposed to REST are visible. Transactions
are separate: `$remote.startTransaction()`; `START TRANSACTION` covers only
`ds`. A licence may be used on the server.

## Incremental Synchronisation

With data change tracking enabled in the Structure Editor (a `__GlobalStamp`
field per table and a `__DeletedRecords` table), only the changes need to be
read:

```4d
$changed:=ds.Employee.query("__GlobalStamp > :1"; $lastStamp)
$deleted:=ds.__DeletedRecords.query("__Stamp > :1 and __TableName = :2"; $lastStamp; "Employee")
$lastStamp:=ds.getGlobalStamp()
```

Keep `$lastStamp` in a Real. `getGlobalStamp()` returns 0 when tracking is off.

References:
- Client/server optimization: https://developer.4d.com/docs/ORDA/client-server-optimization
- `DataStore` class: https://developer.4d.com/docs/API/DataStoreClass
- Remote datastores: https://developer.4d.com/docs/ORDA/remoteDatastores
- Global stamp: https://developer.4d.com/docs/ORDA/global-stamp
