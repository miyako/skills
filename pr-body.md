Findings from porting the Claris FileMaker sample 適格請求書発行事業者登録番号確認 (app 0122) to a 4D 21.2 project, following #154/#156/#176.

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

## Round 4 — the オーダー管理 UI pass (same project, follow-up turns)

- **4dform property reference / focus**: `focusable: false` is the primary
  tool for click-does-not-steal-focus (list box keeps arrow keys, `EDIT
  ITEM` cell protected); `Focus object` is a getter, `GOTO OBJECT(*; name)`
  the only setter; `OBJECT Get pointer` takes selector constants (`Object
  named; …`), not the `*`-name form.
- **4dform screenshot rendering**: a selection made in the same cycle as a
  list box dataSource reassignment is wiped by the end-of-cycle re-render —
  defer the re-select one cycle via `CALL FORM`; `LISTBOX GET CELL
  POSITION` is not proof of a visible highlight; `POST KEY` does not reach
  a cell editor from a `CALL FORM` helper; assert the visible highlight by
  row-background pixel diff (dark mode `(30,30,30)` vs `(69,69,69)`).
- **4dstartup**: `--startup-method` runs in process 1 (the `On Startup`
  start task queued via `CALL WORKER(1; …)` is starved behind it — call
  the start method directly); `CALL WORKER(1; …)` from process 1 is a
  self-queue that never runs before `QUIT 4D`; a `CALL FORM` task is
  delivered only when the target process goes idle (a `DELAY PROCESS`
  wait loop starves it — return instead).
- **4dcli tips**: 4D ignores SIGTERM (`timeout`/`kill -TERM` leave it
  running — `pkill -9 -f` on the run's unique token); code after `ACCEPT`
  in an object method never runs; `Form.xxx:=` outside a form context
  raises 未定義のオブジェクトです.
- **4dlang pitfalls**: `WRITE PICTURE FILE` silently writes nothing with a
  raw POSIX path — use `File($path).platformPath`.
- **4dorda**: `indexOf` is an entity method (`$entity.indexOf($selection)`);
  `EntitySelection.length` vs the attribute-argument `.count()` overload
  (LSP flags neither); `reload()` before `save()` on long-held entities;
  `integrity="reject"` relations refuse `drop()` of a referenced parent at
  the datastore level even when child rows hold only snapshot columns.

## Round 5 — the hand-off redone (same project)

- **4dorda**: entity selections are shareable by default — `.add()` on a
  `query()`/`all()` result raises 1637; build list-backing selections with
  `.copy()` and grow them in place (`.or()` reassigns the dataSource and
  re-triggers the wipe).
- **4dform screenshot-rendering**: appended rows need TWO deferred cycles —
  binding+sync at N+1 (paints nothing; `LISTBOX SELECT ROW` here writes
  Null back through currentItemSource), row select at N+2; the selected-row
  background is `(70,70,70)` with `(69,69,69)` anti-aliasing.
- **4dform property-reference / formData**: the form class instance passed
  to DIALOG carries results back on itself (`$form.createdOrder`) — no host
  object needed.

## Round 6 — the 適格請求書発行事業者登録番号確認 port (app 0122)

- **4dorda / Null Safety**: an empty string saved through ORDA reads back
  as **Null** on a fresh read (`Value type` 255; `Length()` raises error
  59, assigning it to a `Text` variable raises -10718) while the
  in-memory entity still reports text — the round-trip hides in
  single-process probes. The catalog knob `never_null="true"` ("Map NULL
  values to blank values") makes the same seed read back as empty text;
  verified both ways on 21.2 LTS (100695) with a fresh data file per
  run. Blanket-marking every non-PK field makes a port Null-safe by
  construction.
- **4dlang / JSON**: `JSON Parse` converts ISO date strings to dates
  (`{"d":"2023-10-01"}` → `C_DATE`, `Value type` = Is date). A text-only
  reader tolerant of missing keys silently drops every date-typed field
  — no error, just empty values, which also flipped the 有/無 decision
  derived from them. Read date-bearing JSON through a Variant-typed
  helper handling `Is date` and `Is text`.
- **4dlang / 4D.HTTPRequest**: `dataType: "text"` rejects non-text
  `Content-Type`s — `.wait()` returns `errors`
  (`HTCL errCode 9 "Unsupported type for \"body\" attribute"`) instead of
  a response, so a status-driven caller reports "could not connect" for
  a connection that succeeded. A local mock server must send an explicit
  text `Content-Type` (bare `python3 -m http.server` serves
  `octet-stream` for extensionless files).
- **4dorda / DataClass members**: refinement — one-shot
  `tool4d-lsp-stdio validate` *does* flag `ds.X.first()` / `.max()` /
  `.count()` misuse as `warning 550.2` while `check-syntax` reports
  nothing; the warnings are easy to dismiss (the same member names exist
  on EntitySelection one class down) but are real.
- **4dcli**: `--data` in project mode wants the **`.4DD`** — a `.4DB`
  path is silently ignored and the run falls back to the project's
  default data name (`[-10524] … last known location: '…:Data:data.4DD'`,
  naming a path you never passed). `/PACKAGE` in a startup method
  resolves to the project folder root, so `Compile project`'s
  `compile.json` lands next to `Project/`, not inside it. And
  `rsync --delete` onto a scratch copy deletes the scratch-only files
  (capture chain, mock variants) — re-create them after every sync; the
  symptom reads like `[-10508] Project method not found` project defect.
- **4dform / input**: doc consistency fix — `dateFormat` accepts only the
  named enum in the form JSON (schema rejects `yyyy/MM/dd`; the runtime
  would render it); `input.md`'s format table said "or custom pattern"
  and now matches `property-reference.md`.
- **4dtools**: the release-gap note is stale — `v0.1.1` ships the
  `fmp2json` / `fmp2sqlite` assets for all platforms; the note now says
  so and keeps the asset-presence check.

## Round 6 follow-up — the live UI review (same project)

- **4dform / buttons**: `flat` + `borderStyle:"none"` paints a **white
  pill** in the light scheme — the header buttons' white `stroke` labels
  vanished (OCR read every label on the form except the buttons'; the
  button crops were ~90 % white where the blue band should show). Fix:
  `style:"toolbar"` for borderless buttons on a coloured band; explicit
  contrast (`flat` + dark `stroke`) for the rest. Documented in
  `button.md`'s borderStyle table. (The `defaultButton` suggestion that
  first shipped here is retracted below.)
- **4dform / inputs**: the `multiline:"automatic"` default lets a short
  single-line field accept Return and wrap — set `"multiline":"no"` on
  every single-line input (the input.md rule, now applied to a whole
  port).
- **4dform / layout**: inputs stacked at exactly their own height (24 px
  pitch, 24 px inputs) read as one merged area and focus rings overlap
  the neighbours — keep a visible gap (26 px pitch / 22 px inputs here).

- **4dstartup / menu bar**: the reference snippet installed the menu bar
  **after** the window-reuse loop — whose `return` (window already open)
  skips it. A process that returns without `SET MENU BAR` has no working
  menus while no form is displayed. Moved `SET MENU BAR(1)` before the
  reuse loop (every worker-1 pass reaches it) and documented that it
  complements, not replaces, the form-level `"menuBar"` association
  (`4dform` input.md, "Associated menu bar") — the form association
  activates the right bar when a window comes to the front, the process
  call covers the no-form state.

- **4dform / buttons, follow-up**: do not reach for `defaultButton:true`
  as a contrast fix for a "primary" button — a default button captures
  the Return key (checkbox.md, "Return key"), so in a data-entry form
  Return fires the button instead of staying in the text. Refined the
  borderStyle note in `button.md`: explicit contrast = `flat` + dark
  `stroke`; `defaultButton` only for forms with a real accept/confirm
  flow.

## Why these shipped at all — audits have to run, not be recalled

Every trap above was already documented in the skills when the port was
written: `listboxType` is in listbox.md ("Other Properties Often Written
Wrong"), `multiline:"no"` is in input.md, the dateFormat enums are in the
schema, the coloured-button pair is in button.md. The port shipped them
anyway — the rules were read while authoring and not re-checked at
done-time. Prose does not survive a hundred-object form; a check that
runs does.

So the 4dform Definition of Done gains step 4:
`skills/4dform/scripts/check_documented_rules.py` re-checks the
documented per-object rules mechanically over every form (input without
`multiline`, list box without `listboxType`, `flat` + `borderStyle:"none"`,
border colours without the custom pair, `defaultButton` as a review flag,
non-enum date/time formats, missing form `menuBar`). New measured traps
go into the object reference AND into this script.

Validation: `python3 .github/scripts/validate_skills.py` → `OK: 35 skills, 97 Markdown files checked`; the script itself was tested against a form seeded with all six violations (all caught) and against the corrected port (clean).
