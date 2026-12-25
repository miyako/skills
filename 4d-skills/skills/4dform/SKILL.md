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

### PHASE: READ

Read the selected references as needed to do the task accurately. Revisit
them when a question, validation result, or lost context requires it.

The reading budget for a whole task is:

* `references/form-concepts.md` -- for form structure and concepts
* one file from `references/objects/` per object type in the task
* `references/objects/input-interaction.md` -- for input context menus,
  passwords, styled text, system pickers, or drag and drop; also for the
  pasteboard and drop-acceptance protocol used by other objects
* `references/printing.md` -- when working on printer forms
* `references/form-icons.md` -- when using icons or picture variants
* `references/visual-assessment.md` -- when previewing, capturing, or
  verifying form behavior or window geometry using its headless workflows
* `references/property-reference.md` -- only when resolving a specific
  property name you could not resolve from the object file
* `references/screenshot-rendering.md` -- only when rendering a capture
* `references/async-ui.md` -- only when the form runs long work (timers,
  workers, HTTP callbacks)
* `references/layout.md` -- only when setting or checking object geometry
* `references/docs-index.md` -- only when the object file and
  `references/property-reference.md` leave a question open

Select every reference required by the task, even if it needs more than
three. Do not follow unrelated references. If you lose context, re-enter
at PHASE: ROUTE and read the references the current work needs.

### PHASE: BUILD

Inspect the existing form and methods before writing. For a new form, use
the skeleton below; for an existing form, preserve its structure and make
the smallest necessary changes. Never overwrite a differing existing file
with the skeleton.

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

Avoid repetitive exploration that does not answer a task-specific question.
Return to the route table when stuck; read again or inspect the actual
project when needed. Do not start writing an artifact until its requirements
and existing state are understood.

## Starting Skeleton

For a new form, adapt this skeleton to
`Project/Sources/Forms/<FormName>/form.4DForm`, then add objects to
`pages[1].objects`. Do not replace an existing form with it.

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
| Form structure: pages, events, window sizing, entry order, form class, data sources, fonts | `references/form-concepts.md` |
| Icons, icon states, picture paths and appearance variants | `references/form-icons.md` |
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
| Input context menus, passwords, styled text, system pickers, drag and drop; pasteboard/drop protocol for other objects | `references/objects/input-interaction.md` |
| Static text / label / rotation / dynamic reference | `references/objects/text.md` |
| Hierarchical list / tree / ListRef / choice list | `references/objects/list.md` |
| Picture input: interactive SVG, mouse tracking, clickable map, drawing tool | `references/objects/picture-input.md` |
| List box: columns, footers, `truncateMode`, `resizingMode`, `rowHeight`, selection binding | `references/objects/listbox.md` |
| Subform container: `Form` inside a subform, parent ↔ subform calls, subform pages | `references/objects/subform.md` |
| Web area: `WA OPEN URL` (protocol prefix, silent HFS failure), `$4d` bridge (embedded engine, async), URL form events that may not fire, `WA Evaluate JavaScript` vs `WA EXECUTE JAVASCRIPT FUNCTION` | `references/objects/webArea.md` |
| Long operations without freezing the form: `SET TIMER`, `CALL FORM`, async callbacks, status lines fed by callbacks | `references/async-ui.md` |
| Positioning, sizing, aligning, spacing objects; rendered vs declared size; overlap checks | `references/layout.md` (+ `scripts/form_layout_calc.py`) |
| Official doc page for an object type, property group or event | `references/docs-index.md` |
| Printer-form markers, print events, plug-in areas and printable bounds | `references/printing.md` |
| Fake buttons (hidden button over a rectangle and a label) to real buttons | `references/objects/button.md` (+ `scripts/fake_buttons.py`) |
| SVG rendering engine: supported elements, filters, `SVG SET ATTRIBUTE` | `references/objects/svg-rendering.md` |
| Resolving a property name: JSON key, CSS name, getter/setter command | `references/property-reference.md` |
| Quick visual assessment, 4D/tool4d captures, headless form loading or runtime render, button probes, window geometry | `references/visual-assessment.md` and `references/screenshot-rendering.md` as applicable |

If a task spans several objects, open the files for exactly those objects.
Do not open unrelated files "just in case".

References generally carry `object`, `keywords`, and `summary` front
matter; many also include `json_type`. Skim the available metadata to
confirm relevance; it is not a substitute for reading the selected body.

## Definition of Done

A form task is complete when the five required checks below pass. Report
each explicitly; the sixth is an additional runtime check when available.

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
loaded objects is covered in [Headless Layout Check](references/visual-assessment.md#headless-layout-check-no-window): only the
current-form call `FORM GET OBJECTS($names; $vars)` was observed to work
headlessly. The name-taking variant (`FORM GET OBJECTS($pointers; <name>; "")`)
and `FORM Convert to dynamic` fail with `[59]` argument errors (see
`skills/4dcli/SKILL.md`), so per-object property introspection still needs a
GUI run.

The two validators are not interchangeable. Schema validation gates the
artifact; `.4dm` validation gates the code. Both must pass and neither is
sufficient alone. `jq empty` is not schema validation and does not replace
any of the five required checks.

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

For scripted edits, byte-identical round-tripping was observed on 4D 21 R5
forms using `json.load` and `json.dumps(obj, indent="\t", ensure_ascii=False)`,
preserving a trailing newline only if the original had one. This is not a
guarantee for other forms: whitespace, line endings, duplicate keys and
other details can change. Some 4D-written forms start with a UTF-8 BOM:
read with `utf-8-sig` and preserve the BOM if present. Compare an
unmodified round-trip with the original first; if it differs, do not
silently rewrite the file. Use a smaller edit that preserves unrelated
content, and review the resulting diff.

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

Do not weaken the schema just to make an invalid form pass. Correct a
verified schema gap separately using version-specific evidence and tests.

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

For visual assessment, captures, headless form loading, runtime rendering, button probes or window geometry verification, follow [visual assessment](references/visual-assessment.md). Use `fourdform` first for a quick static preview on macOS/Windows; go directly to 4D/tool4d when runtime behavior or a 4D-produced capture is requested. Static previews and captures do not replace the done-gate.

## Output

When reporting validation results, identify:

* the file;
* whether JSON syntax validation succeeded;
* whether schema validation succeeded;
* the relevant schema;
* each validation error, including its path/location when available.
