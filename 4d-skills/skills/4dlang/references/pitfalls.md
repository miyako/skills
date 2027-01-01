# 4D Language Pitfalls

Language constraints and rules that can compile cleanly but behave differently
from what an agent used to other languages expects. Look up exact signatures with the lookup tools
(`skills/4dlang/SKILL.md`); validate with `skills/4dlsp/SKILL.md`.


## Operators

| Pitfall | Rule |
|---|---|
| No arithmetic precedence | Expressions are evaluated strictly left to right: `3+4*5` is `35`. Write `3+(4*5)`. |
| A comparison mixed with arithmetic | Write `This.selected=($i-1)`: without parentheses the comparison runs first. `This.selected=$i-1` is `(This.selected=$i)-1`: a Boolean minus a number, which raises error 15 *This operation is not compatible with the two arguments* **at runtime only**. `validate`, `check-syntax` and `Compile project` (`success:true`) all pass. The same applies inside a ternary condition: `(a=$i-1) ? x : y`. Under an `ON ERR CALL` handler the erroring statement is **aborted and the method continues**, so inside a test harness the assertion that carries the bad expression never runs while the suite stays green -- a port of Claris sample app 0117 had `(ds.Loans.all().length=$n+1)` dead in exactly that way; a suite can report PASS with assertions silently skipped. Not every error resumes this way: some abort the method despite the handler (`skills/4dfmp12/SKILL.md`, JSON seed files). |
| Subscripts are parsed on their own | Brackets delimit the index: `$names[$i-1]` reads element `$i-1`. The index is itself evaluated left to right, so `$names[$i+1*2]` is element `($i+1)*2`. An earlier report that `$names[$i-1]` raised error 15 in an entity-class computed attribute on 21.2 LTS (100695) did not reproduce with a plain collection on 21 R4 (100224), 21 R5 (100235) or 21.3 LTS (100719, interpreted and compiled); 21.2 was not retested. |
| Silent layout errors from the same rule | Parenthesise each sub-expression: `$x+$w/2` is `($x+$w)/2`. Where no type error results, the value is just wrong: `$off+($a-$b)*$k` is `($off+($a-$b))*$k`. Geometry, centring and scale code (SVG, form coordinates) draws plausibly but in the wrong place. Compute a repeated test once (`$sel:=(…=($i-1))`). |
| `#=` for "not equal" | Write `If ($n#$m)`: inequality is `#`, and `#=` is not an operator. There is no compound `#=` ([Operators](https://developer.4d.com/docs/Concepts/operators)). `If ($n#=$m)` passes `tool4d-lsp-stdio validate` with 0 diagnostics and fails only at runtime (`[55] A Boolean argument was expected`), with `Error line` pointing at the method's **first** line instead of the statement. Measured on 21 R5 (100233). |
| `&&` / `\|\|` have no precedence over each other | `$a \|\| $b && $c` is `($a \|\| $b) && $c`. Parenthesise every operand of a mixed condition. |
| Negation | Use `Not($x)`. `!` delimits date literals (`!2026-01-21!`); `not` / `!` as negation exist only inside ORDA query strings. |
| Text `=` is not exact | `"a"="A"` is True (case ignored), and `@` in the right operand is a wildcard (`"abcd"="ab@"` is True). The same holds in `Case of` branches such as `:($x="abc")` and for `#`. |
| Exact text comparison | Compare `Character code` of each character; test a literal `@` with `Character code(At sign)`. |
| No implicit number-to-text conversion | `"count: "+$count` fails (*These operators cannot be used together*, or a compile error on the analyzer): wrap every number, `"count: "+String($count)`. The same applies to `Real`, `Integer` and object/collection `.length` values. |
| `~=` is not a regex or "matches" operator | Use `Match regex("^/"; $path)`; `$path~=^/` raises *These operators cannot be used together* [50]. 4D has no bare regex comparison operator. |
| Ternary in an inferred declaration | Declare the type when ternary branches are expressions: `var $label : Text:=...`. `var $label:=$ok ? "Ready" : String($n)+" left"` was inferred as Variant (`check-syntax` 550.11). |
| Index on a parenthesised expression | `return ($all[$k]=Null ? $all.en : $all[$k])[$name]` compiles in 4D 21 R5 (100235) and 21.3 LTS (100719), but the 21.1 tool4d stops with *Syntax error*, followed by a misleading *The variable $NAME has not been explicitly declared*. Put the expression in a typed variable and index that: `var $texts : Object`, `$texts:=$all[$k]=Null ? $all.en : $all[$k]`, `return $texts[$name]`. A clean compile on a newer build says nothing about the oldest version a project supports: see `skills/4dproject/SKILL.md`. |
| `If` conditions must be parenthesized | `If Not($x)` fails with error 37 *A ":=" was expected* plus one orphaned `End if` error per following block — every subsequent `If`/`For` block in the method reports a syntax error. Write `If (Not($x))`. Measured on 21.2 LTS (100695). |
| Line continuation | A trailing `\` continues the statement on the next line ([Code on several lines](https://developer.4d.com/docs/Concepts/quick-tour)). Checked on 21 R4 (100224), 21 R5 (100235) and 21.3 LTS (100719, interpreted and compiled). Without it a statement ends at the line end. |
| Text `+` Boolean does not parse | `"found="+Bool($b)` aborts with `[15] This operation is not compatible with the two arguments` (Text + Boolean). The error is reported against an **earlier line** than the offending statement, which sends debugging in the wrong direction. Use `String($b)` or `Choose($b; "yes"; "no")`. Measured on 21 R5 (100189). |

Reference: https://developer.4d.com/docs/Concepts/operators,
https://developer.4d.com/docs/Concepts/string

## Paths, File and Folder

Choose the constructor's path type to match the supplied string's syntax:

| Value | Convention | Construct with |
|---|---|---|
| `Get 4D folder(...)` (e.g. `Database folder`) | HFS system path, **volume-qualified** on macOS (`Macintosh HD:Users:...:`), `:`-separated | `Folder(...; fk platform path)`, then colon-join children |
| `.platformPath` of a 4D object | Platform syntax: HFS on macOS, Windows path on Windows | `File(x; fk platform path)` |
| path produced by Python, a shell or a CLI | POSIX (`/Users/...`) | `File(x; fk posix path)` |
| 4D filesystem path | POSIX-style contextual root, e.g. `/DATA/info.txt` | `File("/DATA/info.txt")` (default `fk posix path`) |

On macOS, passing an HFS path to `File()` / `Folder()` without a kind raises
`[3] A valid posix path was expected`; the constructor then yields Null and
later accesses cascade into `[-10716] Object or Collection Expected` /
`[55] A Boolean argument was expected` (the first error is the real one).

* Pass `fk platform path` when the string came from `Get 4D folder`,
  `.platformPath`, `Select folder`, the `DOCUMENT` system variable set by
  `Select document`, or an element of its selected-documents array. The
  *return value* of `Select document` is the file **name** only, so
  `File($returned)` fails; read the full path from `DOCUMENT`. Or convert first:
  `File(Convert path system to POSIX($systemPath))`. On Windows the value is
  already a platform path, so branch on `Is Windows` rather than converting
  unconditionally.
* `File("/tmp/x.png")` (POSIX) works as-is, and `Folder("/RESOURCES/...")`
  uses a contextual 4D filesystem root. These constructors require absolute
  paths; filesystem paths resolve to absolute paths. The failure is easy to miss because
  the POSIX branch succeeds and the system path shows up only on the
  machine-specific branch.
* See the official [File command](https://developer.4d.com/docs/21/commands/file)
  and [Pathnames](https://developer.4d.com/docs/21/Concepts/paths) documentation
  for path types and filesystem roots.
* `Folder(<HFS path>; fk platform path).posixPath` returns **empty**: a Folder
  configured from an HFS path has no POSIX form. Convert explicitly with
  `Convert path system to POSIX($folder.platformPath)`.
* The reverse also fails: a `.platformPath` (HFS) given to
  `File(x; fk posix path)` raises the same error at runtime, which in a
  headless run looks like a dead method with no output. Give each consumer the
  convention it names, and convert at the boundary rather than once for the
  whole call chain.
* A worker, callback or `--user-param` payload does not inherit your
  convention: decide one spelling for the boundary and convert on the sending
  side (see `skills/4dcli/SKILL.md`, "Path Arguments").
* Picture reads follow the same rule and fail **without an error**:
  `READ PICTURE FILE($file.path; $pic)` and `$file.picture` both hand back a
  Picture of size 0 (no `ON ERR CALL` fires, the value type is still
  `Is picture`), while `READ PICTURE FILE($file.platformPath; $pic)` decodes
  the very same PNG. A blank picture in a form after a headless run is usually
  this, not a codec problem: check `Picture size($pic)>0`. Measured on 21.2 LTS
  (100694), macOS.
* `4D.File.getContent()` returns a **`4D.Blob` object**
  ([File.getContent()](https://developer.4d.com/docs/API/FileClass#getcontent)),
  not a scalar `Blob`; its one property is `size`. Assigning it where a
  scalar `Blob` is expected raised `[-10716] Object or Collection Expected`
  even though the file is readable. Declare the receiver as `4D.Blob`, use
  `$file.size` for the length, or read the bytes into a scalar `Blob` with
  `DOCUMENT TO BLOB($file.platformPath; $blob)` (system path). Measured on
  21.2 LTS (100694), macOS.
* `4D.SystemWorker.new` takes a POSIX `commandLine` on macOS, so build it from
  `File(...; fk posix path).platformPath`, never by concatenating an HFS
  folder path with a name.
* `File.path` / `Folder.path` return **path tokens unresolved**: a file
  built as `File("/RESOURCES/qr/qr.html")` reports `/RESOURCES/qr/qr.html`
  even though no such directory exists on disk. The tokens are only valid as
  4D path arguments; for anything outside 4D (a web-area `baseURL`, a shell
  command) build a real URL:
  `"file://"+Convert path system to POSIX(File("/RESOURCES/...").platformPath)`
  (`platformPath` alone is HFS). Measured on 21.2 LTS (100691). Classic
  commands that take a pathname belong to "outside" too: filesystem tokens
  are meant for the `File` and `Folder` commands
  ([Pathnames](https://developer.4d.com/docs/Concepts/paths)), so pass
  `.platformPath` to `SET PRINT OPTION(Destination option; 3; ...)`,
  `READ PICTURE FILE` or `DOCUMENT TO BLOB`. With a `/PACKAGE/...` string
  `SET PRINT OPTION` wrote no PDF anywhere and reported no error (21 R5
  100233).
* Feeding a bare path to `WA OPEN URL` fails **silently** on macOS — the
  web area stays black with no error and no `onUrlLoadingError` event; the
  URL must carry the protocol (`"file://"+$posixPath`, three slashes — the
  POSIX path already starts with `/`). Details and the `$4d` bridge:
  `skills/4dform/references/objects/webArea.md`.
* Writes through a POSIX path are reliable on macOS; the "silent write
  failure" noted for `tool4d` applies to arbitrary locations, so prefer the
  database folder for evidence.
* A `Folder` object's `.platformPath` ends with the separator, so
  `Folder(...).platformPath+"/name.pdf"` creates a file literally named
  `:name.pdf` (the `/` becomes part of the name). Build children with
  `Folder(...).file("name.pdf").platformPath` instead. Measured on 21.2 LTS
  (100695), macOS.

## Shared objects: `Storage`

Assigning a property on the shared `Storage` object without entering `Use`
raises `-10719 Shared Object needs a "Use" before altering a property` at
runtime (the analyzer does not catch it). Wrap every first write:

```4d
Use (Storage)
	Storage.captureWindow:=0
End use
```

A property of `Storage` can only hold a shared object, a shared collection or
null, even inside `Use`: `Storage.flag:=True` fails at runtime with `A property
of Storage can only be a shared object, a shared collection or null` (the
analyzer does not catch it). Keep scalars in one shared object:

```4d
Use (Storage)
	Storage.tour:=New shared object("open"; True; "window"; Current form window)
End use
```

The same `Use` rule applies to shared objects returned by `New shared object`
and to reading properties inside a preemptive process.

A `Storage` object **restored from a data file** (the second launch of the
same application) refuses a nested write in both shapes:

```4d
$settings:=This.settings          // Storage.demo_settings
Use ($settings)
	$settings.language:=2          // [-10702] You are trying to write to a
End use                            // non-writable object property
```

```4d
Use (Storage)
	Storage.demo_settings.language:=2   // [-10719] Shared Object needs a "Use"
End use                                 // before altering a property
```

Only a write to `Storage`'s **own** property is accepted in every case, so
replace the object instead of mutating it:

```4d
Use (Storage)
	Storage.demo_settings:=New shared object("language"; $language)
End use
```

A `tool4d --dataless` run never restores `Storage`, so no headless test can see
either error: the suite stays green while the application cannot start. Open the
built application once with a real data file (measured on 21.2 LTS 100695,
macOS; the failing write was inside `On Startup`, where the dialog is modal).

## Objects and Literals

* Keys written in a `{}` literal must be valid identifiers (start with a
  letter, `_` or `$`; no spaces, dashes or dots). For other names use
  `New object("first name"; $v)` or `$o["first name"]:=$v`.
* A computed key holding a **member access** (`$map[$entity.fmUID]:=$entity.ID`)
  runs fine in the tool4d interpreter but `tool4d-lsp-stdio validate`
  rejects it (`Syntax error` at the assignment line, then cascading
  `Missing trailer` / `Try without End try` errors). Copy the key into a
  local first: `$key:=$entity.fmUID` then `$map[$key]:=$entity.ID`.
  Measured on 21.2 LTS (100691).
* Reading a property of an **undefined** property returns undefined;
  reading a property of a **Null** value raises an error. Guard with
  `#Null` (entity attributes: `skills/4dorda/SKILL.md`). The same applies
  to a **null entity attribute read into a `Variant`**: `$d:=$e.nullableDate`
  raises (observed as error 58 under an error handler, which then silently
  skips the rest of the branch) — only the comparison form
  `$e.nullableDate=Null` is safe. Measured on 21.2 LTS (100695).
* `JSON Parse` **converts ISO date strings to dates**: `JSON Parse('{"d":
  "2023-10-01"}')` yields a `C_DATE` (`Value type` = Is date), not text.
  A text-only reader built to tolerate missing keys
  (`Value type($o.k)=Is text` → `""`) therefore silently drops every
  date-typed field — no error, just empty values, which can also flip
  decisions derived from them. The same key can arrive as text or date
  depending on the value, so read date-bearing JSON through a
  Variant-typed helper that handles `Is date` and `Is text` (return the
  date as-is, `Date($v+"T00:00:00")` for a 10-character ISO string, a sentinel
  otherwise). Measured on 21.2 LTS (100695); `String()` of the converted
  date renders localized (`2023/10/01`), not ISO.
* Large inline literals (long text, big `{}` / `[]` blocks) can fail
  silently: observed as the expression evaluating to Null once the source
  exceeds roughly 32 KB in compiled mode. Keep data in a file under
  `Resources/` and load it: `JSON Parse(File("/RESOURCES/data.json").getText())`.
* Numeric object properties are always **Real**: `Value type($o.count)`
  is `Is real` even for `New object("count"; 42)` or an integer parsed
  from JSON. A guard such as `Value type($o.count)=Is longint` is never
  true and silently skips its branch. Accept `Is real` (add `Is longint`
  only for values that are not object properties) and check integrality
  separately if it matters.
* **Collections are 0-based**, while arrays are 1-based. `$c[0]` is the
  first element, `$c.length` is the count, so the array idiom
  `For ($i; 1; $c.length)` skips element 0 and then raises
  `Index in collection is out of range (-10713)` on the final pass.
  Iterate `For ($i; 0; $c.length-1)` or use `For each ($item; $c)`.
* **Text values have no `.length` member.** `Form.log.length` (or
  `$t.length`) compiles unnoticed and raises `[54] Argument types are
  incompatible`-adjacent runtime errors — observed as `Object or Collection
  Expected` in the GUI interpreter and as `[-9996] Stack is full (too much
  recursion or nested calls)` under tool4d 21.2 LTS (100694), both pointing
  at the same member access on a Text. Use the `Length(...)` command;
  `.length` is valid on Collections and Objects only. In interpreted runs
  the failure is position-dependent: `$s[$s.length-1]` is fine, but a
  comparison such as `If ($top.length>60)` throws `[-10716] Object or
  Collection Expected` (21.2 LTS 100695 reported error 55 *A Boolean argument was expected* for the same shape; with an error handler swallowing it, the branch is
  skipped and truncation silently never happens); the analyzer reports no
  diagnostic either way (tool4d 21 R5, 100189). A headless smoke suite can
  miss it entirely when the call lives in a form method (see the
  GUI-vs-tool4d note below).
* **A scalar `Blob` has no `.size` member.** `var $b : Blob` … `$b.size`
  compiles unnoticed and raises `[-10716] Object or Collection Expected` at
  runtime. Use the `Blob size($b)` command. A **`4D.Blob` object** (e.g. a
  BLOB entity attribute read through ORDA, `Value type` = `Is object`) does
  have `.size` — but on an attribute that is **Null** the same `.size`
  raises the same -10716, so guard `#Null` first either way. Measured on
  21.2 LTS (100691).
* **Classic BLOB byte indexing (`$b{$i}`) fails at runtime under tool4d.**
  `var $b : Blob` + `TEXT TO BLOB($t; $b; UTF8 text without length)` +
  `$ch:=$b{$i}` passes `tool4d-lsp-stdio validate` with 0 diagnostics but
  raises `[53] Indice out of range` on **every** indexed access on 21.2 LTS
  (100694); with an error handler installed the failure surfaces as one
  trailing `[53]` per loop pass after the run's own summary, which reads
  like an unrelated crash. Read bytes without indexing — e.g. compute the
  UTF-8 bytes arithmetically from `Character code` when percent-encoding.
  Measured on tool4d 21.2 (100694); not re-tested in the IDE.
* Not every member returns `This`: `$e.fromObject($o)` returns nothing,
  so `$e.fromObject($o).save()` fails. Check the return type with
  `4dlang` before chaining.
* `4D.File.name` is the **display name without the extension**: `cube.stl`
  reads as `cube`. Building a path back from a collected `.name` produces
  `.../cube` and a "file not found" from whatever consumes it. Use
  `.fullName` whenever the name must round-trip into a path, and
  `.extension` when only the suffix is wanted.

## Value Types, Null and Guards

* `Null` takes no parameters: `Null($x)` raises `[58] A ")" was expected` at
  run time and the analyzer does not flag it. Test with `Value type($x)=Is null`
  or the `$x#Null` guard below. Measured on 21.2 LTS (100694).
* `String($o.key)` on a property that holds **Null** (for example a JSON
  `null` from a CLI envelope: `{"stage": null}`) returns the text `"null"`,
  not `""`. A guard such as `If (String($e.stage)#"")` is always true and
  prints `stage: null`; unchecked concatenation leaks `"Receipt: null"`,
  `"null"` in list-box cells, and `"nullOriginal lab result"` into generated
  PDFs (`4D 21.3 LTS` / `tool4d 21 R5`). Guard with
  `($val#Null) ? String($val) : ""` (or a small helper); see
  [4dorda null safety](../../4dorda/SKILL.md#null-safety) for entity
  attributes. A display picture does not help: `String($n; "###,###,##0")` on
  a Null attribute also returns `"null"` (21 R5 100227), so guard every
  formatted column fed by a nullable number.
* `Is number` is **not** a `Value type` constant. The undefined constant
  evaluates to 0 and no type code equals 0, so `Value type($x)#Is number` is
  **always true** and `Value type($x)=Is number` is **always false** — the
  second form is the dangerous one: every branch it guards is silently
  skipped and the code keeps its defaults. Both compile and run. The numeric
  constants are `Is real`, `Is integer` and `Is longint`; test all three when
  the value may come from an object property or from `JSON Parse`. Only the
  compiler reports it (`The variable IS NUMBER has not been explicitly
  declared`); `validate` and `check-syntax` stay silent. Measured on 21.2 LTS
  (100694).
* `Round($value)` with **one** parameter still runs interpreted but fails the
  21.x compiler prototype with `Missing parameters.`; write
  `Round($value; 0)`. A host project can therefore pass every headless runtime
  test while `Compile project` rejects it. Measured on 21.2 LTS (100694).
* The **classic `*` flag** on a command that also takes a typed parameter is
  rejected by the 21.x compiler as `Incompatible type`: `OB Copy($o; *)` fails,
  `OB Copy($o; True)` compiles. Same family as one-parameter `Round`: the
  interpreter and `validate` accept it, `Compile project` does not. The mirror
  case fails at *runtime* instead -- `JSON Stringify($o; *)` compiles but raises
  error 54 (`Argument types are incompatible`) under `tool4d`. Measured on
  21.3 LTS (100715).
* `Value type` returns an Integer, not a type name. `"type="+Value type($x)`
  raises a runtime type error instead of concatenating; wrap it:
  `"type="+String(Value type($x))`.
* `Error description` and `Error code` do not exist. Both compile (read as
  undeclared variables, so `validate` and `check-syntax` stay silent) and
  evaluate to empty, which turns a handler built on them into a no-op. Read
  the failure from `Last errors` (a collection; `[0].errCode`,
  `[0].message`) plus `Error method`, `Error line` and `Error formula`.
  Measured on tool4d 21R4 with `ON ERR CALL(...; ek local)`. `Last errors`
  returns **null** when no error occurred and is meant to be called from an
  `ON ERR CALL` method or a `Try`/`Catch` context
  ([Last errors](https://developer.4d.com/docs/commands/last-errors)), so
  guard `If (Last errors#Null)` before reading `.length` anywhere else. Its
  objects carry `errCode`, `message` and `componentSignature` (no `errMsg` /
  `errLine`).
* An error handler is called with **no parameters** (`Count parameters`
  is 0 there, measured on tool4d 21R4). `#DECLARE($type : Integer)` plus
  `If ($type=2)` is never true, so the handler never reports. If the
  handler itself raises an error it is called again until 4D reports
  `-9996 Stack is full`: start it with `ON ERR CALL(""; ek local)`. A
  concrete recursion trigger: building the log line by concatenating
  `Last errors` properties -- `$e.message` / `$e.method` can be **Null**
  (e.g. for a bare `[15]` with no source frame), and `Text + Null` inside
  the handler raises error 15 again, re-entering the handler. Guard each
  property with `Value type($e.message)=Is text` before concatenating. Do not
  write `Form` from a handler that may run outside a window: there `Form`
  is an empty object (`Value type(Form)=Is object`), not Null.
* A process-scoped `var X : Type` declared inside a method persists between
  `CALL WORKER` messages **and starts as Null** in a fresh process, not as 0
  or empty. `If ($counter<$limit)` is then never true, and the loop silently
  runs zero times: seed it (`If (Value type($counter)=Is null)` ...
  `$counter:=0`).
* An unassigned **typed object or class variable** reports
  `Value type(...)=Is object` (38) while `=Null` is also True (measured on
  tool4d 21R4 for `var $f : 4D.File` and `var $o : Object`). A guard such as
  `If (Value type($file)=Is object) $file.setText(...)` therefore passes for
  a file that was never set and fails with `-10701 Undefined Object` on the
  member call. Guard with `$file#Null`.
* Comparing anything with Null is False, including `$x>=0` and `$x#0`.
  Null is only caught by an explicit `#Null` / `Value type($x)=Is null` test.
* `Null=""` does not return False — comparing Null against a String raises
  a type-mismatch error at runtime ("can't compare null against string"), and
  `&` / `|` do **not** short-circuit, so a guard like
  `If ((Form.item=Null) | (Form.item.id=""))` still evaluates the right
  side and aborts whenever `Form.item` is Null (member access on Null
  yields Null). Use nested `If`s: test the object for Null first, then
  its attribute. Measured on 21.2 LTS (100695): crashed
  `OrdersOutput_buildMonth` / `OrderRequest_submit` on first use with no
  selection; `check-syntax` reports 0 diagnostics.
* `Length(Null)` raises `[59] 4D was expecting a text expression` at
  runtime — a nullable entity attribute (e.g. a memo that was never
  written) passed straight to `Length` aborts the statement instead of
  returning 0. Guard first: `If (Not($item.memo=Null))`. `check-syntax`
  reports 0 diagnostics. Measured on 21.2 LTS (100695).
* `Num(Null)` raises the same `[59]` — a nullable numeric attribute
  (shipping fee, discount, tax) passed straight to `Num` aborts the
  statement. Guard with `If ($x#Null)` or wrap in a helper
  (`NWNum`: `If ($v=Null) return 0` / `return Num($v)`). Measured on
  21.2 LTS (100695): a form bound to a computed attribute that calls
  `Num(Null)` does not crash -- it raises a modal error dialog that
  blocks the GUI session indefinitely under `ui_shot`-style automation.
* `Num` of text without digits returns **0**, not an error: "if expression
  consists only of one or more alphabetic characters, Num returns a zero"
  and letters mixed with digits are ignored (`Num("a1b2c3")` = 123)
  ([Num](https://developer.4d.com/docs/commands/num)); `Num("")` is 0 as
  well (21 R5). A blank cell and a real zero are indistinguishable after
  conversion: test `Trim($text)=""` (and validate the text) first.
* `Date($text)` is locale-independent **only** for text that matches
  `YYYY-MM-DDTHH:MM:SS` exactly (decimal seconds allowed). Anything else,
  a bare `YYYY-MM-DD` or a `...Z` stamp included, is read as a short date in
  the system's regional order, with `/`, space, `.`, `,` and `-` all valid
  separators ([Date](https://developer.4d.com/docs/commands/date)). So
  `Date("2026-11-30")` works only where that order is year-month-day; write
  `Date($iso+"T00:00:00")` instead. An invalid or **undefined** expression
  returns the empty date `!00-00-00!` without an error (unlike Null; see
  the `Date($x)` on a Null row). `Date` takes one parameter only (the
  `Date(y; m; d)` row). `Date+Time` does not combine a date
  and a time into a datetime -- there is no DateTime type; keep them in
  separate attributes. Measured on 21.2 LTS (100695).

## Instance checks and inheritance boundaries

* `OB Instance of(object; class)` requires an **Object** as its first
  parameter, not an arbitrary Variant. Before checking a value that may
  be a collection or scalar, establish its Object type with `Value type`
  in a guard that prevents the instance check from executing otherwise.
  Checking only `#Null` does not exclude collections/scalars. Do not rely
  on an unchecked compound expression to protect the call.
* A user class cannot extend a user class from another project or
  component. Put a test subclass in the same project/component fixture
  as its parent, or use composition at the boundary. The official class
  reference warns that inheritance-rule violations are detected by the
  compiler / check syntax, not necessarily the editor or interpreter.
  Test doubles must respect the same boundary as production classes.

References: https://developer.4d.com/docs/commands/ob-instance-of,
https://developer.4d.com/docs/Concepts/classes#class-extends-classname

## File names and pictures

* `File("chart.tif")` / `File("sub/x.png")` and `Folder("sub")` raise
  `FiFo [3] A valid posix path was expected.` -- a bare or relative name is
  not a path. Resolve it first
  (`Folder(fk database folder).folder("Out").file($name).path`) or pass the
  path kind explicitly. Nested inside another member call's argument list the
  same failure was reported as `-10729 Unknown member method` naming an
  **empty** method, which reads as a missing class function; split the chain
  into locals before concluding the function does not exist.
* `File.extension` includes the leading dot (`.tif`), so `"."+$ext` yields
  `name-2..tif`.
* `WRITE PICTURE FILE` with a raw POSIX path (`/tmp/x.png`) **silently
  writes nothing** — no error, no file, no dialog. It wants a system (HFS)
  path: `WRITE PICTURE FILE(File($path).platformPath; $pic)`. The same
  per-consumer path split as `--project` vs `File()`
  (`skills/4dcli/SKILL.md`, "Path Arguments"). Measured on 21.2 LTS
  (100695), macOS.
* A typed `Picture` property that was never assigned is not an empty picture:
  `Picture size($object.picture)` raises `[59] 4D was expecting a picture.`
  Assign a real picture when the object is constructed (a 4x4 transparent
  PNG read with `READ PICTURE FILE` is enough); do not leave it unassigned
  and do not assign `Null`.
* `Picture size` returns **bytes**, not dimensions; use `PICTURE PROPERTIES`
  when the width/height matter.
* `Generate UUID` returns **32 hex characters without hyphens**
  (`A5C96FA709894C3F87BAF14275EE4035`), not the dashed 36-character form.
  When a column keeps foreign-system keys in the dashed shape (e.g.
  FileMaker UUID 主キー), splice the dashes:
  `Substring($u; 1; 8)+"-"+Substring($u; 9; 4)+"-"+Substring($u; 13; 4)+"-"+Substring($u; 17; 4)+"-"+Substring($u; 21; 12)`.
  Measured on 21.2 LTS (100695).
* `PICTURE SIZE($p; $w; $h)` -- the classic out-parameter command -- **does
  not exist** in projects: it fails at runtime with `[58] A ")" was
  expected` and Compile project reports `Incompatible type` /
  `This function has been called as a procedure`. Test "is this picture
  empty" with `PICTURE TO BLOB($p; $blob; "image/png")` +
  `BLOB size($blob)`, or read dimensions with `PICTURE PROPERTIES`; avoid
  probing pictures in form On Load code -- an empty picture in the probe
  is another error path on the critical path of every form open.
  Measured on 21.2 LTS (100695).

## Formula, `This` and `.call()`

* `Formula(...)` copies the **values** of local variables when the formula
  object is created; `This` is resolved when it is **called**. Inside a
  formula handed to `CALL FORM`, a timer, a callback or a subform, `This`
  is not the object that created it. Capture it first:

  ```4d
  var $self:=This
  CALL FORM(Current form window; Formula($self.refresh()))
  ```

* The first argument of `$f.call()` and `$f.apply()` is always the object
  used as `This`. Pass `Null` when there is none:
  `$f.call(Null; $param1; $param2)`.

Reference: https://developer.4d.com/docs/API/FunctionClass

## 4D.HTTPRequest

* `response.body` type follows `dataType`. With the default `"auto"`, JSON
  responses are already an **Object**, text/JavaScript/XML/form responses
  are Text, anything else is a Blob. Do not `JSON Parse` blindly: check
  `Value type($request.response.body)` or set `dataType: "text"` /
  `"object"` explicitly.
* Callbacks (`onResponse`, `onError`, ...) without `.wait()` fire only if
  the calling process is a **worker** (`CALL WORKER`, not `New process`).
  The window pattern in `skills/4dstartup/SKILL.md` runs forms in worker 1,
  so callbacks reach the form.
* Callback order: `onHeaders` once → `onData` zero or more times →
  `onResponse` or `onError` once → `onTerminate` once.
* `.wait()` blocks the process (and its form) until the response arrives.
* `.wait()` returns the **request** object, not the response: the HTTP status
  is at `$request.response.status`, not `$request.status`. A health check
  written as `$request.wait().status=200` is always false even against a
  healthy server, and reads like it should work. Measured on 21 R5.
* With `dataType: "text"`, a response whose `Content-Type` is not text-like
  makes `.wait()` return **errors, not a response**:
  `[{"errCode":9,"componentSignature":"HTCL","message":"Unsupported type for \"body\" attribute."}]`
  — which a status-driven caller then reports as "could not connect" even
  though the connection succeeded. `text/plain`, `text/html` and
  `application/json` bodies decode fine; `application/octet-stream` (e.g.
  bare `python3 -m http.server` serving extensionless canned files) does
  not, so a local mock server must send an explicit text `Content-Type`.
  Measured on 21.2 LTS (100695).

Reference: https://developer.4d.com/docs/API/HTTPRequestClass

## 4D.SystemWorker

* Callback order: `onData` / `onDataError` zero or more times → `onError`
  at most once (stops processing) → `onResponse` **only if no error** →
  `onTerminate` always. Code that releases a worker, advances a queue or
  marks completion only in `onResponse` leaks state after an error; do
  cleanup in `onTerminate`.
* `onDataError` is the process's stderr, not a failure signal. Many tools
  log progress there. `onError` is a system/runtime error.
* If the process cannot start, `4D.SystemWorker.new()` throws and returns
  `Null` -- no callback fires. Handle that path separately.
* An error from `postMessage()` (for example POSIX 32, broken pipe) means
  the process has already exited and closed its stdin. It is a symptom,
  not the cause: keep the stderr collected in `onDataError` and report
  it with the exit code from `onTerminate`. Those callbacks can run after
  the failed write, so do not let the write error replace the diagnostic.
* A started process is not a ready service. For a server, poll its own
  documented readiness endpoint with a deadline; an open port or the first
  `onData` proves only that something launched.
* The child process does not die with the 4D process that started it:
  `QUIT 4D` from a startup method or harness leaves it running, re-parented
  to PID 1, and it keeps whatever it holds (a PTY, a port, a lock). Call
  `.terminate()` before quitting; do not rely on the form's `On Unload`.
* In `onTerminate`, compare `$worker.pid` with the pid of the worker the
  object currently holds before resetting state. After `stop()` and a
  restart, a late `onTerminate` of the *old* process would otherwise mark
  the new one stopped.
* `commandLine` is not run through a shell: shell builtins and pipes do
  not work (use `cmd /c` or `/bin/sh -c` explicitly), and quoting must be
  tested with paths containing spaces and quotes.

Reference: https://developer.4d.com/docs/API/SystemWorkerClass

## Workers and `Signal.wait()`

* A worker runs its `CALL WORKER` messages one at a time, in order. A
  message waits behind every earlier one, including a slow callback or a
  first-use initialisation queued on the same worker.
* `$signal.wait(n)` in the caller counts from the call to `wait()`, not
  from the moment the worker starts the message. The timeout therefore covers the
  queue as well as the work, and can expire before the work begins.
* Keep user callbacks and one-time setup off a worker whose messages are
  timed, or run the setup once under its own, longer deadline before the
  timed calls start.
* A cooperative worker only advances when other cooperative processes
  yield; the debugger, a modal dialog or a long loop without
  `DELAY PROCESS` holds it while the caller's timeout keeps running.
* **Objects passed through `CALL WORKER` are copied** unless they are
  shared. The classic mistake is wrapping the signal in a plain job object:
  `CALL WORKER("w"; "m"; $job)` with `$job.signal:=New signal` delivers a
  *copy* of `$job` to the worker; the worker's writes to `$job.result` never
  reach the caller and `$job.signal.trigger()` releases the copy, so the
  caller's `wait()` times out -- with no error anywhere. Pass the signal
  **directly** as the parameter (a `Signal` is a shared object, so it passes
  by reference) and return the result through it:

  ```4d
  // caller
  $signal:=New signal
  CALL WORKER("qrWorker"; "QRWorkerMain"; $signal; $code)
  If ($signal.wait(15))  // read results off the signal
  // worker
  #DECLARE($signal : 4D.Signal; $code : Text)
  Use($signal)
      $signal.qrB64:=$result
  End use
  $signal.trigger()
  ```

  Measured on 21.2 LTS (100691): a wrapped signal timed out every time;
  the direct parameter form worked first try.
* Signals are created with the **`New signal` command**;
  `4D.Signal.new()` raises `[-10749] This class can't be instantiated with
  new()`.

References: https://developer.4d.com/docs/API/SignalClass,
https://developer.4d.com/docs/Develop/processes

## Timers, Ticks and Background Windows

* `SET TIMER` takes **ticks** (1/60 s), not seconds or milliseconds
  ([SET TIMER](https://developer.4d.com/docs/commands/set-timer)):
  `SET TIMER(5)` fires about 12 times a second; a 5-second refresh is
  `SET TIMER(60*5)`.
* macOS App Nap stretches timers in an unattended application: a
  `SET TIMER(1000)` window was measured updating roughly every 16 s, and
  `DELAY PROCESS` ticks stretch the same way. Never derive correctness from a
  tick count; make each tick idempotent and let the work re-check state.
* `CALL FORM($window; Formula(...))` from a **different** process into a
  window that nobody is clicking is unreliable: the formula frequently does
  not execute and there is no error to observe. Publish state to a document
  (or a shared object reached through the worker) and let the window pull it
  on its own timer, applying only entries newer than a cursor it owns.
* A `CALL FORM` formula queued for the process's **own** window does not run
  while that process is still executing code. A startup method that opens a
  form with `DIALOG(form; *)`, queues `CALL FORM($window; ...)`, and then
  keeps running (even sleeping in `DELAY PROCESS`) starves the callback: it
  never executes and nothing reports why. Let the method return -- schedule
  any quit from a worker -- and the callback runs at the next idle cycle.
  Measured on 21 R5 (100189).
* `DELAY PROCESS(Current process; n)` does not deliver SystemWorker callbacks
  while it runs, so a wait loop cannot keep a session alive by sleeping: pump
  the form (`CALL FORM($window; Formula(Pump))`) or read published state.
* A GUI application started normally writes nothing to stdout, but **full
  `4D` launched from the CLI with redirected stdout does deliver
  `LOG EVENT(Into system standard outputs; ...)`** -- the same grep-for-PASS
  harness that works with `tool4d` works for GUI-only paths (web areas,
  printing). Measured on 21.2 LTS (100691), `4D ... > run.log 2>&1`. For a
  redirected run, choose a new private log path: shell `>` overwrites an
  existing file. For a packaged application the harness can only observe
  files the code writes itself, so still design the run to publish a
  machine-readable report.
* **tool4d never parses form-path methods** (the `method.4dm` inside a
  `.4DForm` folder), so a headless smoke suite can pass completely while the
  forms crash on first open in the IDE. Measured with tool4d 21.2 LTS
  (100694): in one demo, five bugs lived exclusively in form-path methods or
  in code only they call (among them a platform-path modal and a
  `Text.length` member access, both above). Budget a real GUI pass (drive the forms with a startup method that
  reads `--user-param`, dumps the form as JSON and screenshots the window)
  for any form-driven demo; the smoke's coverage ends at the project
  boundary. GUI runtime-error dialogs expose nothing to Accessibility; read
  them by OCR of a window screenshot (`screencapture -l<WID>` + Vision).
  Stop only a process started by this run after confirming its PID and
  identity; try graceful termination first. SIGTERM was ignored in the
  observed dialog-blocked case, so force termination only as a last resort
  for that confirmed owned PID.

## Form Rendering at Load Time

* `OBJECT SET COORDINATES` called from a form method's `On Load` corrupted
  the **whole form render** on 21.2 LTS (100695): both the live window and
  `FORM SCREENSHOT` of the live form came out mostly black, and the captured
  form height blew up from 620 px to ~12.5k px. A single call on one object
  was enough to trigger it; the same call later in the form's life was fine,
  and the static `fourdform` preview of the identical JSON rendered
  correctly, so nothing in the form file was wrong. Bisecting object by
  object found no guilty object -- the trigger was the *call at On Load
  time*. Fix: bake every layout variant into form **pages** (page 0 holds
  the shared chrome and shows on every page) and switch with
  `FORM GOTO PAGE(page)` in `On Load`, which works fine. Prefer that
  page-per-layout pattern over moving objects at load time anyway. Its
  capture signature (an absurdly tall image, content only in the top band)
  is described in `skills/4dcli/SKILL.md`, "Version Requirements".

## Web areas

* **Check the engine before debugging a web area that never loads.** On one
  install (4D 21.2 LTS build 100691, macOS arm64) a web area with
  `webEngine: "embedded"` (CEF) never loaded any page: the CEF framework and
  its helper processes existed, but nothing rendered and
  `WA Evaluate JavaScript` **blocked forever** returning `""` -- a run that
  hangs until killed, with no error. Switching the form JSON to
  `"webEngine": "system"` (WKWebView) made the same code work. A hung
  `WA Evaluate JavaScript` is a symptom of a dead engine, not of bad JS.
* **WKWebView refuses `file://` subresources** for pages pushed with
  `WA SET PAGE CONTENT`: `<script src="qrcode.js">` in the HTML never loads
  even though `typeof makeQR` answers `"undefined"` and the base URL points
  at the right folder. Inline the libraries into the HTML
  (`Replace string` the `script src` tags with `<script>content</script>`)
  and the page works immediately.
* **WA commands only reach the area from inside the form context** (a form
  method). From the process that opened the dialog -- after
  `DIALOG(form; data; *)` returned -- `OBJECT Get pointer(Object named; ...)`
  returns Null for every object and `WA SET PAGE CONTENT` /
  `WA Evaluate JavaScript` no-op **silently**. Put all web-area code in the
  form's method and have the form publish results on the form-data object.
* **`DIALOG(form; data; *)` is closed by the form itself with `ACCEPT`**;
  4D manages the window cleanup and a `CLOSE WINDOW($window)` after the call
  does not work. Do not wait for the form by polling a form-data flag with
  `DELAY PROCESS` in the same process: while that method runs, the form's
  timers, `CALL FORM` tasks and `$4d` callbacks do not execute (21.2 LTS
  100695). End the method and let the form report back
  (`skills/4dform/references/objects/webArea.md`, "When WA commands
  work").
* JS strings handed to `WA Evaluate JavaScript` are JavaScript: argument
  separators are **commas**, not 4D semicolons. `makeQR('x'; 'M'; 4; 8)`
  fails with a syntax error and an empty result; `makeQR('x', 'M', 4, 8)`
  works. The failure is silent twice over: no error is raised anywhere and
  `WA Evaluate JavaScript` just returns `""` -- and a refactoring that
  touches the surrounding 4D code can reintroduce the semicolons, so test
  the rendered output, not just the call.
* **`WA Run offscreen area` works with the embedded engine when on-screen
  areas do not.** On the same install whose form web areas never load under
  CEF (first bullet), an offscreen area renders fine with the embedded
  engine -- in the main process and inside a `CALL WORKER` process. It also
  loads `file://` subresources (the raw HTML with `<script src>` works, no
  inlining), and `WA Run offscreen area` returns the config object's
  `result` directly, so a background render needs no window, no form and no
  polling: set `url`, `onEvent` and `timeout`, evaluate the JS in the
  callback on `On End URL Loading` into `This.result`, and read the return
  value. Both configuration forms work -- the documented class instance
  (`Function onEvent`) and a plain object with `Formula(project method)`;
  when a class-configured area "fails", suspect the silent JS syntax error
  above first (this project shipped the semicolon bug behind exactly that
  wrong conclusion).

## Number Formatting, File API and Commands That Look Like Procedures

| Pitfall | Rule |
|---|---|
| `String(value; "0.#####")` | Not a safe general formatter: values with two or more integer digits come back as `<<<<<<<` (`41.313` -> `<<<<<<<`, `5618.49` -> `<<<<`, while `0.4` stays `0.4`). `String(value; "##.#####")` works. For machine-readable text (JSON, SVG attributes) use plain `String(value)` or format by hand. |
| `String(value)` and the locale | Single-argument `String` uses the host decimal separator, so a comma-decimal system emits `41,313` — fatal in a JSON number or an SVG coordinate. Normalise the separator before writing structured text. |
| `String(value; format; separator)` | Not an overload: the third argument is not a decimal-separator argument, and this call fails compilation with `At least one parameter type does not match the prototype(s) of the function "String"` plus `Invalid constant type : Alphanumeric`. |
| `String(n; "&x")` | Already returns the `0x` prefix, zero-padded to four digits: `String(81; "&x")` is `0x0051`. Prepending `"0x"` yourself prints `0x0x0051`. Measured on 21 R5 (100175). |
| `String(n; "#,##0")` | Every `#` group of a thousands-separator picture must have **three** digits: `"###,##0"` and `"###,###,##0"` format every magnitude correctly, but `"#,##0"` returns `<<<<<` once the value reaches 10,000 (`2,300` still formats, `25,300` does not). A picture never widens: it needs a placeholder for every digit of the largest value, so `"###,##0.##"` overflows at 1,000,000 and `String(1001; "000")` returns `"<<<"` (21 R5 100233); zero-pad by hand when values can outgrow the width. The same pictures in a form object's `numberFormat` property fail the same way on screen. Found by extracting the text of a printed PDF with PDFKit (`doc.page(at:i)?.string`) after the on-screen version showed `<<<<<`; confirmed with a headless probe over candidate pictures. Measured on tool4d 21.2 (100691). |
| `Print form(form; formData)` on a plain form | Without a marker pair the command prints only the area between the form's Header and Detail **marker lines** — on an ordinary form (no print markers) that area is empty and the print job produces a blank page (a 32-byte PDF). Print the whole form with the section syntax: `Print form(form; formData; 0; formHeight)` (areaStart/areaEnd in pixels). Inside `OPEN PRINTING JOB` do **not** end with `PAGE BREAK` — `CLOSE PRINTING JOB` prints the last page, and an extra break adds a blank one. The PDF destination itself works headless: `SET PRINT OPTION(Destination option; 3; $path)` + `OPEN PRINTING JOB` in tool4d writes a real PDF with no printer attached. **But with a data file open** (`--data x.4DD`) the `OPEN PRINTING JOB`/`CLOSE PRINTING JOB` pair truncated the destination PDF to its 32-byte header on 21.2 LTS (100694), with no error; the jobless pattern (`SET PRINT OPTION`, `FORM LOAD`, `Print form`, `FORM UNLOAD`, no explicit job) wrote a complete file with the data file open too — the file is flushed when the process exits, so check its size after tool4d returns, not inside the method. Do not reuse one headless process for multiple jobless PDF destinations: in one tool4d 21.3 LTS process with a data file open, three sequential destination/`FORM LOAD`/`Print form`/`FORM UNLOAD` operations created only the first PDF, although the later calls returned a nonzero form height (760); running each later method in a separate process against the same data produced valid PDFs. Repeated jobless destination changes can be process-sticky on this build: use one tool4d process per PDF destination and verify each output after process exit. A nonzero `Print form` height does **not** prove that the destination file was written. Measured on tool4d 21.2 (100691, 100694) and 21.3 LTS (100719). |
| `Select document(...)` as a statement | It is a **function** (signature `Select document(...) : Text`): always assign the result; a bare statement call is wrong. |
| `Select document(...)` result | Returns Text, not a number: `Value type($r)=Is real` is never true and silently skips the whole branch. The text is empty on Cancel, so use `If ((OK=1) & ($r#""))`; it is the file **name** only, so build the `File` from `DOCUMENT` as described in the path section above. With multiple selection test `Size of array($paths)>0`. With `options=0` the dialog is a plain **open** dialog (existing files only); a Save-as dialog with an editable file name field needs the `File name entry` (32) option, the `directory` parameter then carries the **suggested file name** only (e.g. `"Report.pdf"`, no path) and the dialog keeps its own default folder. Even in save mode the result stays the name only — the full access path is in the `Document` system variable. |
| `OPEN URL($fullPath)` | Accepts a full file path (not only http URLs) and opens the document in the OS default viewer — on macOS a generated PDF opens in Preview. Better success feedback after generating a file than an `ALERT` quoting the path. Pass the POSIX path as returned by the print/`Document` workflow. **Silently does nothing when the path contains non-ASCII characters** (e.g. a Japanese file name): the file is written, no viewer opens, no error anywhere — `lsof` shows no process holding the file. `SHOW ON DISK(<POSIX path>)` fails the same way (classic command: pass `.platformPath`; it then only engages QuickLook). The reliable opener is a SystemWorker handing the file to the OS: `4D.SystemWorker.new("/usr/bin/open \""+$path+"\"")` on macOS, `4D.SystemWorker.new("cmd /c start \"\" \""+$path+"\"")` on Windows. Measured on 21.2 LTS (100695): `ロス登録_20230816.pdf` opened in Preview via the SystemWorker after `OPEN URL` and `SHOW ON DISK` both failed on the same file. One A/B run on the same build did open Preview with the **HFS** form of the same non-ASCII name (`Macintosh HD:Users:…:売上日報_20261201.pdf`) while the POSIX form did nothing — treat `OPEN URL` on non-ASCII paths as unreliable either way and prefer the SystemWorker. |
| `Split string($t; Char(29))` | Does not split on U+001D (the FileMaker group separator): it returns the whole string as one element, with no error. `Replace string($t; Char(29); Char(Line feed))` deletes the separator instead of substituting it (length shrinks, no LF inserted), and `Position(Char(29); $t)` reports a wrong offset. Only per-character scanning with `Character code($t[[$i]])=29` is reliable. Measured on 21.2 LTS 100695; splitting on printable separators and on `Char(Line feed)` works normally. |
| `4D.Folder.delete()` | Refuses a non-empty folder by default (`[651] Folder  not empty`): [Folder.delete()](https://developer.4d.com/docs/API/FolderClass) deletes only empty folders unless you pass `Delete with contents` (1). Use `$folder.delete(Delete with contents)` only after confirming the resolved folder is a disposable scratch directory owned by this run; never assume existing contents are disposable. The failure is catchable by `Try`, but `Last errors` is empty in that `Catch`. |
| `Min(a; b)` / `Max(a; b)` | Array commands. With two scalars, compilation fails as `Impossible to cast Real to Array<Variant>.` / `Invalid constant type : Real` — the diagnostics never mention `Min`. Compare with `math` operators or a user helper. In an **interpreted** headless run the picture is worse: the analyzer reports 0 diagnostics, `Min(2; 4)` throws a recoverable `[59] 4D was expecting a field or a variable or a parameter` (fatal without an error handler, swallowed to a silent `0` with one), and `Min($x; $y)` returns `0` with no error at all. Compute a scalar bound with `If`/`Else` instead. Measured on tool4d 21 R5 (100189). |
| `collection.slice(from; to)` | `to` is the **exclusive end index**, not a count (same as JavaScript): `slice(0; 128)` returns 128 items but `slice(128; 128)` returns an empty collection. Batch with `slice($start; $start+$size)` or plain index arithmetic, never `slice($start; $size)`. |
| `$c.orderBy(...)` as a statement | `collection.orderBy()` does not sort in place: it "returns a new collection" and "does not modify the original collection" ([Collection.orderBy()](https://developer.4d.com/docs/API/CollectionClass#orderby)). Assign the result, `$c:=$c.orderBy("key asc")`; a bare call leaves `$c` unsorted with no error. |
| `ZIP Create archive(destination; source)` | The source comes **first**: `ZIP Create archive(fileOrFolderToZip; destinationFile {; options})` ([ZIP Create archive](https://developer.4d.com/docs/commands/zip-create-archive)). Reversed, the call fails reading the not-yet-existing destination (`[600] File … not found`). A zipped `Folder` becomes one enclosing folder in the archive; pass `ZIP Without enclosing folder` as the third argument to put its contents at the archive root (OOXML packages and similar formats need this). |
| `$file.parentFolder` | The member is **`.parent`** ([File](https://developer.4d.com/docs/API/FileClass) / [Folder](https://developer.4d.com/docs/API/FolderClass)). An unknown property reads as Undefined without an error, so the failure surfaces on the next member access as `[-10716] Object or Collection Expected`. |
| `Floor(x)` / `Integer(x)` | **Neither is a 4D command.** Both parse as calls to a project method of that name, so `tool4d-lsp-stdio validate` reports a bare `Syntax error` on the line (hover finds nothing), and a GUI run stops on a modal error dialog. Truncation toward zero is `Int($x)` — for positive amounts (yen totals, fee rounding) this equals floor; round half away from zero with `Round($x; 0)`. Round down to a step with `Int($x/step)*step`. Measured on 21.2 LTS (100695). |
| `Open document(path)` as a statement | It is a function: `This function has been called as a procedure.` Assign or discard the result (`$opened:=String(Open document($path))`). |
| `CONFIRM(...)` / `DIALOG(...)` as a function, `Not(OK)` | Both are procedures: they return nothing and report the choice in the `OK` system variable (`1` = OK / accepted). Call the command on its own line, then test `If (OK=1)` / `If (OK#1)`. `OK` is a **Longint**, so `Not(OK)` fails IDE Check Syntax (「変数"OK"のタイプは 倍長整数 から ブール に変更できません」). `If (Not(CONFIRM(...)))`, `$b:=Confirm(…)` and `If (DIALOG("Form")=1)` all pass `tool4d-lsp-stdio validate`/`check-syntax` with 0 diagnostics (21.2 LTS 100694/100695, 21 R5 100189) and fail only the IDE Check Syntax or `Compile project`; at runtime the guard evaluates nothing, so Cancel still takes the OK path (it shipped that way in two ports, caught in review). The title order is OK first, then Cancel: `CONFIRM($msg; "Cancel"; "Title")` labels the OK button "Cancel" (a trap when accidental; for destructive actions see the next row, which keeps the meaning of `OK`). Under tool4d the call does not display: it is HDLS-forbidden, execution continues and `OK` reads `0`, so a headless run exercises the cancel branch (`skills/4dcli/SKILL.md`, "Dialog commands under tool4d are forbidden, not skipped"). developer.4d.com/docs/commands/confirm. |
| Destructive `CONFIRM` button order | The optional parameters customize button **text** only: the OK button is always the default (Enter/Return) button and the cancel button answers Esc, and the on-screen order of the two is platform dependent, so never rely on position. Keep the meaning of `OK` and put the destructive verb on the OK button: `CONFIRM("点検を破棄しますか？"; "破棄"; "キャンセル")`, then `If (OK=1)` → destroy. Do **not** swap the roles to make Enter land on the safe action (`CONFIRM($msg; "キャンセル"; "破棄")` + `If (OK=0)` → destroy): Esc then destroys, and under tool4d `CONFIRM` does not display and `OK` reads `0` (row above), so every headless run takes the destructive branch. If Enter must not confirm a destructive action, `CONFIRM` cannot express it (two buttons, fixed default): use a small dialog form whose safe button has `defaultButton: true` and whose Esc/cancel path is also safe. Measured on 21.2 LTS (100694); the button order on Windows and the Esc mapping were not re-measured in that run. |
| `For each ($v; $array)` | `For each` accepts a collection or an object only; an array from `ARRAY TEXT` / `OB GET PROPERTY NAMES` fails at runtime with `"For each" statement expects a collection or an object`. Use `OB Keys($object)` for property names. Over an **object**, the loop variable receives each property **name** (Text) in creation order, not the value: read the value as `$object[$key]` ([For each...End for each](https://developer.4d.com/docs/Concepts/flow-control#loop-through-object-properties)). |
| `For each ($t : Text; $nested)` | The loop variable's declared type must accept the **items**: iterating a nested collection — e.g. a collection whose items are themselves collections of `{type, value}` pairs — into a Text variable hangs the form process under a local `ON ERR CALL` handler and raises `[54] Argument types are incompatible` without one (tool4d 21.2 LTS 100694 reproduces the error headlessly). Declare the loop variable as `Collection` and iterate the inner pairs with an `Object` variable. A `.length` assertion passes while the iteration fails — assert structure, not just cardinality. |
| Restoring an error handler | `ON ERR CALL($previous; ek local)` restores nothing if `$previous` was never assigned: an empty text removes the handler. Capture it first, `$previous:=Method called on error(ek local)`, then install yours. The analyzer reports no diagnostic for an unassigned `$previous`. Found by code review, not a measured run. |
| `var` placement | A `var` inside an `If` or `For each` block compiles, but its scope is still the **whole method**, not the block: the "declarations must be at the top" rule forbids a redeclaration (the same name declared in two branches is a "Redefinition of variable"; `skills/4dmodernise/references/declarations.md`), not a declaration inside a block. Keep declarations at the top by convention, and do not diagnose a `var` inside a block as a syntax error. |
| `#DECLARE(... -> $out : Object)` plus `var $out : Object` | The `->` return variable in `#DECLARE` is **already declared** by the declaration itself; a matching `var` line is a hard `Redefinition of the parameter` compile error. Same for a typed loop/entity variable re-declared in a second `Case` branch (see the `var` placement row). Measured on 21.2 LTS (100695). |
| `var $wins : Integer` plus `ARRAY LONGINT($wins; 0)` | The `var` line declares `$wins` as a **scalar** Integer, and the later `ARRAY` declaration for the same name does not turn it into an array — the array is not created (`WINDOW LIST($wins)` then finds no array to fill) and `Size of array($wins)` returns an **empty string** instead of `0`, with no error at any step. Array variables must not appear in a `var` declaration: declare them with `ARRAY LONGINT($wins; 0)` alone. Hit in a startup smoke test where `WINDOW LIST` kept reporting zero windows; the window was there all along. Measured on 21.2 LTS (100695). |
| `#DECLARE($a : Text) -> Text` | A bare type after `->` is a syntax error (`Syntax error in the parameters declaration`); the declared-return form needs a **named** variable: `#DECLARE($a : Text) -> $result : Text`, then assign `$result` and `return $result` on every path. Measured on 21.2 LTS (100691). |
| Class `Function` without `-> $r : Type` | Inside `Class extends …` files, `Function name($p : Text)` with no return declaration fails `Compile project` on **every** method with `The parameter $0 has not been explicitly declared` — the implicit result parameter must be declared like `#DECLARE`'s: `Function name($p : Text) -> $r : Variant`. `return <expr>` still works with the declared `$r`. Measured on 21.2 LTS (100695). |

## Command Signatures Often Guessed Wrong

| Command | Correct use |
|---|---|
| `DIALOG(form; formData)` as a function | Same class as `CONFIRM`: the R5 Check Syntax reports `変数のタイプが異なるため代入できません` on `$result:=DIALOG(...)` -- the command has no assignable return. Run it as a statement and test the `OK` system variable afterwards (`OK=1` after the accept standard action). Found by Check Syntax on a project opened in 4D 21.2 (100711); `tool4d-lsp-stdio validate` reported 0 diagnostics for the same files. |
| `LOG EVENT(Into system log; ...)` | The `Into system log` constant is not known to Check Syntax: it reports `変数 INTO SYSTEM LOG が明示的に定義されていません` (the constant parsed as an undefined variable). Pass the numeric channel instead -- `LOG EVENT(6; ...)` writes to stderr, which is the only channel visible in a `tool4d` run. Measured on 4D 21.2 (100711). |
| `FORM LOAD($collection[$i])` | A collection element passed straight to a typed command parameter fails Check Syntax twice (`タイプが一致しません` and `パラメーターが失われています`) because the element's type is unknown at compile time. Copy it into a typed local first: `var $name : Text` / `$name:=$forms[$i]` / `FORM LOAD($name)`. Interpreted runs accept the original form, so the failure only surfaces in a compile check. |
| `Open form window($p.name; ...)`, `DIALOG($p.name; ...)`, `SET WINDOW TITLE($p.title; ...)` | Same variant-member problem: an `Object` parameter's member (`$p.name`) has no compile-time type, so `Compile project` reports "incompatible type / missing parameters" even though the interpreted run works. Copy each member into a typed local first: `var $name : Text` / `$name:=$p.name` / `Open form window($name; ...)`. Measured on 21.2 LTS (100695). |
| `FORM LOAD` and the `OK` system variable | Under tool4d a successful `FORM LOAD` leaves `OK` at **0** with no error (21.2 LTS 100694), so `If (OK=1)` after `FORM LOAD` takes the failure branch for a form that loaded fine. Judge success by the absence of an error instead: install `ON ERR CALL` before the call and treat "handler silent" as loaded (optionally confirm with a non-empty `FORM GET OBJECTS` list). |
| `OBJECT SET VALUE(name; value)` | Object name only -- no `*` parameter |
| `Focus object` as a setter | `Focus object` is a **getter** only: a pointer to the focused object (nil if none; for a list box, the list box or column pointer). The only programmatic setter is `GOTO OBJECT(*; "objectName")` — it makes the named object the active entry area (an empty name removes focus). For click-does-not-steal-focus buttons prefer the form property `focusable: false` instead (`skills/4dform/references/property-reference.md`). Measured on 21.2 LTS (100695). |
| `OBJECT Get pointer(*; "name")` | Wrong form — `OBJECT Get pointer` takes **selector constants**, not the `*`-name pair: `OBJECT Get pointer(Object named; "lbOpen")`, `Object with focus`, `Object current`, `Object subform container`. The `*`-name form belongs to the `OBJECT SET ENABLED` / `OBJECT SET TITLE` family. Measured on 21.2 LTS (100695). |
| `OBJECT SET TITLE(*; name; title)` | Static text and button labels (not `OBJECT SET VALUE`) |
| `OBJECT SET COORDINATES(*; name; left; top {; right; bottom})` | Absolute coordinates, not width / height (`skills/4dform/references/layout.md`) |
| `OBJECT SET CSS CLASS` | Does not exist: use `OBJECT SET RGB COLORS`, `OBJECT SET FONT STYLE`, ... (`skills/4dcss/SKILL.md`) |
| `OBJECT SET DISABLED` | Does not exist: a syntax error. Disable with `OBJECT SET ENABLED(*; "objectName"; False)` and re-enable with `True`. Measured on 21.2 LTS (100694). |
| `OBJECT SET HIDDEN(*; name; hidden)` | Does not exist (the visibility property's command is `OBJECT SET VISIBLE(*; name; visible)`). The diagnostics are **context-dependent**: in a plain project method the line parses as a call to an unknown method and `tool4d-lsp-stdio validate` reports nothing, while the same line inside a form method is reported as `Syntax error` — so a validator run that only covers plain methods stays green. Measured on 21.2 LTS (100695). |
| `ds.<Dataclass>.first()` | Not a dataclass function (`entitySelection.first()` is). Both `tool4d-lsp-stdio validate` and `Compile project` report warning 550.2 *The function or property first does not exist on type cs.<Name>* — note the compile still ends `success: true`, so the warning is easy to dismiss. Get the first entity with `$sel:=ds.X.all()` / `If ($sel.length>0)` / `$sel[0]`. Measured on 21.2 LTS (100695). |
| `BLOB TO PICTURE(blob; picture {; codec})` | Codec is optional |
| `TEXT TO BLOB(t; blob; UTF8 CLOB)` | `UTF8 CLOB` is **not** a `TEXT TO BLOB` constant: the call errors at run time and the blob keeps whatever it held, so every later indexed read sees stale bytes. The UTF-8 constants are `UTF8 C string`, `UTF8 text with length` and `UTF8 text without length`; the last one writes the raw bytes (`BLOB size("a b")=3`, no BOM, no length prefix). Measured on tool4d 21.2 (100694). |
| `Time string(time; format)` | One argument only. A format argument is not rejected until run time: `Time string($t; ISO time)` aborts with `[58] A ")" was expected.` |
| `String(date; ISO date)` | `2026-11-26T00:00:00`, **not** `2026-11-26` -- the string carries a zero time as well |
| `String(time; ISO time)` | `0000-00-00T05:44:44` -- a zero date as well |
| `String(date; ISO date; time)` | `2026-11-26T05:44:44`: the three-argument form is the one that yields an ISO timestamp |
| `Current date` / `Current time` | **Local** date and time. A field labelled UTC (an RFC 3339 `...Z` stamp) built from `Current date` is a day off near local midnight. `Timestamp` is always UTC (`2026-11-26T05:13:17.085Z`): use `Date(Substring(Timestamp; 1; 10)+"T00:00:00")` for the UTC date (the full ISO pattern, so it does not depend on the locale). Measured on 4D 21 R5 / tool4d. |
| The command is `FORM GOTO PAGE`, not `GOTO PAGE` | `GOTO PAGE` does not exist. Inside `Formula(...)` / `CALL FORM(...; Formula(...))` the parser does not reject the unknown name -- it looks it up as a **project method** and fails with `The method cannot be executed. Project method not found. GOTO PAGE (3)`, which reads like a missing method, not a typo'd command. |
| `OBJECT SET PADDING` right after `FORM LOAD` | On a loaded-but-never-displayed form, the **first** `OBJECT SET PADDING` on an object applies only `top` (`OBJECT Get padding` returns the other three as 0); the second call applies all four. On a displayed form the first call applies all four sides. When asserting padding headlessly, set twice or display the form. Measured on 21 R5 build 100189. |
| `Field(tableNum; fieldNum)` | Two **Integer** arguments return a field pointer; `Field(fieldPtr)` is the reverse lookup (returns the field number). A table Pointer as the first argument does not parse: `[58] A ")" was expected`. `Table number` does not exist -- enumerate with `Table name` over `Last table number`. Measured on 21 R5 (100189). |
| `CREATE INDEX(aTable; ...)` | `aTable` is typed `Table` and accepts only a syntactic `[TableName]` reference: `Table($num)` inline or a Pointer variable abort with `[59] 4D was expecting a table`, unlike `GET TABLE PROPERTIES`, whose `Pointer`-typed parameter accepts the same pointer variable. For a runtime-resolved table, build a single-statement formula over an interprocess pointer array and `EXECUTE FORMULA` it. Measured on 21 R5 (100189). |
| `EXECUTE FORMULA(code)` | One statement per call. Multi-statement formula text (separated with `Char(Carriage return)` or line feeds) fails with `[48] Syntax error` although each statement succeeds alone; build state in the caller and share it through process or interprocess variables. Measured on 21 R5 (100189). |
| `CREATE INDEX` on an already-indexed field | **Silent no-op.** Creating an index whose field/type combination the field already carries (for example a second B-tree on `Companies.companyName` next to a named `Companies_companyName`) raises no error, creates no index and changes `getIndexes()` not at all -- a `done` status after the call proves nothing. Verify the round trip by re-reading `getIndexes()` and looking for the new name. Measured on 21 R5 (100189). |
| `DELETE INDEX(name)` on a catalog-defined index | Transient. The index disappears from `getIndexes()` for the session, but the catalog definition recreates it at the next database open (the index builder logs it "built" again). Deleting a runtime-created index is permanent. Measured on 21 R5 (100189). |
| `Not($x)` for logical NOT | The `!` prefix is the **date literal** marker (`!2026-11-30!`), so `!$flag` is a type error, not a negation. There is no `!`/`NOT` operator on booleans in 4D code: write `Not($flag)`. Measured on 21.2 (100694). |
| `Date("2026-11-30")` | Locale-dependent: a bare `YYYY-MM-DD` parses only where the system's short date order is year-month-day (as on the 21.2 (100694) host where it was measured). `Date` reads ISO only as `YYYY-MM-DDTHH:MM:SS`, so write `Date("2026-11-30T00:00:00")` (see "Value Types, Null and Guards"). |
| `String($d;"M月D日")` | The `D` picture token is the **day of year**, not the day of month: `String(!2026-12-05!;"M月D日")` gives `12月339日`. For day-of-month compose with the `Day of` command (`String($d;"M月")+String(Day of($d))+"日"`). `Day of Week` does not exist -- use `Day number` (see its row). Measured on 21.2 LTS (100695). |
| `Date($x)` on a Null value | Runtime error **8** `An Alphanumeric argument was expected` — `Date()` does not accept Null, and entity attributes that are legitimately empty (e.g. an unset 完了日) hit it on real data. Guard first: `If ($x#Null)`. Measured on 21.2 LTS (100695). |
| `Time($x)` on a Null value | Runtime error **59** `4D was expecting a text expression or a time expression or a document reference or a numeric expression` — same guard as the `Date(Null)` row. Measured on 21.2 LTS (100691). |
| `Time("9:13:57")` with a single-digit hour | Runtime error **54** `Argument types are incompatible` — the text form of `Time()` expects a fully zero-padded `hh:mm:ss` (or `hh:mm:ss am/pm`) string; `9:13:57` is not parsed as a time. Zero-pad before converting (`String($h; "00")+":"+$m+":"+$s`). Sample data exported from FileMaker carries single-digit hours verbatim, so a seed script hits this on the first one-digit time. Measured on 21.2 LTS (100695). |
| `Date(y; m; d)` | `Date` takes **one** parameter; there is no three-argument date constructor. IDE Check Syntax rejects `Date(Year of(Current date); Month of(Current date); 1)` with `Integer型をDate型にキャストすることは不可能です` + `タイプが一致しません` (`tool4d-lsp-stdio validate` reports 0 diagnostics for it). Build the date by arithmetic instead: first of the current month is `Current date-(Day of(Current date)-1)` (Date ± Integer is day arithmetic). Measured on 21.2 LTS (100691). |
| `DateTime(...)` | **Not a 4D command** — in any version (the Date and Time theme has `Date`, `Time`, `Timestamp`, `Add to date`, …; no `DateTime`). The parser resolves `DateTime($x)` as a call to a **project method** named DateTime, so `validate` reports a bare `Syntax error`, hover finds nothing, and at runtime it raises `[-10508] Project method not found` (which an `ON ERR CALL` handler then swallows, leaving the result empty). 4D has no combined date+time type: use `Timestamp` for a UTC ISO stamp (takes **no** arguments — `Timestamp($x)` is a syntax error **58**) or combine a Date and a Time explicitly. Measured on 21.2 LTS (100691). |
| `Null` into a typed `#DECLARE` parameter | The type error is raised **at argument binding**, so a `Null` guard inside the method body never runs: `#DECLARE($d : Date)` + `$d:=Null` at the call site aborts even though the method starts with `If ($d#Null)`. Same for `Integer` parameters fed nullable entity attributes (e.g. unset FK IDs). Type the parameter `Variant` (`#DECLARE($d : Variant)`) and keep the in-body guard — or guard at every call site. Hit on real data: `DateText($work.dueDate)` with 12 of 17 work items storing no 納期. Measured on 21.2 LTS (100691). |
| `TEXT TO DOCUMENT` / `Document to text` with a POSIX path | Fail with error **15** on absolute POSIX paths such as `/tmp/x.txt` -- the classic commands expect HFS-style paths. Use the File API instead: `File("/tmp/x.txt").setText($s)` / `.getText()`. The write overwrites an existing file: use an authorized new private path and check for collisions. Measured on 21.2 tool4d (100694). |
| `Folder(fk temporary folder)` | Runtime error in tool4d headless runs. Use `Folder(Temporary folder; fk platform path)` -- and note the returned `platformPath` is an **HFS** path (`Macintosh HD:private:var:...`), so classic file commands fed with it fail too (see the POSIX row above). Measured on 21.2 tool4d (100694). |
| `Folder(fk desktop)` | The constant is **`fk desktop folder`**, not `fk desktop`: the wrong name parses as an undefined variable and the line aborts with `[59] 4D was expecting a text expression` (an Integer is expected where the parser sees a Text). `Folder(fk desktop folder).path` returns the POSIX path `/Users/<name>/Desktop/`. Measured on 21.2 LTS (100695). |
| `Day of Week(date)` / `$d.dayOfWeek` | Neither exists. `Day of Week($d)` resolves as an unknown project method (`[-10508] Project method not found`, or error 15 when the parser reads the call differently); a Date has no `.dayOfWeek` member. Use the **`Day number`** command: 1–7 with **Sunday=1**, and **2 for a null date**, so guard nulls first or every null date reads as Monday. `Day number(!2023-08-16!)` → 4 (Wednesday). For a Monday-first index, `($d-!2000-01-03!)%7` (0 = Monday). Measured on 21.2 LTS (100695). |
| `READ PICTURE FILE(path; pictureVar)` | Statement form with the path first; `PICTURE FROM FILE` is the function form (`$pic:=PICTURE FROM FILE(path)`). Measured on 21.2 (100694). |
| `Get database parameter(User param value; $text)` as a bare statement | `Compile project` rejects it with `[This function has been called as a procedure]` -- the command is a function, so its return value must be captured even when the value arrives through the out parameter. Interpretation runs the bare form without complaint, so a headless self-test can pass every run and still fail to compile. Capture it: `$status:=Get database parameter(User param value; $text)`. Measured on 21 R5 (100189). |
| Bare `return` without a declared return | A method that ends with `return True` / `return False` but has no `#DECLARE -> $ret : Type` runs fine interpreted and passes `tool4d-lsp-stdio validate` with 0 diagnostics -- but 4D 21 R5's IDE Check Syntax reports `\u30d1\u30e9\u30e1\u30fc\u30bf\u30fc $0 \u304c\u660e\u793a\u7684\u306b\u5b9a\u7fa9\u3055\u308c\u3066\u3044\u307e\u305b\u3093` ($0 is not explicitly defined) at **every** return statement, and the untyped result leaves callers unchecked: comparing it (`If (Save=False)`) or passing it as a parameter adds more Check Syntax errors to every call site. Declare the return (`#DECLARE -> $ok : Boolean`) and drop any same-named `var` -- the declared return variable must not be redeclared (see the redefinition pitfall). Measured on 21 R5 (100189) vs 21.2 LTS (100694). |
| Ternary with command-call branches | `var $b : Boolean` + `$b:=(cond ? Confirm("a") : Confirm("b"))` passes the 21.2 LTS LSP but 4D 21 R5's IDE Check Syntax aborts the line with `\u5185\u90e8\u30a8\u30e9\u30fc\uff1a# 36` + `\u30b7\u30f3\u30bf\u30c3\u30af\u30b9\u30a8\u30e9\u30fc` (internal error #36, syntax error). Plain `If (cond) ... Else ... End if` checks clean on both. Measured on 21 R5 (100189) vs 21.2 LTS (100694). |
| `PICTURE TO BLOB(picture; blob; type)` | The picture format is the **third** parameter, after the destination blob; writing the format string second (`PICTURE TO BLOB($pic; "image/png"; $blob)`) fails at runtime with `[59] 4D was expecting a field or a variable or a parameter` and the command silently produces nothing. `tool4d-lsp-stdio check-syntax` on 21.2 LTS (100694) passes the wrong order with 0 diagnostics; 21 R5 (100189) reports `Impossible to cast Text to Blob`. The codec accepts a MIME type (`"image/png"`) or an extension (`".gif"`); list the available ones with `PICTURE CODEC LIST`. Verified against developer.4d.com/docs/commands/picture-to-blob. |
| `dataClass.count()` | **Does not exist.** Count with **`dataClass.getCount()`** (the ORDA `SELECT COUNT` equivalent -- verified against `.all().length`, same result, without materialising an entity selection), or `.query(...).length` when you need a filtered count. Calling `.count()` on a dataclass aborts with `[-10729] Unknown member method`; the 4dlsp validator does not flag it, and it also misses **undeclared variables** that 4D Developer's Check Syntax reports as hard errors (`The variable $L has not been explicitly declared`) -- run Check Syntax in the IDE for that class of mistake. Measured on 21.2 LTS (100695). (Other runs, on 100694 and on another 100695 project, **did** emit warning 550.2 for `ds.X.count()`: treat that warning as a real error, it looks like a false positive but is not.) The aggregates (`min`, `max`, `sum`, `average`) are entity-selection functions, not dataclass ones: see the `dataClass.max()` row below. |
| `entitySelection.limit(start; length)` | **Does not exist on 21.2 LTS (100695)** — `ds.X.all().limit(0;0)` compiles with only warning 550.2 (`The function or property limit does not exist on type cs.XSelection`) but raises `[-10729] Unknown member method` at run time (verified live under tool4d). For a guaranteed-empty selection use **`ds.X.newSelection()`** — a blank non-shareable entity selection ([DataClass.newSelection](https://developer.4d.com/docs/API/DataClassClass)). Measured on 21.2 LTS (100695). |
| `File.exists` / `File.size` / `File.delete` | **Properties, not methods** for the first two: `$file.exists` and `$file.size` (the call forms `$file.exists()` / `$file.size()` abort with `[-10729] Unknown member method`). Deleting a file is `$file.delete()` -- there is no `remove()` member. Measured on 21.2 LTS (100695). |
| `entitySelection.length()` | **`length` is a property, not a method** on entity selections: `$sel.length()` aborts with `[-10729] Unknown member method`, the same family as `.count()` / `.limit()` above; write `$sel.length`. Measured on 21.2 LTS (100695). |
| Null ORDA attribute into `String()` / a typed variable | A Null entity attribute is a third trap alongside the property/method rows: `String($e.nullAttr)` renders the literal text `null` (a plain `var` holding Null renders `""`), `Replace string($e.nullAttr; ...)` aborts for want of an alphanumeric, and `$t:Text; $t:=$e.nullAttr` aborts with `[-10718] The 'null' value cannot be assigned to destination variable`. ORDA text attributes legitimately hold Null (fields left empty at seed time). Guard once -- `If ($e.attr=Null) $attr:=""` -- before `String()`, `Replace string()` or any typed destination. Measured on 21.2 LTS (100695). |
| `File.open("append")` on a missing file | Raises error 5 *Access denied* when the file does not exist yet, and `Test path name` on a `/PACKAGE` token path returned `-43` even after the file was created. For an append-style log, one option is one file per event (`Folder(...).create()`, then `File($dir+Generate UUID+".json").setText(...)`). Use a new private directory and check for collisions; a UUID and a prior check are not an exclusive-create guarantee. The 21.2 LTS LSP may also warn that `exists` is not a member of `4D.File` (the member is declared on `Document`); that warning is noise, the property works at runtime (row above). Measured on 21.2 tool4d (100695). |
| `File(...).append(...)` | **No `.append()` member on `File`**: the call aborts with `[-10729] Unknown member method` — use `setText`/`getText` round-trips or one file per event (row above). Compounding trap: if the *error handler* installed with `ON ERR CALL` itself calls the same missing member, the error raised inside the handler is unhandled and **4D aborts the run into the design environment** (the Explorer window appears, the startup method stalls mid-run) — keep the handler to `LOG EVENT`/variable capture only. Measured on 21.2 LTS (100695). |
| `var $x : Longint` | **Not a valid type keyword** in the modern `var` declaration: every such line is a parse-time `Syntax error` (4dlsp flags it, unlike undeclared variables which it misses). Use `var $x : Integer` -- in the new syntax `Integer` is the 4-byte integer; `Longint` survives only as the legacy `C_LONGINT` directive. Measured on 21.2 LTS (100695). |
| `Localized string(name; param1; ...)` | The substitution-parameter signature does not exist on 21.2 LTS: passing more than the resource name fails to **parse** with `[58] A ")" was expected` (the interpreter rejects the extra arguments at token level, so the LSP-free runtime error appears wherever the line lives, e.g. a form method). Fill `{1}`/`{2}` placeholders yourself: `Replace string(Replace string(Localized string("Key"); "{1}"; $a); "{2}"; $b)`. Measured on 21.2 LTS (100695). |
| `CANCEL DIALOG` | **Does not exist.** With a non-modal `DIALOG(form; data; *)`, the window closes automatically on a standard action or a call to the plain `CANCEL` / `ACCEPT` commands (4D docs, DIALOG). Caveat measured on 21.2 LTS (100695): `CANCEL` only targets the dialog when it runs in **form-related code** (an object method or the form method, e.g. an `On Clicked` or `On Close Box` branch). The same `CANCEL` executed in a worker via a later `CALL WORKER` message -- outside any form event context -- leaves the window open.
| `Form cancelled` | **Does not exist** (FileMaker habit). Test the `OK` system variable instead: a blocking `DIALOG` sets `OK` to 1 on `ACCEPT` and 0 on `CANCEL`, so the accepted path is `If (OK = 1)` and the cancelled path `If (OK # 1)`. |
| `Is Null date($d)` / `Is Undefined($x)` | **Not commands** -- both fail to parse (`Syntax error` in `validate`/`check-syntax`); they only look like members of the `Is null` / `Undefined` family. Test an empty date with `($d=!00/00/00!)` and undefined-ness with `Undefined($x)`. Measured on 21.2 LTS (100694). |
| `throw("message")` — first parameter is an Integer | The signature is `throw ( errorCode {; description } )` or `throw ( errorObj )`; there is no single-Text form. `throw("SeedData: … failed")` passes `tool4d-lsp-stdio check-syntax` with 0 diagnostics, while the IDE's 構文チェック flags every call site with タイプが一致しません — found only after the compiled-mode check (4D 21.2 LTS 100695). The failure paths of a seed/test method are exactly where a runtime `throw` would fire, so an interpreted test run never exercises them. Write `throw(1001; "context: "+$status.statusText)` with app-scoped codes; the bundled syntax help (`4D.app/Contents/Resources/ja.lproj/syntaxJA.json`, key `_command_/throw`) carries the signature when offline. |
| `Hour of(time)` | Does not exist (same `[-10508]` failure mode). A 4D time is seconds since midnight: hour = `time\3600`, minute = `(time\60)%60`. |
| `DISABLE BUTTON(*; "name")` | In a 21.2 LTS (100695) project, this FileMaker-style bare spelling resolved as an unknown project method, with LSP/Check Syntax errors and runtime `[-10508] Project method not found`. Use `OBJECT SET ENABLED(*; "objectName"; False)` and `True` to re-enable. This is distinct from the obsolete `_O_DISABLE BUTTON` / `:C193` command in converted legacy code; see [4denablebutton](../../4denablebutton/SKILL.md) and verify command identity and scope before migrating. |
| `LISTBOX SET PROPERTY(*; "column"; lk enterable; False)` | There is **no `lk enterable` selector** -- the constant parses as an undefined variable and the call fails Check Syntax / compile. Column editability is not a list box property: use `OBJECT SET ENTERABLE(*; "columnName"; False)`. Measured on 21.2 LTS (100695). |
| `DataClass.save(obj)` | `DataClass` has no `.save` member: `[-10729] Unknown member method`. Create with `ds.X.new()`, assign fields, then call `$entity.save()`. |
| `dataClass.max()` / `.min()` | **Do not exist** (same family as `dataClass.count()` above). Aggregates are **entity-selection** functions: `ds.X.all().max("field")`, `.min()`, `.sum()`, `.average()` (there is no `.avg()`). (`.first()` is the same trap: see the `ds.<Dataclass>.first()` row above.) `entitySelection.count("attr")` is **not** the size: it counts the non-null values of an attribute (`SELECT COUNT(col)` semantics); the size of a selection is **`.length`**. |
| `entitySelection.delete()` | **Does not exist.** Remove the records of an entity selection with **`entitySelection.drop()`** (it returns the entity selection, not a status object: `skills/4dorda/SKILL.md`), and a single entity with `entity.drop()` (see the `entity.delete()` row below). Warning 550.2 `The function or property delete does not exist on type cs.XSelection` is **correct** here, not noise. A `.delete()` call only gets past Check Syntax / `Compile project` when the selection is held in a generic `Object` (`var $es : Object`), which turns off the member check; type it `4D.EntitySelection` or `cs.<DataClass>Selection` so the compiler catches the mistake. |

The `ISO` format constants produce full date+time strings, so a value destined
for an API that wants `YYYY-MM-DD` or `HH:MM:SS` needs a slice
(`Substring(String($d; ISO date); 1; 10)`), a date pattern such as
`String($d; "yyyy-MM-dd")` ([String](https://developer.4d.com/docs/commands/string)),
or the three-argument combined form.
Measured on 21 R5 (100176).

## SQL: `QUERY BY SQL`, the SQL server and 4D's SQL dialect

Measured on 4D 21.2 while testing an application that uses 4D's SQL server
and an ORDA bridge.

* **tool4d has no SQL engine.** `SQL EXECUTE`, `START SQL SERVER`,
  `QUERY BY SQL` and `Get database parameter(SQL Server Port ID)` all raise
  error 33 (*Unimplemented command or function*). Use `4D --headless` with a
  data file for anything SQL (see `4dcli`, "Choosing the Right Engine").
* **`QUERY BY SQL` is not thread safe** (`Thread safe | no`). Call it only from
  a cooperative process or worker. `Create entity selection` is thread safe.
* **`Create entity selection([T])` is live-linked** to the current selection
  of `[T]`, not a copy: later `QUERY`/`ALL RECORDS` in the same process change
  it. Take `.copy()`, then `REDUCE SELECTION([T]; 0)`.
* **`QUERY BY SQL` errors are catchable and precise.** Inside `Try/Catch`,
  a malformed condition raises 1301 (`SQLS`) with the character interval, for
  example *Parsing failed in or around the following substring interval -
  ( 36, 38 ) - ...ID <== 5...*. A second statement after `;` raises 1422 and
  is not executed. The SQL server, by contrast, only answers with a generic
  *Failed to execute statement* (1102).
* **`QUERY BY SQL` accepts more than a WHERE clause:** `ORDER BY` inside the
  formula is honoured, and the order survives `Create entity selection`.
  Subqueries can read other tables.
* **The formula can read 4D variables** through `:var` and `<<var>>`
  references. When the condition comes from outside (a client, an HTTP
  request), refuse `:`, `<<`, `{` (ODBC escapes such as `{fn …}`), `;` and
  comments outside `'strings'` and `[identifiers]` before running it.
* **`IN (subquery)` over a Cluster B-tree column returns the first record** in
  21.2. When the column the subquery selects has a Cluster B-tree index
  (catalog `index type="3"`, `Cluster BTree index`),
  `x IN (SELECT col FROM T WHERE …)` returns only the outer table's first
  record for any non-empty subquery, and `NOT IN` returns all records but the
  first, silently. It's the same through `QUERY BY SQL`, `SQL EXECUTE` and the SQL
  server. With no index, a standard B-tree (type 1) or type 7 the result is
  correct, and so are `= ANY (subquery)` and a correlated `EXISTS`; use those.
  Relations and the "foreign key" option play no part: a relation field without
  an index is fine, and an indexed field outside any relation fails. A
  non-unique index created through the structure editor or catalog may well be
  a cluster index; check `type` in `catalog.4DCatalog`.
* **4D SQL dialect:** identifiers only as `[name]` (`"name"` and `` `name` ``
  fail to parse, and there is no escape for `]`); dates and times as strings
  (`'2024-01-02'`, `'08:30:00'`); booleans `TRUE`/`FALSE` in `SET`/`VALUES`;
  BLOBs as `X'…'`; `LIMIT n OFFSET m` works; derived tables
  (`FROM (SELECT …)`) do not parse. Unquoted column aliases come back upper
  case.
* **`_USER_COLUMNS.DATA_LENGTH` is in UTF-16 bytes:** an Alpha 80 field
  reports 160. Divide by 2 for a character limit.
* **Inside 4D, `SQL EXECUTE` cannot describe an arbitrary query:** results bind
  to arrays whose count and types must be known in advance, and binding Object
  or BLOB arrays, or `SQL LOAD RECORD` into an offscreen list box, hung headless
  4D. A generic SQL client has to speak the SQL server's network protocol
  instead (TCP 19812).
* **The SQL server's TLS** (Settings → SQL → *Enable TLS*, stored as
  `<sql><publication enable_ssl="true">`) is TLS from the first byte on the
  same port, with no upgrade step. A plain client is reset on its first
  request; a plain server does not reject a TLS ClientHello but waits, so a
  client probing for TLS needs its own short timeout. Without certificate files
  4D serves a self-signed certificate (subject `www.4d.com`, no subject
  alternative names) **regenerated at every start**, so it cannot be pinned or
  verified. `key.pem`/`cert.pem` next to the project folder, in `Project/`,
  `Resources/`, `Certificates/` or the data folder were not picked up for the
  SQL server; the right location for 21.2 is still unknown.
* **4D's own ports:** 19812 (SQL), 19813 (client/server application server)
  and 19814. A component that listens on a port should default to a port
  outside that range.

## Syntax

* **Project method names are matched case-insensitively against command
  names, and a collision is reported as if you had written the command.** A
  logging helper named `trace` shadows the built-in `TRACE` command: every
  call site `trace("step 1")` parses as `TRACE("step 1")` and fails with
  error 58 `A ")" was expected` at runtime, while the LSP reports
  `The function TRACE received too many parameters` at *each* call site --
  the diagnostic names a command you never wrote, which sends you hunting
  for a syntax problem instead of a naming one. Rename the method
  (`CaptureTrace`, `LogTrace`, …) and update the call sites. Measured on
  21.2 LTS (100691).
* `BASE64 ENCODE` has **no function form**. `Base64 encode($html)` parses,
  returns **Null** and overwrites `$html` in place, so
  `$url:="data:…,"+Base64 encode($html)` silently builds `"data:…,"+""` --
  the assignment succeeds and the bug only surfaces when the consumer
  rejects the truncated URL. Use the out-parameter signature
  `Base64 encode($html; $b64)` (or the in-place form) and concatenate
  afterwards. Measured on 21.2 LTS (100695).
* `End for each ($v)` with the variable trailer is **rejected inside a
  project**: `tool4d-lsp-stdio validate` reports `Missing trailer` on the
  `For each` line and `Syntax error` on the `End for each ($v)` line for
  any file under `Project/Sources/`, regardless of the loop variable's
  declared type. The identical file validates with 0 diagnostics when it
  lives outside the project (e.g. `/tmp`), which makes the failure look
  like a content problem when it is not. Write a bare `End for each`.
  Measured on 21.2 LTS (100691).
* A statement ends at the line end unless that line ends with `\`, which
  continues it ([Code on several lines](https://developer.4d.com/docs/Concepts/quick-tour)).
* 4D string literals support the escape sequences `\t`, `\n`, `\r`, `\\` and
  `\"`. 4D's own line delimiter in text fields and form objects is CR, so use
  `\r` (or `Char(Carriage return)`) rather than `\n` for multi-line text shown
  in a form.
* There is **no `Else If`**: `Else If ($x)` on one line after an `If` block is
  a plain syntax error (`[37]`-family at parse time). Nest a second `If`
  inside the `Else` branch instead.
* The inequality operator is `#`. `!=` is not parsed by the 21.2
  interpreter/LSP: the line containing it fails with `Missing expression`
  (the diagnostic points at the line *after* the condition). `<>` fails
  the same way -- it is the SQL/VB spelling agents reach for first, and a
  file full of `<>` produces a wall of parse errors. Rewrite
  `$a != ""` / `$a <> ""` as `$a # ""` and `$e != Null` as `$e # Null`.
  Measured on 21.2 LTS (100695).
* **Class `property` ordering:** `property` declarations must appear **before**
  `Class constructor` and all `Function` definitions. Placing them after
  `Class constructor` fails `Compile project` on `tool4d 21 R5 (21R5.100227)`
  with `"Class property must be defined before all functions."` (plus cascading
  `"Syntax error"` diagnostics on the `property` lines).
* **Shared singletons**: `cs.MyClass` is the *class object*, not the
  instance -- `cs.MyClass.member()` aborts with `[-10729] Unknown member
  method`. Obtain the instance with `cs.MyClass.new()`; for a class
  declared `shared singleton Class constructor()` every `.new()` returns
  the same shared instance, so call sites can use
  `cs.MyClass.new().member(...)` directly. Mutating `This.*` inside a
  shared singleton requires a `Use (This) ... End use` block -- outside
  one, the write aborts with `[-10719] Shared Object needs a "Use" before
  altering a property`. Measured on 21.2 LTS (100695).
* `ON ERR CALL("")` is **not stacked**: a subroutine that clears the handler
  (the usual last line of an error-trapping helper) disarms the *caller's*
  handler for the rest of the process, so errors after the call surface as
  raw `4DRT` alerts instead of reaching the test's `dump_on_err`. A method
  that installs its own handler should capture and restore the previous one
  with `Method called on error`. Measured on 21 R5 (100189).
* An ORDA entity attribute that is **null** cannot be assigned to a typed
  variable: `$name:=$entity.title` raises error -10718 *The 'null' value
  cannot be assigned to destination variable* when the attribute is null
  (an empty-string check never gets a chance to run). Guard with
  `If ($entity.title#Null)` first. The same null surfacing as a plain value
  breaks concatenations with error 15 and `Length()`/`String()` arguments
  with error 59.
* `Choose(cond; a; b)` **evaluates every argument**, not just the selected
  one: `Choose($e.d=Null; ""; String($e.d))` still raises inside
  `String($e.d)` when `$e.d` is null. Build nullable values with `If`/`Else`
  into declared variables instead. Measured on 21.2 LTS (100694).
* An **unknown constant passes check-syntax with zero diagnostics** and is
  *undefined at runtime*: `FORM Event.code=On Double Click` compiles clean
  (LSP `validate` and project-wide `check-syntax` both report nothing) but
  `On Double Click` is not a constant — `String(On Double Click)` returns an
  empty string under tool4d, so the comparison never matches and the handler
  silently never runs. The real constant is `On Double Clicked` (code 13;
  `On Clicked` is 4). The JSON event name in the form's `events` array drops
  the `-ed` the other way: `"onDoubleClick"` ↔ constant `On Double Clicked`.
  Measured on 21.2 LTS (100694): both spellings validate, only the `-ed`
  spelling resolves. When an event handler "does nothing", print the constant
  with `String()` in a headless probe before trusting a clean syntax check.
| `entity.delete()` | **Does not exist** — ORDA entity removal is **`entity.drop()`** (`entitySelection.drop()` is the selection form; a dataclass has no `drop()`). `$entity.delete()` aborts with `[317] A function was expected` at runtime, and the 21 R4-era 4dlsp validator warns `The function or property delete does not exist on type cs.SitesEntity (550.2)` — **the warning is right**; do not dismiss it as an analyzer gap (contrast the `File.exists` noise row above: check which member family the warning names against the docs before treating 550.2 as noise). Measured on 21.2 LTS (100694). |
| ORDA query string `field :1` without the operator | Every criterion needs its comparison operator: `"photoTitle = :1 | site.name = :1"`. The bare form `"photoTitle :1 | site.name :1"` fails with a misleading pair of errors — `[-10718] The 'null' value cannot be assigned to destination variable` plus `[1500] The "|" attribute cannot be found in the "Photos" dataclass` — pointing at the `|` instead of the missing `=`. Measured on 21.2 LTS (100694). |
* `#DECLARE` must precede every executable statement and declaration, but
  comment lines, blank lines and the `//%attributes` line may come before it
  (see `4dmodernise` `references/declarations.md`; checked on 21 R4 to 21.3).
  To return a
  value, declare its type: `#DECLARE($a : Text) : Text`, or name the result
  with `#DECLARE($a : Text) -> $r : Text`.
  `Longint` is **not** a valid declared type (syntax error in the
  parameter declaration); use `Integer`. `Variant` is accepted and is the
  right choice for a nullable return. Untyped parameters
  (`#DECLARE($s)`) accept object members and variants at run time.
  Measured on 21.2 LTS (100695).
* A single-line `If cond ... End if` written on one line raises error 15
  (`This operation is not compatible with the two arguments`) at run
  time inside entity-class computed getters, and was observed doing the
  same inside a project method under tool4d. Always write the three-line
  form. Measured on 21.2 LTS (100695).
