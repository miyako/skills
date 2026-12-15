---
name: 4dform
description: >
  Design, modify, and validate 4D Form source files (.4DForm): form and
  object JSON structure, form methods and object-method wiring, per-object
  reference material (including list box
  display defaults), layout geometry (rendered vs declared size, alignment,
  overlap checks with form_layout_calc.py), an index of the official form
  documentation pages, the authoring protocol to follow, and schema
  validation against the 4D Form schema. Render standalone PNG previews
  from a .4DForm path with fourdform on macOS or Windows for quick visual assessment,
  then use 4D/tool4d captures for a second opinion when needed.
---

# 4D Form

## Scope

This skill covers 4D Form source files:

* `*.4DForm`

A `.4DForm` file is a 4D-specific JSON artifact.

Do not treat a `.4DForm` as generic JSON. Generic JSON validity is necessary
but is not sufficient to establish that the artifact is a valid 4D Form.

This skill owns form design as well as form validation. Object-level
knowledge lives in `references/` and is loaded on demand -- see the route
table below.

### Not in this skill

* `.4dm` code validation -- `skills/4dlsp/SKILL.md`
* project method attributes and visibility -- `skills/4dmethods/SKILL.md`;
  form and object method bindings are covered here
* 4D command and OOP class syntax -- `skills/4dlang/SKILL.md`. Before
  writing geometry code (centring, `OBJECT SET COORDINATES`, sizes from
  `OBJECT GET BEST SIZE`): 4D evaluates arithmetic **left to right with no
  precedence**, so `$l+($r-$l-$w)\2` is wrong. Parenthesise every
  sub-expression (`skills/4dlang/references/pitfalls.md`).
* project layout, `.gitignore`, `menus.json`, `roles.json` --
  `skills/4dproject/SKILL.md`
* stylesheets, dark mode, Liquid Glass / form themes --
  `skills/4dcss/SKILL.md`
* XLIFF and `:xliff:` labels -- `skills/4dlocalise/SKILL.md`
* `compatibilityVersion` and `tokenizedText` -- `skills/4dproject/SKILL.md`
* running tool4d or 4D from a shell -- `skills/4dcli/SKILL.md`
* the startup method and the window a form opens in --
  `skills/4dstartup/SKILL.md`
* provisioning `boon` and the other helper binaries --
  `skills/4dtools/SKILL.md`

## Authoring Protocol

Follow these four phases in order. Announce the phase before each action,
for example:

```
PHASE: BUILD -- creating Forms/Login/form.4DForm
```

The announcement is not decoration. If you cannot name the phase you are
in, you have drifted, and drifting into open-ended exploration is the
known failure mode for this task.

### PHASE: ROUTE (one step)

Read the route table below. Name the reference file(s) the task needs.
Do not open them yet. Do not list directories to "understand the
structure" -- the structure is fixed and is given in this file.

### PHASE: READ (hard cap)

Read each selected file **exactly once**. Then stop reading.

The reading budget for a whole task is:

* `references/form-concepts.md` -- once, for any form work
* one file from `references/objects/` per object type in the task
* `references/property-reference.md` -- only when resolving a specific
  property name you could not resolve from the object file
* `references/screenshot-rendering.md` -- only when rendering a capture
* `references/async-ui.md` -- only when the form runs long work (timers,
  workers, HTTP callbacks)
* `references/layout.md` -- only when setting or checking object geometry
* `references/docs-index.md` -- only when the object file and
  `references/property-reference.md` leave a question open

You will never need more than three reference files for a single-object
task. There is no prerequisite chain to follow and nothing to remember
across turns: if you lose context, re-enter at PHASE: ROUTE and read the
one file the current object needs.

### PHASE: BUILD

Create the files. Start from the skeleton below rather than from an empty
buffer:

```
Project/Sources/Forms/<FormName>/form.4DForm
Project/Sources/Forms/<FormName>/method.4dm                    (if the form has a form method)
Project/Sources/Forms/<FormName>/ObjectMethods/<Object>.4dm    (per wired object)
```

### PHASE: VALIDATE

Run the done-gate below. The task is not finished until it passes.

## Stuck Detector

This detector applies to **research** -- PHASE: ROUTE and PHASE: READ. It
never restricts work on the artifacts you are building or validating:
re-reading a `form.4DForm` you are editing, re-listing `ObjectMethods/`
during the done-gate, and reading back a file you just wrote are all
normal and expected.

While researching, any of these means **stop researching and start
building**:

* You are about to read a file under `references/` that you have already
  read.
* You are about to list a directory in order to decide what to read next,
  having already listed it.
* You are about to list a directory "to understand the structure".
* Three consecutive reference reads or exploratory listings have happened
  with no file write between them.
* Your last message began with "Let me look at", "Let me examine", or any
  other phrase that describes looking rather than doing.

The recovery is always the same: go to PHASE: BUILD, write the skeleton to
disk, and fill it in from there.

## Starting Skeleton

**START FROM THIS -- fill in the objects.** Write it to
`Project/Sources/Forms/<FormName>/form.4DForm`, then add objects to
`pages[1].objects`.

```json
{
  "$4d": {
    "version": "1",
    "kind": "form"
  },
  "windowSizingX": "variable",
  "windowSizingY": "variable",
  "windowMinWidth": 0,
  "windowMinHeight": 0,
  "windowMaxWidth": 32767,
  "windowMaxHeight": 32767,
  "rightMargin": 20,
  "bottomMargin": 20,
  "events": ["onLoad", "onUnload"],
  "windowTitle": "window title",
  "destination": "detailScreen",
  "method": "method.4dm",
  "pages": [
    { "objects": {} },
    {
      "objects": {
        "myButton": {
          "type": "button",
          "left": 20,
          "top": 20,
          "width": 100,
          "height": 24,
          "text": "OK",
          "method": "ObjectMethods/myButton.4dm",
          "events": ["onClick"]
        }
      }
    }
  ]
}
```

Each of these is a real failure if omitted:

* `pages` needs at least two entries. Index 0 is always visible; index 1
  is the first real page.
* `top` and `left` are required on every object.
* `"method": "method.4dm"` is what binds the form method. Creating the
  file at the conventional path is not enough -- without this property
  `On Load` never fires and the code is silently dead.
* `"method": "ObjectMethods/<Object>.4dm"` is what binds an object method,
  and `"events"` is what lets it receive anything.

### The form method

The form method is not an ordinary project method: **it receives no
parameters.** Data reaches it as `Form`, which `DIALOG` sets from its second
argument (`DIALOG("Form"; $data; *)`). A `#DECLARE($params : Object)` at the
top of a form method is therefore wrong. Interpreted, and under `validate` /
`check-syntax`, it is silent: `$params` is always `Null`, so a
`$params.seed`-style handoff does nothing and reports nothing. `Compile
project` rejects it (tool4d 21.2 LTS and 21 R4) with two errors on the
`#DECLARE` line, `Too many parameters have been passed to this method.` and
`The parameter $1 has not been explicitly declared.`, reported with
`code.type` `formMethod`. Delete the `#DECLARE`; read the key off `Form`
instead:

```4d
: (FORM Event.code=On Load)
	If (Value type(Form.seed)=Is object)
		$scene.seed(Form; Form.seed)
	End if
```

This differs from the start method, which is a real project method that
`CALL WORKER`/`New process` calls with a parameter -- see the `4dstartup`
skill.

Two related facts, both measured on 21.2 LTS (build 100694):

* `Form` is **read-only outside a form context**. In a startup method with
  no form loaded, reading `Form` works (it is an object, `Value type` 38),
  but any property assignment (`Form.x:=...`) raises
  `[-10701] Undefined Object`. Headless test code that drives forms must
  keep form-bound state in local variables.
* An entity rejects arbitrary property assignment with
  `[-10729] Unknown member method`, so handoff data that carries an entity
  plus scalars must be a wrapper: `New object("machine"; $entity)` -- the
  detail form then reads `Form.machine.name`.

### One modal window at a time

A reliable desktop flow is:

```4d
Open form window("Main"; Plain form window)
SET WINDOW RECT(76; 70; 1436; 790)
DIALOG("Main"; {}; *)
```

* `DIALOG`'s `*` makes the call **non-blocking**: the form stays on screen and
  the method continues (`skills/4dstartup/SKILL.md`, `DIALOG(form; data; *)`
  row). Without `*`, `DIALOG` blocks until the form is accepted or cancelled.
* Do **not** pass `*` to `Open form window`. There it means "save the current
  position and size", so a remembered rectangle can reopen partly off-screen
  and override the `SET WINDOW RECT` you just wrote. Call `SET WINDOW RECT`
  every time and leave `Open form window` unstarred.
* Opening a blocking (`*`-less) `DIALOG` from an object method of an
  already-open dialog **stacks** the second modal on the first. Closing or
  raising the first later makes the second appear behind it -- the classic
  "the button opened a window behind the dialog" report. Pick one of these
  instead of stacking:
  * swap content **in place** in the existing form (hide the list box and show
    a preview, then restore it). This avoids a second window and keeps the
    selection state;
  * close the parent before opening the child, then reopen the parent on
    return (pass the selection back as a parameter);
  * make the child **non-blocking** (`Open form window` + `DIALOG(form; data; *)`),
    with a `WINDOW LIST` singleton guard so repeated clicks do not create
    duplicates. It closes itself on `ACCEPT` / `CANCEL` run from its own form
    code, with no `CLOSE WINDOW` (`skills/4dlang/references/pitfalls.md`,
    `CANCEL DIALOG` row).
* Use a modal only when the caller must wait for a result. A help/reference
  window, or a non-blocking inspector, does not need one.
* A refresh button must only reload `Form` / data sources. It must never open
  a dialog -- a stray modal here is easily mistaken for the refresh itself
  hanging or opening behind the form.

### Resizable list forms

For a list-based form, fix the width and let the height vary when the columns
already fill the width:

```json
"windowSizingX": "fixed",
"windowSizingY": "variable",
"windowMinWidth": 1360,
"windowMinHeight": 680,
"windowMaxWidth": 1360,
"windowMaxHeight": 32767,
"rightMargin": 0,
"bottomMargin": 0
```

* Give the list box `"sizingY": "grow"` and give footer lines, status labels and
  bottom buttons `"sizingY": "move"` (and `"sizingX": "grow"` only for
  full-width rules). Objects anchored at the top keep their size.
* Compute the initial list height as `formHeight - listTop - footerHeight`;
  reserve the footer's height in `windowMinHeight`. At the minimum size every
  bottom object must still end above `windowMinHeight - bottomMargin`.
* Keep the default content height inside the usable work area. On a
  1512x982 display the visible frame is about 948px, so a 720px content form
  plus a 28px title bar fits; 860px does not. `Screen height` is not the work
  area (headless 21.2 LTS returned 993 for that display), so do not size
  solely from it.
* Verify by resizing the real window (Accessibility `set size`) to the minimum
  and to a taller size and checking that no button/footer overlaps the list.
  A form canvas capture keeps the old size and will not show this bug.

## Route Table

For object references, open only the file for the object(s) the task touches.
Follow the cross-skill routes when the task also involves code or runtime work.

| Task involves | Open |
|---|---|
| Form structure: pages, events, window sizing, entry order, form class, data sources, fonts, icons | `references/form-concepts.md` |
| Form method or object method: file placement, bindings and events | [Starting Skeleton](#starting-skeleton), [The form method](#the-form-method), and [Definition of Done](#definition-of-done); for project method attributes use [4dmethods](../4dmethods/SKILL.md) |
| 4D syntax or API used by a form or object method | [4dlang](../4dlang/SKILL.md); then validate changed code with [4dlsp](../4dlsp/SKILL.md) |
| Execute or test form behavior, compile, or capture in 4D | [4dcli task router](../4dcli/SKILL.md#task-router); schema and syntax checks alone do not prove event dispatch |
| Stylesheets, `class`, dark mode, Liquid Glass / Fluent UI, button heights | `skills/4dcss/SKILL.md` |
| Button | `references/objects/button.md` |
| Checkbox / three-state | `references/objects/checkbox.md` |
| Radio button / radioGroup | `references/objects/radio-button.md` |
| Button grid | `references/objects/button-grid.md` |
| Picture button (animated / frame-based) | `references/objects/picture-button.md` |
| Splitter | `references/objects/splitter.md` |
| Ruler | `references/objects/ruler.md` |
| Stepper | `references/objects/stepper.md` |
| Progress indicator / thermometer | `references/objects/progress-indicator.md` |
| Spinner | `references/objects/spinner.md` |
| Rectangle shape | `references/objects/rectangle.md` |
| Line shape | `references/objects/line.md` |
| Oval shape | `references/objects/oval.md` |
| Static picture | `references/objects/picture.md` |
| Dropdown list | `references/objects/dropdown.md` |
| Combo box | `references/objects/combo.md` |
| Picture pop-up menu | `references/objects/picture-popup.md` |
| Tab control | `references/objects/tab.md` |
| Group box | `references/objects/group-box.md` |
| Input / field / text entry | `references/objects/input.md` |
| Static text / label / rotation / dynamic reference | `references/objects/text.md` |
| Hierarchical list / tree / ListRef / choice list | `references/objects/list.md` |
| Picture input: interactive SVG, mouse tracking, clickable map, drawing tool | `references/objects/picture-input.md` |
| List box: columns, footers, `truncateMode`, `resizingMode`, `rowHeight`, selection binding | `references/objects/listbox.md` |
| Subform container: `Form` inside a subform, parent ↔ subform calls, subform pages | `references/objects/subform.md` |
| Web area: `WA OPEN URL` (protocol prefix, silent HFS failure), `$4d` bridge (embedded engine, async), URL form events that may not fire, `WA Evaluate JavaScript` vs `WA EXECUTE JAVASCRIPT FUNCTION` | `references/objects/webArea.md` |
| Long operations without freezing the form: `SET TIMER`, `CALL FORM`, async callbacks, status lines fed by callbacks | `references/async-ui.md` |
| Positioning, sizing, aligning, spacing objects; rendered vs declared size; overlap checks | `references/layout.md` (+ `scripts/form_layout_calc.py`) |
| Official doc page for an object type, property group or event | `references/docs-index.md` |
| Fake buttons (hidden button over a rectangle and a label) to real buttons | `references/objects/button.md` (+ `scripts/fake_buttons.py`) |
| SVG rendering engine: supported elements, filters, `SVG SET ATTRIBUTE` | `references/objects/svg-rendering.md` |
| Resolving a property name: JSON key, CSS name, getter/setter command | `references/property-reference.md` |
| Quick visual assessment with `fourdform`, or a second opinion using `FORM SCREENSHOT` or printing | `references/screenshot-rendering.md` |

If a task spans several objects, open the files for exactly those objects.
Do not open unrelated files "just in case".

Each reference file carries `object`, `json_type`, `keywords`, and
`summary` front matter. Skim that to confirm relevance; it is not a
substitute for reading the body of the file you selected.

## Definition of Done

A form task is complete when all three hold. Report each explicitly.

1. **Schema validation passes** for every `.4DForm` written or modified:

   ```sh
   tools/4dform/boon schemas/4dform/formsSchema.json <form.4DForm>
   ```

2. **`.4dm` validation reports no errors** for every form method and
   object method written or modified (exit code `0`):

   ```sh
   tools/4dlsp/tool4d-lsp-stdio validate --workspace Project/ <each .4dm>
   ```

3. **Every `ObjectMethods/*.4dm` is referenced by a `"method"` property**
   in the form JSON, and the object also declares the `"events"` it needs.

Run step 3 with the bundled script (stdlib only, exit code `1` on a problem):

```sh
python3 skills/4dform/scripts/check_object_methods.py Project/Sources/Forms
```

It reports every `ObjectMethods/*.4dm` that no object references, every
`"method"` that points to a missing file, and every object method whose
object has no `"events"`. An orphaned object method produces no error at
all -- it is simply never called, so the form appears to load correctly and
does nothing. Neither schema validation, `validate`/`check-syntax`, nor a
headless self-test that calls the form's class directly can see it (observed:
a form whose buttons all did nothing while every headless check passed).
Only a GUI click or this check does.

4. **The documented per-object rules were re-checked mechanically**, not
   from memory:

```sh
python3 skills/4dform/scripts/check_documented_rules.py Project/Sources/Forms
```

Every rule this script checks is written in the object references -- and
every one of them was still violated in a real port (an entity-selection
list box without `listboxType` that rendered empty, single-line inputs
without `multiline:"no"`, `flat` + `borderStyle:"none"` buttons that
painted a white pill, `defaultButton` stealing the Return key in a
data-entry form). Reading a rule once while authoring does not survive
contact with a hundred-object form; the check has to run at done-time.
When a new trap is measured, add it to the object reference AND to this
script.

**A fifth gate catches the recurring silent layout/property mistakes** --
the ones whose rules are already documented but that keep being re-authored
anyway because nothing fails at write time. `form_audit.py` reads the form
JSON only (stdlib, exit `1` on a finding) and reports:

* single-line inputs without an explicit `"multiline": "no"` (the
  `"automatic"` default accepts Return and wraps -- `objects/input.md`);
* inputs with no `"fill"` sitting on a filled rectangle (an input with no
  fill paints white: white-on-white on a dark banner --
  `property-reference.md`, "Background Color");
* list box column `width`/`minWidth` sums that leave no room for the
  vertical scroll bar (permanent horizontal scroll bar -- `objects/listbox.md`);
* picture-typed list box columns without `"pictureFormat"` (the default
  display truncates -- `objects/listbox.md`);
* forms without an associated `"menuBar"` while the project's `menus.json`
  defines bars (`4dproject/references/menus.md`). `menus.json` comes from
  `--project DIR`, or else from the `Sources` folder above each form; when
  neither has one the check is skipped and a `NOTE:` line says so.

```sh
python3 skills/4dform/scripts/form_audit.py Project/Sources/Forms/*/form.4DForm \
  --project .
```

Object overlap is *not* duplicated here: run `form_layout_calc.py`
(`references/layout.md`) for that -- it exits non-zero on visual overlaps,
which is how a button row cutting across a list box is caught without a GUI.

**A sixth check is cheap and worth adding when 4D is available:** have a
`tool4d` startup method call `FORM LOAD(<form name>; *)` inside `Try`. It
loads the definition with no window, and an unknown name raises
`[81] The form was not found`, so a green run proves that the compiler and
4D accepted this form -- something schema validation cannot show. Listing the
loaded objects is covered in "Headless Layout Check" below: only the
current-form call `FORM GET OBJECTS($names; $vars)` was observed to work
headlessly. The name-taking variant (`FORM GET OBJECTS($pointers; <name>; "")`)
and `FORM Convert to dynamic` fail with `[59]` argument errors (see
`skills/4dcli/SKILL.md`), so per-object property introspection still needs a
GUI run.

The two validators are not interchangeable. Schema validation gates the
artifact; `.4dm` validation gates the code. Both must pass and neither is
sufficient alone. `jq empty` is not schema validation and does not count
toward any of the three.

### What the done-gate cannot catch

Schema validation does **not** reject a misspelled or invented property
name. The schema deliberately does not set `additionalProperties: false`,
because the Modification rules require preserving properties that are not
understood. The practical consequence is that `"lefft": 5` on a button
validates clean and the property is simply ignored at runtime -- the
object silently renders at the wrong position with no error anywhere.

This is the one failure class the done-gate misses, and inventing a
plausible-looking property name is exactly the mistake to expect. Treat
`references/property-reference.md` as the authority on whether a property
name is real. If you cannot find a property there or in the object's
reference file, you are inventing it -- do not write it. A real-world
example: `"fontColor"` on a text object sounds right, validates clean
against the schema, and is silently ignored -- the text colour property
is `stroke` (Font/Line Color), which is also what the Form Editor
writes. Another: `"droppable": true` validates clean and does nothing; the
drop property's JSON name is `dropping` (`"none"` by default, `"custom"`,
`"automatic"`; [Droppable](https://developer.4d.com/docs/FormObjects/propertiesAction#droppable)).

Do not add `additionalProperties: false` to the schema to close this gap.
`AGENTS.md` forbids modifying a schema to change what passes, and the
permissiveness here is intentional.

## Schema

The 4D Form schema is:

```
schemas/4dform/formsSchema.json
```

The path is relative to the skillset root (the folder holding `AGENTS.md`),
not to this skill: `.agents/schemas/4dform/formsSchema.json` in a consumer
repository, `4d-skills/schemas/4dform/formsSchema.json` in the
source checkout.

Use this schema when validating a `.4DForm` file.

Do not modify the schema to make an invalid Form pass validation.

## Validation

When validating a `.4DForm`:

1. Confirm that the file is valid JSON.

2. Validate the file against:

   ```
   schemas/4dform/formsSchema.json
   ```

3. Report any validation errors with their location and relevant property
   information when available.

A successful JSON parse alone must not be reported as successful 4D Form
validation.

Use `boon` for JSON Schema validation, via its provisioned path (see Tool
Dependencies below):

```
tools/4dform/boon schemas/4dform/formsSchema.json <file>
```

Do not assume that `jq` alone performs JSON Schema validation.

`boon` reports a mismatch for every `oneOf` branch of a failing object, so
one real error can print many lines. Filter on the instance path to find
it. Before calling an error a defect, validate the unmodified form too: if
4D itself wrote the failing value, suspect a schema gap and fix the schema
with evidence from the 4D docs (`borderStyle: "custom"` was such a gap).

## Modification

When modifying a `.4DForm`:

* Preserve the existing JSON structure.
* Make the smallest necessary change.
* Preserve properties that are not directly involved in the requested change.
* Do not remove unknown properties merely because they are not understood.
* Do not arbitrarily reorder properties.
* Avoid unrelated formatting changes.
* Do not introduce properties based solely on assumptions about 4D.

For scripted edits, Python round-trips a `.4DForm` byte-identically
(verified on 4D 21 R5 forms): `json.load`, then write
`json.dumps(obj, indent="\t", ensure_ascii=False)` and add a trailing
newline only if the original had one. Some 4D-written forms start with a
UTF-8 BOM: read with `utf-8-sig` and write the BOM back if it was there. Diff an unmodified round-trip first;
any change there is the script's, not yours.

After modification, validate the resulting file against the 4D Form schema.

Review the resulting diff for unintended changes.

## Generic JSON Tools

Generic JSON tools may be used for inspection and syntax validation.

For example:

```
jq empty <file>
```

However, generic JSON validation does not replace 4D Form schema validation.

## Schema Errors

If a Form fails schema validation, determine whether:

* the file is malformed;
* the property/value does not satisfy the schema;
* the wrong version of the schema is being used; or
* the schema does not describe the artifact correctly.

Do not "fix" validation failures by weakening or modifying the schema.

## Tool Dependencies

This skill requires `boon` for JSON Schema validation, and `fourdform`
only when a standalone PNG preview is requested. Do not provision the
renderer for validation-only tasks.

Prefer `tools/4dform/boon` over any system-installed boon. Before validating,
check whether it has been provisioned:

```sh
test -x tools/4dform/boon
```

If `tools/4dform/boon` does not exist, follow the download procedure in
`skills/4dtools/SKILL.md` to provision it.

Use `tools/4dform/boon` (or `tools\4dform\boon.exe` on Windows) in all validation
commands (as in "Validation" above) -- do not use a bare `boon`.

Do not duplicate tool installation logic in this skill.

## Visual Assessment: Quick Preview First

For a quick visual assessment of layout, spacing, labels, or appearance
on macOS or Windows, start with `tools/4dform/fourdform` or
`tools\4dform\fourdform.exe`, respectively. It previews a `.4DForm`
without opening 4D or installing a startup method. Provision
it through `skills/4dtools/SKILL.md` if missing. Read
`references/screenshot-rendering.md` for preview limitations and the
distinction from actual 4D runtime captures.
Do not launch 4D/tool4d for every initial assessment. If the user explicitly
needs runtime behavior or a 4D-produced capture, go directly to the
appropriate 4D/tool4d workflow below instead.

```sh
tools/4dform/fourdform --help
tools/4dform/fourdform --version
tools/4dform/fourdform Project/Sources/Forms/Login/form.4DForm \
  --output Login.png \
  --theme classic-light \
  --page 1 \
  --scale 2 \
  --max-dimension 4096 \
  --language en
```

On Windows (PowerShell), with the packaged companion DLLs and WebView2
license notice beside the executable and the Evergreen Microsoft Edge
WebView2 Runtime installed:

```powershell
& tools\4dform\fourdform.exe --help
& tools\4dform\fourdform.exe --version
& tools\4dform\fourdform.exe Project/Sources/Forms/Login/form.4DForm `
  --output Login.png `
  --theme fluent-light `
  --page 1 `
  --scale 2 `
  --max-dimension 4096 `
  --language en
```

The positional input is a `.4DForm` **file path**, not a form name or a
`.4DProject` path. `--output` names the actual PNG file.

| Host | Accepted `--theme` values | Default without `--theme` |
|---|---|---|
| macOS | `classic-light`, `classic-dark`, `liquid-glass-light`, `liquid-glass-dark` | `classic-dark` if the form's `colorScheme` forces dark, otherwise `classic-light` |
| Windows | `classic`, `fluent-light`, `fluent-dark` | `fluent-dark` if the form forces dark; otherwise `fluent-light` if `fluentUI` is set, otherwise `classic` |

Cross-platform themes are rejected with exit code **2**. There are no
theme aliases or Windows previews on macOS: do not map `classic` to
`classic-light`, or try Fluent themes on a Mac.
Use `--page N`, `--scale NUMBER`,
`--max-dimension NUMBER`, and `--language TAG` as needed. Check the
installed CLI's `--help` for defaults and numeric limits rather than
guessing them.

Respect a forced form color scheme: an explicitly incompatible theme is
an error, not a request to silently override the form.

After a successful exit, check that the requested file exists and is
recognized as PNG (for example, `file Login.png` on macOS, or a PNG-aware
image reader on Windows), then inspect the image. An HTML file or an
unverified filename is not a PNG result.
Rendering produces a static reference preview, not a native screenshot,
schema validation, or evidence that form methods executed in real 4D.
Windows tab controls and group boxes are approximate, and popups display
the object name rather than runtime values. Neither a plausible preview
nor a second-opinion capture replaces the done-gate.

The standalone CLI supports macOS 12+ and Windows 10+, arm64/x64; Linux
is unavailable. Do not download a different platform's binary or
silently substitute HTML for PNG. See `skills/4dtools/SKILL.md` for
platform prerequisites, release availability, and verified installation.

### Second Opinion with 4D/tool4d

Use a 4D-produced capture when the quick preview is ambiguous, an object
or property is unsupported, the result seems inconsistent with the form
source, or the user asks for a second opinion. Also use this route when
the standalone CLI is unavailable on the current platform. Report any
preview error or limitation before switching engines; do not silently
hide a failure or present the fallback as a `fourdform` result.

Choose the capture that answers the actual question, following
`skills/4dcli/SKILL.md` for version checks, startup-method installation,
invocation, and output verification:

| Question | Capture |
|---|---|
| How does 4D draw the Form Editor's static template? | `tool4d` with `project_form_to_image`, using `FORM SCREENSHOT`; no form methods or CSS stylesheets |
| How does the form print with stylesheets applied? | `tool4d` with `print_form_to_file`; PDF, not a screen screenshot |
| How does the form look after `On Load` or runtime bindings? | Full `4D`, without `--headless`, with the `dialog_screenshot` chain (`DIALOG` + `CALL FORM` + `FORM SCREENSHOT`) |

Inspect the second capture and compare the relevant objects, page,
language, and appearance with the first preview. Explain discrepancies
in terms of each renderer's scope rather than assuming either image is
proof of all runtime behavior. If the required 4D engine is unavailable,
report that the second opinion could not be obtained.

### Headless Layout Check (no window)

When no capture is possible -- `FORM SCREENSHOT` needs 4D 21 R3 or later, or
the host is `tool4d` in CI -- a `--startup-method` run can still prove that
the `.4DForm` JSON and its object tree are loadable, and that the objects a
form method dispatches on still exist. `FORM LOAD` parses the form and builds
its objects; `FORM GET OBJECTS` then lists them:

```4d
// run from a --startup-method method, with a local error handler installed
ON ERR CALL("FormLoadError"; ek local)   // records Last errors into a Text var
FORM LOAD("Order")
FORM GET OBJECTS($names; $vars)           // no form-name parameter; $vars: ARRAY POINTER
// ... assert on $names: every object the form method branches on
FORM UNLOAD                               // no parameter either
ON ERR CALL(""; ek local)
```

The second array is the objects' **variables** and must be an
`ARRAY POINTER`: an `ARRAY LONGINT` named `$types` runs interpreted and
passes the LSP, but `Compile project` rejects it (`Retyping the array
$TYPES from array of type Long integer to variable of type Pointer`,
21.2 LTS 100695 and 21.2 100711).

Two traps, observed on 21.2 LTS (21.100694):

* `FORM GET OBJECTS($names; $vars; "Order")` does not exist -- the compiler
  rejects the third argument with `Impossible to cast Text to Integer.`
  Load the form first, then read the current form's objects.
* `FORM LOAD` does **not** run the `On Load` method. It validates structure and
  object names only; call the form's binding entry point directly (keep the
  binding in a class method that takes a plain object) if its behaviour must be
  covered headlessly.

`$names` also contains the page and canvas objects, so compare a required-name
list against it rather than expecting an object count to match the form file.

### Headless runtime render (no window, real data)

`FORM LOAD($name; $data)` + the project method the form's On Load runs +
`FORM SCREENSHOT($pict)` renders a form **with live values** under tool4d:
inputs, dropdowns and texts show the data the real loader computed. It is
not a GUI capture -- button captions and list-box rows come out blank in
this render on 21.2 LTS (100695), while the static template
(`FORM SCREENSHOT($name; $pict; 1)`) draws both -- but it runs the
production form logic against seeded data with no window and no dialog.
One runtime capture found two defects not caught by the other gates: a
right-aligned count line wider
than its field (its first characters clipped), and a computed list-box
column raising `[54]` per row (the `never_null` trap in
`skills/4dcatalog/SKILL.md`). To make it systematic, give every form an
On Load that is a single project-method call and map form name → loader
in one method, so the render harness runs exactly the same code:

```4d
FORM LOAD($name; $data)
EXECUTE METHOD(App_formLoader($name))   // e.g. "Charges_load"
FORM SCREENSHOT($pict)
WRITE PICTURE FILE($path; $pict; ".png")
FORM UNLOAD
```

Gate the run on runtime errors (an `ON ERR CALL` handler that prints to
stderr) as well as on the pictures.

### Post-capture sanity check (catches "renders empty with no error")

A capture alone does not prove the data is on screen. Some binding mistakes
render a *plausible-looking but empty* form with **no error anywhere** —
the canonical case is a list box without `"listboxType": "collection"`:
schema validation passes, `FORM GET OBJECTS` finds the object, `On Load`
assigns the entity selection, and the list still draws only headers and
grid lines. Measure **ink density** (share of dark pixels) inside the
object's area on the flattened screenshot and compare against an empty
control region; a populated list has clearly more ink than the margin.
This catches the class of defects that every other gate — schema
validation, object-name checks, headless data tests — passes, and it works
even when the agent cannot view images (stdlib Python over the PNG is
enough). Flatten first: `FORM SCREENSHOT` PNGs carry alpha, and the raw
RGB channels under semi-transparent areas are not the rendered colors.
Also pin `"colorScheme": "light"` on the form when the host may run in
macOS Dark mode, or every capture silently renders dark (21.2 LTS 100695).

### Verifying button wiring without a real click

`POST CLICK` / `POST EVENT` look like the way to test that a button's
object method fires, but on a host where 4D is not the frontmost
application they are a blind spot: clicks posted at the button's
window-relative *and* screen-relative coordinates (geometry confirmed via
`GET WINDOW RECT` / `Frontmost window`) produced **no form event at all**
— the form method logged only `On Load` — while the same run's `WINDOW
LIST` updates proved the event loop was alive (measured on 21.2 LTS
100695, macOS). Verify the click path in two layers instead:

1. *Wiring*: a static JSON check that every button's `"method"` file
   exists and `"events"` contains `"onClick"`.
2. *Behaviour*: execute the object method's **exact statement** from the
   form context — open the form like the start method does, then `CALL
   FORM($win; Formula(ProbeStep))` where `ProbeStep` runs the same
   `OpenForm(...)`/`DIALOG` call the button would — and assert the
   expected window title appears in `WINDOW LIST`. This reproduces the
   form-context failure modes (e.g. error -9909 from an async `DIALOG`
   without a pre-opened window, `skills/4dstartup/SKILL.md`) that a
   project-method-level test cannot see.

Dismissing a dialog programmatically inside such a probe is its own trap
(measured on 21.2 LTS 100695): `SET TIMER` + an `On Timer` branch in the
form method never fires while the process is blocked inside the
`DIALOG`, and a probe process started with `--startup-method` cannot
leave single-process mode at all — `New process` hangs the *caller* at
any stack size (0 and 1 MB both measured; the child never starts), and
`CALL WORKER(1; …)` stalls too, because the startup-method process **is**
process 1, so the call posts a message to the caller's own process.
Keep probe runs single-process and
step through forms with `CALL FORM`; assert what the `On Load` log
shows (window rect, data state) and end the run by killing the process
rather than trying to dismiss the dialog programmatically.

### Captures show the form canvas, never the hosting window

`FORM SCREENSHOT` captures the form's canvas (objects + margins). A
hosting window that is *smaller* than the canvas clips the form — the
user sees buttons cut by the window edge — while every capture still
looks complete, because the capture never contains the window. The
application (splash) window that a bare blocking `DIALOG` falls back to
when the code opens no window of its own -- there is no default dialog
window, and the form takes whatever size that window has at the time
(`skills/4dstartup/SKILL.md`) was invisible to an entire capture pass
for exactly this reason. Verify window geometry separately: log
`GET WINDOW RECT` from the form method (`Current form window`) and
compare against the expected canvas (rightmost object + `rightMargin`,
bottommost + `bottomMargin`), and when a fix changes how forms are
*opened*, re-verify through the opening path the user actually
exercises, not through the capture chain's own `Open form window`.

A static geometry audit over the `.4DForm` JSON catches three further
defect classes that schema validation passes and that a full-window ink
check is too coarse to see (measured on 21.2 LTS 100695):

* a `text` label whose box overlaps an input on the same rows — harmless
  while the label is short, but a 7-glyph label such as メールアドレス
  (≈91px at 13px) paints straight into an input that starts 80px after
  the label origin; keep the label column narrower than the gap *and*
  wide enough for the longest label (glyph runs measured from the
  capture must end before the input's left edge);
* a list box whose columns sum wider than the box — the last column and
  its header are cut off with no error anywhere (headers render
  centered per column, so measure the header band against the column
  rect, not the box);
* `rightMargin` / `bottomMargin` are not padding inside a fixed canvas:
  the canvas is sized as rightmost-object + margin, so the margin value
  is exactly the gap between the extreme object and the window edge —
  20px reads as "touching the edge" for corner buttons; 32px reads as
  comfortable.

## Output

When reporting validation results, identify:

* the file;
* whether JSON syntax validation succeeded;
* whether schema validation succeeded;
* the relevant schema;
* each validation error, including its path/location when available.
