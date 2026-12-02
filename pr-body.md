Third round of findings from porting the Claris FileMaker sample 「食品ロス管理」 (app 0131) to a 4D 21.2 project, following #154/#156.

## 4dmethods — a project-method file holds exactly one method

Appending helper `Function` blocks after the main body of a `.4dm` project method (the habit that works in class files) creates nothing callable: `tool4d-lsp-stdio check-syntax` reports **0 diagnostics**, but every call aborts at runtime with `[-10508] Project method not found`. Documented with the fix (helpers go in a class or separate files), found in a headless self-test method.

## 4dorda — relation attributes take entities, not PKs; null queries need the literal

- `$item.food := 12` (a longint PK into a relation attribute) passes `check-syntax` — the attribute is type-agnostic to the analyzer — and aborts at runtime with `[1508] Wrong value type passed to the "food" attribute`. Seed-time lookup maps must store entity objects (`$foodIds[$uuid]:=$food`), not `.ID` values.
- `query("attr = :1"; Null)` matches **nothing** on a nullable FK (0 rows, no error); the null literal must go into the query string: `query("attr = null")`. Verified against a table with 6 null-FK rows out of 34.

## 4dlang pitfalls

- **Subscripts obey the left-to-right rule too**: `$dayNames[$d.dayOfWeek-1]` is `($dayNames[$d.dayOfWeek])-1` — error 15 at runtime, 0 diagnostics; and inside an entity-class computed attribute the failure surfaces as the *getter* returning empty, not as a crash at the reading line.
- **Date objects have no `.dayOfWeek`** — weekday arithmetic is the `Day number` command (1–7, Sunday=1, and **2 for a null date**, so guard nulls first).
- **`Length(Null)` raises error 59** — a nullable entity attribute needs a `Not($x=Null)` guard before `Length`.
- **`Folder(fk desktop)`** — the constant is `fk desktop folder`; the wrong name parses as an undefined variable and aborts with `[59] 4D was expecting a text expression`.
- **Error-handler recursion trigger**: `Last errors` properties (`$e.message`, `$e.method`) can be Null, so concatenating them inside the handler raises error 15 again and re-enters the handler until `-9996 Stack is full`. Guard each property with `Value type(...) = Is text`.

## 4dform property reference

- **`style` has no `"default"` value** — schema enum is `regular`/`toolbar`/`bevel`/…/`flat`; the plain look is `"regular"` and Return-key behaviour is the separate `defaultButton: true` property.
- **A `text` object ignores its `dataSource` entirely** — a static text object bound to `Form.dateLine` renders only its `text` property, on screen and in a printed PDF alike, with no error. Dynamic values need a non-enterable `input` (`enterable:false`, `borderStyle:"none"`, `fill:"none"`). Found when a printed PDF produced bare labels (`登録日:`) with no values.
