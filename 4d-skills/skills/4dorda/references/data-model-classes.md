# Data Model Classes, Events, Access Rules

Load this when adding business logic to the data model: functions, computed
and alias attributes, events, filters, roles and privileges.

*Measured* means run with `tool4d` 21 R4 (100224), 21 R5 (100227) and 21.3 LTS
(100719). Roles, privileges and client/server execution come from the 4D
documentation: `tool4d` does not apply permissions.

## Where the Code Goes

| Need | Write |
|---|---|
| Logic for one record | `EmployeeEntity.4dm`: `Class extends Entity` |
| Logic for a selection | `EmployeeSelection.4dm`: `Class extends EntitySelection` |
| Finding or creating records | `Employee.4dm`: `Class extends DataClass` |
| Login, cross-table services | `DataStore.4dm`: `Class extends DataStoreImplementation` |
| Default values | `Class constructor()` in the entity class (4D 20 R10+) |
| Refuse a save | `Function event validateSave($event : Object) : Object` returning `{errCode: 1; message: "…"}` (4D 21+) |
| React to a save | `Function event afterSave($event : Object)` (4D 21+) |
| Limit visible rows per user | `Function event restrict() : cs.EmployeeSelection` in `Employee.4dm` |
| Allow a call from REST, Qodly or a remote datastore | `exposed Function …` |

Files go in `Project/Sources/Classes/`.

```4d
// Employee.4dm
Class extends DataClass

Function hiredBy($company : cs.CompanyEntity) : cs.EmployeeSelection
	return This.query("employer.ID = :1"; $company.ID)
```

```4d
// EmployeeSelection.4dm
Class extends EntitySelection

Function payroll() : Real
	return This.sum("salary")
```

They chain: `ds.Employee.hiredBy($company).payroll()`. Do not create these
objects with `cs.EmployeeEntity.new()`; use `ds.Employee.new()`.

## Entity Class: Attributes and Constructor

```4d
// ProductEntity.4dm
Class extends Entity

exposed Alias label name

Class constructor()
	This.status:="draft"

exposed Function get netPrice() : Real
	return (This.price#Null) ? This.price/1.2 : 0

Function set netPrice($value : Real)
	This.price:=$value*1.2

Function query netPrice($event : Object) : Object
	return {query: "price "+$event.operator+" :1"; parameters: [$event.value*1.2]}

Function orderBy netPrice($event : Object) : Text
	return "price "+$event.operator
```

* **Put every `Alias` line before the first function or constructor.** A
  function ends only at the next `Function`, so an `Alias` placed after the
  constructor becomes part of its code, and every `new()` then fails with
  -10716 *Object or Collection Expected* (*measured*).
* An alias follows relations (`Alias companyName employer.name`,
  `Alias projects assignments.project`), can be queried and keeps the indexed
  join. It cannot go through a scalar or object field: `Alias city info.city`
  raises 1643. An alias on another table's attribute is read-only (1516)
  (*measured*). Use a computed attribute there.
* Without `query` and `orderBy` functions a computed attribute is evaluated for
  every entity. With them, as above, the search runs on the stored `price` and
  its index. Pass `$event.value` through `parameters`, never into the string.
* A constructor runs for `new()` and `fromCollection()`, before values are
  assigned. It does not run for `clone()` or `CREATE RECORD`.
* Make getters Null-safe, as above: on a new entity `This.price` is still Null,
  and `This.price/1.2` raises error 15 (*measured*).
* A setter only changes memory; the caller still saves.

## Events

| Event | When | Can refuse |
|---|---|---|
| `event touched`, `event touched name` | a value is assigned | no |
| `event validateSave`, `event validateSave price` | before saving | yes |
| `event saving` | during saving; for external work that may fail | yes |
| `event afterSave` | after saving, successful **or not** | no |
| `event validateDrop`, `event dropping`, `event afterDrop` | same, for `drop()` | the first two |

`touched` needs 20 R10; the others need 4D 21. With an attribute name the event
runs only when that attribute was touched.

```4d
// ProductEntity.4dm
Class extends Entity

Function event touched name($event : Object)
	This.name:=Uppercase(This.name)

Function event validateSave price($event : Object) : Object
	If (This.price<0)
		return {errCode: 1; message: "The price must not be negative"; seriousError: False}
	End if

Function event afterSave($event : Object)
	If ($event.status.success)
		// notify, log, export: $event.savedAttributes lists what was written
	End if

Function event validateDrop($event : Object) : Object
	If (This.status#"TO DELETE")
		return {errCode: 2; message: "Mark the product TO DELETE first"}
	End if
```

What the caller sees (*measured*):

| Refused by | `save()` returns | Raises an error |
|---|---|---|
| `validateSave`, `seriousError: False` (default) | `success: False`, `dk status validation failed`, details in `errors` | no |
| `validateSave`, `seriousError: True` | `dk status serious validation error` | yes: use `Try` |
| `saving` | `success: False`, *Other Error* | yes, always |

* So a caller that ignores the status loses a refused save **silently**.
* `afterSave` also runs after a refused save: test `$event.status.success`.
  Never save or drop `This` in its own after-event.
* `fromCollection()` **stops at the first refused object and keeps the ones
  already saved**. For all or nothing, wrap it:

  ```4d
  ds.startTransaction()
  Try
  	ds.Product.fromCollection($data)
  	ds.validateTransaction()
  Catch
  	ds.cancelTransaction()
  End try
  ```

* `SAVE RECORD`, `DELETE RECORD` and imports made with classic commands skip
  events. Triggers cover both styles; events do not lock the table.
* Events run on the server. `local Function event touched …` runs on the
  client, which a form needs for immediate feedback.

## Filtering Rows per User

```4d
// Company.4dm
Class extends DataClass

Function event restrict() : cs.CompanySelection
	Case of
		: (Session=Null)
			return Null  // no filter: decide this deliberately
		: (Session.storage.sales#Null)
			return This.query("countryCode = :1"; Session.storage.sales.country)
		Else
			return This.newSelection()  // unknown user: nothing
	End case
```

* **Returning Null, or nothing, removes the filter.** End with
  `This.newSelection()` so that an unforeseen case shows nothing.
* It applies to `all()`, `query()`, `get()`, `getCount()` and related entities
  (a filtered-out parent reads as Null). It does not apply to classic commands
  (*measured*).
* It does **not** apply to criteria in a query on *another* dataclass:
  `ds.Employee.query("employer.name = :1"; "Hidden Co")` still finds employees
  of a company the user cannot see (*measured*). Restrict each dataclass that
  would give something away.
* Use indexed attributes: the filter runs for every selection.

## Roles and Privileges

Permissions protect **web and REST sessions** (REST, Qodly, `Open datastore`,
code run in a web process). They never apply to desktop client/server,
standalone code or `tool4d`, so they cannot be tested there; use `restrict`,
or checks in your functions, for desktop users.

`Project/Sources/roles.json`, closed by default:

```json
{
  "forceLogin": true,
  "restrictedByDefault": true,
  "privileges": [
    {"privilege": "viewProducts", "includes": []},
    {"privilege": "editProducts", "includes": ["viewProducts"]}
  ],
  "roles": [
    {"role": "sales", "privileges": ["viewProducts"]},
    {"role": "manager", "privileges": ["editProducts"]}
  ],
  "permissions": {
    "allowed": [
      {"applyTo": "Product", "type": "dataclass",
       "read": ["viewProducts"], "create": ["editProducts"],
       "update": ["editProducts"], "drop": ["editProducts"]},
      {"applyTo": "Product.discount", "type": "method", "execute": ["editProducts"]}
    ]
  }
}
```

The login function gives the session its role:

```4d
// DataStore.4dm
Class extends DataStoreImplementation

exposed Function authentify($credentials : Object) : Text
	// === so that "@" in the name is not a wildcard
	var $user : cs.UserEntity:=ds.User.query("name === :1"; $credentials.name).first()
	If ($user#Null)
		If (Verify password hash($credentials.password; $user.passwordHash))
			Session.setPrivileges({roles: $user.role})
			return "ok"
		End if
	End if
	return "Wrong name or password"  // same answer for both cases
```

* **`exposed` and permissions are separate gates.** A function needs both: not
  `exposed` gives -10729 *Unknown member method* remotely, whatever the role.
* A dataclass permission **replaces** the `ds` one for that action, an
  attribute permission is required **in addition**. `update` and `drop` also
  need `read`. `"read": []` means "not set", not "nobody".
* `promote` lends a privilege to a function while it runs, so a user can call
  a function that reads a table they cannot read. It does not grant `execute`.
* Whatever `guest` may do, every session may do.
* Declare a privilege before another one includes it. An entry with an unknown
  privilege is **ignored**, which leaves the resource open unless
  `restrictedByDefault` is true.
* `roles.json` is read at startup. Check for `Roles_Errors.json` in the Logs
  folder then, and refuse to start in production when it exists.
* `exposed onHTTPGet Function` can be triggered by a link on another site: use
  it only to return content, never to change data.

## Sharing Logic: Singletons

Rules that belong to no table go in a shared singleton, called with
`cs.Pricing.me.rate()`:

```4d
// Pricing.4dm
property current : Real

shared singleton Class constructor()
	This.current:=0.1

shared Function setRate($rate : Real)
	This.current:=$rate

Function rate() : Real
	return This.current
```

Each machine has its own instance in client/server. `server Function` runs on
the server's instance; see `client-server-and-debugging.md`.

References:
- Data model classes: https://developer.4d.com/docs/ORDA/ordaClasses
- Entity events: https://developer.4d.com/docs/ORDA/orda-events
- Restricting entity selections: https://developer.4d.com/docs/ORDA/entities#restricting-entity-selections
- Roles and privileges: https://developer.4d.com/docs/ORDA/privileges
- `authentify()`: https://developer.4d.com/docs/REST/authUsers
