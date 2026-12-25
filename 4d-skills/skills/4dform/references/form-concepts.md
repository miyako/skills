---
object: "form"
json_type: null
keywords: ["form", "project form", "table form", "subform", "page", "windowTitle", "windowSizingX", "windowSizingY", "margins", "onLoad", "onUnload", "formClass", "file structure", "4DForm"]
summary: "Form-level concepts: project/table/subform types, file/directory structure, window & page properties, entry order, form-level events and the event cycle, font themes, icons, CSS, data sources, form classes, and object-method wiring."
---

# 4D Form Concepts

## What is a Form

A Form is the basic unit of user interface definition in 4D. Forms are defined in JSON (file extension `.4DForm`).

- **Project form**: not associated with any data table.
- **Table form**: associated with a specific data table.
- **Subform**: a form embedded in another form (like an iframe in HTML). Subforms create a local coordinate system within their container. Subforms can themselves contain subforms.

Reference: https://developer.4d.com/docs/FormEditor/forms

JSON schema: https://developer.4d.com/docs/FormEditor/jsonReference


## File Structure

### Project Forms

```
Project/Sources/Forms/<FormName>/form.4DForm
```

Each form gets its own folder. The folder name **is** the form name. Naming is arbitrary but subject to filesystem constraints (unique within scope, no special characters).

### Table Forms

```
Project/Sources/TableForms/<TableNumber>/<FormName>/form.4DForm
```

Table forms are organized by **table number** (not table name). The table number is defined in `catalog.4DCatalog`.

### Methods

- **Form method**: `Forms/<FormName>/method.4dm`
- **Object methods**: `Forms/<FormName>/ObjectMethods/<ObjectName>.4dm`

### Example Directory Layout

Only the form-owned subtree is shown here. For the rest of the project
layout (`.4DProject`, `catalog.4DCatalog`, `menus.json`, `roles.json`,
`Methods/`, `.gitignore`), see `skills/4dproject/references/layout.md`.

```
Project/
  Sources/
    Forms/
      MyProjectForm/
        form.4DForm
        method.4dm
        ObjectMethods/
          Button.4dm
    TableForms/
      1/
        Input/
          form.4DForm
        Output/
          form.4DForm
    styleSheets.css
    styleSheets_mac.css
    styleSheets_windows.css
```

## Minimal Form JSON

The recommended new-form skeleton includes:

- `$4d` metadata (`version`, `kind`)
- Window sizing properties
- The events needed by the form and its methods (typically `onLoad`)
- A `destination` value
- A `pages` array with at least 2 entries (page 0 and page 1)

The JSON to start from is the "Starting Skeleton" in
`skills/4dform/SKILL.md`.

### Key Properties

| Property | Description |
|----------|-------------|
| `$4d` | Metadata: `version` and `kind` (always `"form"`) |
| `windowSizingX/Y` | `"fixed"` or `"variable"` |
| `windowMinWidth/Height` | Minimum window dimensions |
| `windowMaxWidth/Height` | Maximum window dimensions (32767 = effectively unlimited) |
| `rightMargin` / `bottomMargin` | In Automatic Size or an object-anchored form, these values are added to the right and bottom edges of the form. See 4D's [Form Size documentation](https://developer.4d.com/docs/FormEditor/formSize) for how sizing mode, object bounds, and margins interact. |
| `width` / `height` | Set the form size when its size-based setting is **Set Size**. In Automatic Size or object-anchored sizing, use the relevant objects and margins instead. Reference: [Form Size](https://developer.4d.com/docs/FormEditor/formSize). |
| `destination` | `"detailScreen"`, `"listScreen"`, `"detailPrinter"`, `"listPrinter"` |
| `geometryStamp` | Incremented by the form editor on each save |
| `method` | Path to the form method (e.g., `"method.4dm"`). **Required** to actually bind it -- creating a `method.4dm` file at the conventional path and declaring the top-level `events` array (`onLoad`/`onUnload`) is not enough; without this explicit property the file is never invoked, `On Load`/`On Unload` never fire, and any initialization code inside it is silently dead |

### Destination

- **`detailScreen`**: a detail form for screen display (used for both project forms and table input forms).
- **`listScreen`**: a list form for screen display (used for table output forms). Includes markers (`markerHeader`, `markerBody`) to define header/body row heights.
- **`detailPrinter`** / **`listPrinter`**: printer forms (table input/output forms used for printing). `"print"` is not a valid `destination` value (schema error).
- **`colorScheme`**: `"light"` or `"dark"` pins the form; the default follows the OS. Hardcoded light colours can clash with dark-mode controls. Choose an appearance appropriate to the design; do not change an existing form solely to standardize a capture.

### Markers (print areas)

For printer forms, read [printer form markers and printable bounds](printing.md). Missing markers can produce blank pages without an error.

## Pages

The `pages` array defines logical rendering layers.

- **Index 0 = Page 0**: objects here are **always visible** regardless of which page is displayed.
- **Index 1+ = Pages 1, 2, ...**: only the active page's objects are rendered.

An object-valued page contains an `objects` map (keyed by object name) and
an optional `entryOrder` array. The bundled schema also permits `null` page
entries; the [4D form documentation](https://developer.4d.com/docs/FormEditor/forms)
shows `null` for an empty page 0. An isolated `FORM LOAD` on tool4d 21 R5
build 100233 loaded a synthetic form with `null` page 0 and found an object
on page 1; this did not exercise a GUI.

```json
"pages": [
  {
    "objects": { }
  },
  {
    "objects": {
      "Button": {
        "type": "button",
        "text": "Click Me",
        "top": 20,
        "left": 20,
        "width": 146,
        "height": 24
      }
    }
  }
]
```

## Entry Order (Tab/Focus Order)

Reference: https://developer.4d.com/docs/FormEditor/overview#data-entry-order

The **entry order** determines how Tab and Return keys cycle focus among objects. It is independent of the rendering/layering order (which is determined by JSON object declaration order within `"objects"`).

### Default Entry Order

If no explicit entry order is defined, the default order is based on the **z-order** (layering) of objects — i.e. the order they appear in the JSON `"objects"` map. Objects declared first (bottom of the stack) come first in the default entry order.

### JSON `entryOrder` Property

Each page can declare an `entryOrder` array to explicitly control which objects participate in the tab cycle and in what order:

```json
{
  "objects": {
    "Input": { ... },
    "Input1": { ... },
    "Input2": { ... },
    "Input3": { ... },
    "Input4": { ... }
  },
  "entryOrder": [
    "Input",
    "Input3"
  ]
}
```

**Key rules:**
- Only objects listed in `entryOrder` participate in the Tab/Return cycle
- Objects NOT listed are **excluded** from the keyboard navigation cycle — they can still be focused programmatically via `GOTO OBJECT` or by clicking, but Tab/Return will skip them
- The array order defines the cycle order
- Only focusable objects are valid entries (non-focusable objects are ignored)
- Page 0 objects and inherited form objects also participate in the entry order

### Runtime Commands

| Command | Purpose |
|---------|---------|
| `FORM SET ENTRY ORDER($names)` | Set entry order dynamically for current process |
| `FORM GET ENTRY ORDER($names)` | Get the defined entry order |
| `FORM GET ENTRY ORDER($names; *)` | Get the **actual** entry order (only valid/focusable objects) |
| `GOTO OBJECT(*; "objectName")` | Move focus to a specific object |
| `GOTO OBJECT(*; "")` | **Remove focus** from all objects (clear selection) |

Reference:
- https://developer.4d.com/docs/commands/form-set-entry-order
- https://developer.4d.com/docs/commands/form-get-entry-order
- https://developer.4d.com/docs/commands/goto-object

### Auto-Focus on Page Load

Auto-focus behavior differs between page 1 and subsequent pages:

- **Page 1** (initial form load): the first object in entry order (from page 0 or page 1) **automatically receives focus**.
- **Pages 2+** (page change): **no object receives focus by default**. You must call `GOTO OBJECT(*; "objectName")` explicitly if you want a specific object focused after a page switch.

To clear unwanted auto-focus on page 1, call `GOTO OBJECT(*; "")` in `On Load`.

### Tab Behavior from an Object Outside Entry Order

If the user clicks on an object that is **not** in the entry order (or has no entry order defined), pressing Tab or Shift+Tab will jump focus to the **first** object in the entry order. This is because the system has no "current position" in the order to advance from, so it starts from the beginning.

### Entry Order vs. Rendering Order

| Concept | Determined by | Purpose |
|---------|---------------|---------|
| **Rendering order** (z-order/layering) | Declaration order in JSON `"objects"` map | Visual stacking (back-to-front) |
| **Entry order** (tab order) | `"entryOrder"` array, or default z-order | Keyboard focus cycling (Tab/Return) |

These are fully independent. An object can be at the front visually (last in `"objects"`) but first in entry order, and vice versa.

### `FORM SET ENTRY ORDER` Notes

- Ignores the **Tabbable** object property — only **focusable** matters
- Does **not** set the first focused object — use `GOTO OBJECT` in On Load for that
- Entry order within a subform is defined in the subform itself (call the command from the subform context)
- Invalid objects (non-existent, non-focusable, wrong page) are silently ignored

## Form Events

Forms subscribe to events via the `events` array. Only subscribed events will trigger a form event cycle.

Reference: https://developer.4d.com/docs/Events/overview

### Special Events: `onLoad` and `onUnload`

These two events are special **gate events**:

- `onLoad`: fires before the form is loaded. Used for initialization.
- `onUnload`: fires before the form is destroyed from memory. Used for cleanup.

**Critical rule**: Individual form objects can subscribe to `onLoad` or `onUnload`, but these events are **only processed for objects if the form itself also subscribes to them**. If an object needs `onLoad`, the form must have `onLoad` in its `events` array.

All other events (e.g., `onClick`) can be enabled independently at the object level — they do not require the form to also subscribe, **for the object's own method**. The **form method** is different: it receives an object's `onClick` only if the form's own `events` array also lists `onClick`. A form whose method dispatches on `FORM Event.objectName` (instead of using object methods) must list every event its objects raise; otherwise buttons do nothing and no error is reported.

### The `FORM Event` Command

Use `FORM Event` (C1606) to get information about the current event. It returns an **object** with:

| Property | Type | Description |
|----------|------|-------------|
| `code` | integer | Numeric event ID (e.g., 4 = On Clicked) |
| `description` | text | Human-readable name (e.g., "On Clicked") |
| `objectName` | text | Name of the object that triggered the event. Absent when the event is triggered by the form itself. |

Additional context-specific properties may be included depending on the object type (e.g., `columnName` for list box header clicks).

Reference: https://developer.4d.com/docs/commands/form-event

**Note**: The older `Form event code` (C388) only returns the integer code. Always prefer `FORM Event` which is more informative.

**Type**: `FORM Event` returns a plain `Object` — do NOT type it as `cs.EventObject` or any `cs.*` class. There is no built-in event class in 4D's class system.

```4d
var $event : Object
$event:=FORM Event

Case of 
  : ($event.code=On Clicked)
    // $event.objectName contains the button name
    // $event.description is "On Clicked"
End case 
```

### Event Execution Order

When an event fires on an object:

1. **Object method** executes first
2. **Form method** executes second
3. **Standard action** executes last

This means code always runs before any built-in standard action, allowing you to conditionally modify or block the action.

### Event Cycle Architecture

The form event cycle is **atomic, sequential, and cooperative**:

- Form objects (spinners, barber shop progress, etc.) are visually updated between event cycles
- While a user holds a mouse button down on a clickable object (e.g., a button), the event cycle **waits** for the click to complete (mouse release). During this time:
  - Animations (spinner, barber shop) are **paused** — not frozen at the runtime level, but the event cycle cannot refresh the display
  - `On Timer` events cannot fire
  - Any data source updates made during an event handler are **deferred** — they do not invalidate and refresh the form immediately, only at the end of the event cycle
- This means a long-running `On Clicked` handler will freeze the form's visual updates until it completes

## Form Objects

Every form object has a `type` property and positioning via `top` and `left` (required).

### Common Properties (`objectCommon`)

| Property | Type | Description |
|----------|------|-------------|
| `top` | integer | **Required**. Y position |
| `left` | integer | **Required**. X position |
| `width` | integer | Object width |
| `height` | integer | Object height |
| `bottom` | integer | Bottom position |
| `right` | integer | Right position |
| `visibility` | enum | `"visible"`, `"hidden"`, `"selectedRows"`, `"unselectedRows"` |
| `sizingX` | enum | `"move"`, `"grow"`, `"fixed"` — horizontal resizing behavior |
| `sizingY` | enum | `"move"`, `"grow"`, `"fixed"` — vertical resizing behavior |
| `class` | string | CSS class name(s) for stylesheet selectors |

### Sizing on Non-Visible Pages

Regular objects on page 2+ receive resize events even when not visible, so they are in the correct position when the page is shown. **Subform containers (widgets)** on page 2+ are an exception — they are not instantiated until the page is shown, so they miss resize events and may appear misaligned after a window resize.

### Available Object Types

`text`, `input`, `button`, `checkbox`, `radio`, `dropdown`, `combo`, `groupBox`, `tab`, `line`, `rectangle`, `oval`, `picture`, `write`, `view`, `webArea`, `subform`, `listbox`, `plugin`, `splitter`, `progress`, `ruler`, `spinner`, `stepper`, `list`, `buttonGrid`, `pictureButton`, `picturePopup`

## Font Themes (Automatic Font)

Reference: https://developer.4d.com/docs/FormObjects/propertiesText#font-theme

Font themes (called "style sheets" in legacy documentation -- not to be confused with CSS) control the default font properties of form objects.

When no `fontFamily`, `fontSize`, or `fontTheme` is explicitly set, the default theme is `"normal"` (internal name `__automatic__`).

| Theme | Internal Name | Description |
|-------|---------------|-------------|
| `normal` | `__automatic__` | System default font. Adapts size to object height. |
| `main` | `__system__` | System main font (sizes per platform: `objects/text.md` "Font Theme"). |
| `additional` | `__systemMini__` | Smaller system font. |

The `"normal"` theme has a special behavior: **the system automatically reduces the font size** when the object height is too small for the normal font size. This is decided by the OS and applies to native controls like buttons, checkboxes, and radio buttons.

### Best Practice

For native controls (buttons, checkboxes, radio buttons), use the default `"normal"` theme without setting explicit font properties. This produces a professional, platform-native desktop appearance where the OS determines the appropriate font size for the object height.

### Height and Size Variants

Native controls (regular/flat styles) have system-defined size variants based on `height`:
- The height selects from discrete size variants (not smooth scaling)
- Both the control shape (bullseye, checkbox square, button capsule) and the font size adapt together
- Available variants are OS-dependent (may differ between macOS and Windows)

Reference: https://developer.4d.com/docs/commands/get-style-sheet-info

## Icons and Pictures for Form Objects

For icon paths, styles, states, resolution, dark variants and CSS switching, read [form icons](form-icons.md).

### Pin the Form's Color Scheme

The form-level `"colorScheme"` property (`"light"` or `"dark"`) decides which
appearance 4D uses to style the form's native widgets and default text colours.
When the property is absent, the form follows the **system** appearance. A form
that hardcodes light fills (`#FFFFFF`, `#F5F5F7`, a coloured header band) but
leaves `colorScheme` unset therefore breaks on a dark-mode desktop: buttons,
dropdowns and uncoloured text can render with dark-appearance defaults (white text,
dark control fills) on top of the hardcoded light fills — white text on a white
background, with no error anywhere.

4D 21.2 LTS honours the property: with `"colorScheme": "light"` the same form
renders dark-on-light under a dark system. Pinning can be appropriate for a
deliberately light-only design (verified by runtime captures and pixel
histograms of the header band: with the pin the band region contains no dark
text pixels). Preserve an existing design's intended appearance unless a
change is authorized.
Designs that want both appearances need per-theme colours instead — see
`skills/4dcss` (`prefers-color-scheme`, `automatic` values).

## CSS Stylesheets

Form objects can take their appearance from stylesheets via the `class`
property. Stylesheet files, 4D CSS syntax, specificity (ordinary form JSON
properties take precedence, with documented `!important` exceptions), dark
mode and the `form-theme` media queries
(Fluent UI, Liquid Glass) are owned by the `4dcss` skill
(`skills/4dcss/SKILL.md`).

## Filesystem Paths in Form Properties

Reference: https://developer.4d.com/docs/Concepts/paths#filesystem-pathnames

Picture and icon properties in a `.4DForm` (and in CSS `url()`) are written
as 4D **filesystem pathnames**. These are virtual, project-relative aliases
resolved at runtime, not real POSIX paths:

| Filesystem | Designates |
|-----------|-----------|
| `/DATA` | Current data folder |
| `/LOGS` | Logs folder (inside data) |
| `/PACKAGE` | Project root folder |
| `/PROJECT` | Project folder |
| `/RESOURCES` | Current project resources folder |
| `/SOURCES` | Project sources folder |

They provide OS-independent path aliases; traversal through an alias is
limited to its filesystem root. This does not sandbox the application:
other APIs or paths may access files outside that alias.

Form properties take the filesystem pathname directly, so `/RESOURCES/...`
is normally all a form needs. Converting one to a native OS path in 4D code
(`File()`, `4D.File.platformPath`, `Folder()`, and the legacy commands that
require platform paths) is language-level, not form-level: look the API up
via the `4dlang` skill rather than guessing it here.

## Data Sources

Interactive form objects can have an associated data source.

Reference: https://developer.4d.com/docs/FormObjects/propertiesDataSource

It is recommended to use **form local variables** (dynamic variables) rather than process variables, because the scope and lifecycle of a form local variable matches that of the form.

Reference: https://developer.4d.com/docs/FormObjects/propertiesObject#dynamic-variables

Use `OBJECT Get pointer` for supported variable or field data sources; it
does not provide a pointer to every expression such as `Form.xxx`. For
expression-backed values, see the alternatives in
`references/objects/input-interaction.md`.

Reference: https://developer.4d.com/docs/commands/object-get-pointer

### Null-Safe Expressions

A `dataSource` expression is evaluated on every redraw. Reading a property
of a **Null** value raises a runtime error at display time (observed as
error -10716), whereas a property of
an undefined property just yields undefined. Typical trap:
`"dataSource": "Form.current.employer.name"` while nothing is selected or
the relation is empty. Bind to a form-class getter that guards Null instead
of writing a long path inline:

```4d
Function get employerName() : Text
	If (This.current=Null) || (This.current.employer=Null)
		return ""
	End if
	return This.current.employer.name
```

```json
"dataSource": "Form.employerName"
```

The same Null rule applies to optional `Form.*` properties used as mode
flags: a property with no bound value reads as `Null`, not `""`, so
`If (Form.kind="")` misses the unset case. Write
`If ((Form.kind=Null) || (Form.kind=""))` (or give the property a real
default in the form class). Measured on 21.2 LTS (100695).

## Form Class

Since 4D 20 R8, you can associate a user class with a form. This enables:
- **Auto-instantiation** of the class when the form loads
- **Auto-completion** — `Form.` suggests class properties/functions in the code editor
- **Syntax checking** — errors caught in real-time in both code editor and property list expressions
- **Compilation** — the compiler validates form expressions against the class

Reference: https://developer.4d.com/docs/FormEditor/propertiesForm#form-class
Blog: https://blog.4d.com/empower-your-development-process-with-your-forms/

### Defining a Form Class

Create a user class in `Sources/Classes/<ClassName>.4dm`:

```4d
property count : Integer

Class constructor
  This.count:=0

Function onClicked() : cs.MyFormController
  This.count+=1
  return This
```

Reference: https://developer.4d.com/docs/Concepts/classes

### Approach 1: By `formClass` Property

Set `"formClass": "MyFormController"` in the form JSON. 4D automatically creates an instance when the form loads. The `Form` command returns the class instance.

```json
{
  "formClass": "MyFormController",
  "events": ["onLoad", "onClick"]
}
```

The object method can then call class functions:

```4d
Form.onClicked()
```

### Approach 2: By Code

Explicitly instantiate the class and pass it to `DIALOG`:

```4d
var $form : cs.MyFormController
$form:=cs.MyFormController.new()
var $window : Integer
$window:=Open form window("MyFirstProjectForm")
DIALOG("MyFirstProjectForm"; $form)
// After dialog closes, $form still holds accumulated state
ALERT("You clicked "+String($form.count)+" times!")
```

Reference: https://developer.4d.com/docs/commands/dialog

### Precedence Rules

- **Object passed to `DIALOG`** takes precedence over the `formClass` property
- **`formClass` only** (no object passed) → 4D auto-instantiates the class
- **Neither** → `Form` returns a generic empty object
- An **undefined** formData argument counts as not passed: the `formClass`
  is still instantiated
- In a **subform**, `Form` is the object bound to the subform container,
  not an instance of the subform's `formClass` --
  `references/objects/subform.md`
- **Each top-level form gets its own `Form` object.** A value assigned to
  `Form.x` while form A is current is invisible in form B, even in the same
  process: a label bound to `Form.x` that only form A assigns stays blank on
  form B with no error (verified 21.2 LTS). Forward shared state explicitly —
  `DIALOG("Child"; New object("role"; Form.role); *)` makes it readable as
  `Form.role` inside the child — or pass the caller's `Form` itself when the
  child should inherit and accumulate the parent's state.

### Opening the Window

`DIALOG` displays the form in the **last opened window**. Call
`Open form window(form; ...)` first: it sizes the window from the form's
`width` / `height` and `windowMinWidth` / `windowMaxWidth` (and height
equivalents). `DIALOG(form; data; *)` with no window opened raises error
-9909. Which window type to use and the non-blocking pattern are owned by
`skills/4dstartup/SKILL.md`.

With **another** window already open (a main form calling a modal child),
`DIALOG` may instead open a new window at 4D's default 600x478 size, titled
`アプリケーション`, and ignore the child form's dimensions. Always pair the
child `DIALOG` with its own `Open form window`; set the rectangle and title
explicitly when the task needs them, then close the owned window as appropriate.
Measured on 21.2 LTS (100695) on macOS. Stacking modals and
the `*` flag of `Open form window`: `../SKILL.md`, "One modal window at a
time".

### Lifecycle

- With `formClass`: the instance is scoped to the form's lifetime. It is created on load and destroyed on unload.
- With `DIALOG($form)`: **you** control the lifecycle. The instance exists before and after `DIALOG`, so you can read its state after the form closes. It is cleared when the last reference to it goes out of scope.

### Property Declarations and Compiler Warnings

When a form uses `formClass`, the compiler checks that all `Form.propertyName`
accesses correspond to declared properties. Undeclared properties generate
**"Undeclared property 'xxx' used"** warnings.

Fix by adding `property` declarations to the class:
```4d
property txt1 : Text
property pic1 : Picture
property count : Integer

Class constructor
  This.count:=0
```

Reference: https://developer.4d.com/docs/Concepts/classes#property

## Variable Declarations in Form Code

Declare every local variable with `var` in `method.4dm` and
`ObjectMethods/*.4dm`; an undeclared variable is a compilation error, not a
warning. This is `.4dm` code, not form JSON -- validate it with the `4dlsp`
skill (`skills/4dlsp/SKILL.md`) rather than relying on inspection, and look
up command and function signatures via `4dlang` (`skills/4dlang/SKILL.md`)
before writing the call.

## Object Method Wiring

An object method file in `ObjectMethods/<ObjectName>.4dm` is **not automatically
connected** to its form object. You must set the `"method"` property in the
form JSON:

```json
{
  "MyButton": {
    "type": "button",
    "method": "ObjectMethods/MyButton.4dm",
    "events": ["onClick"]
  }
}
```

Without the `"method"` property, the `.4dm` file is orphaned and never invoked.
Similarly, without `"events"`, the method won't receive any events even if wired.
A form missing `"events"` **renders perfectly** -- the button looks and
positions exactly like a wired one, `FORM SCREENSHOT` and `fourdform`
captures can look identical, and no error may be reported. Check the binding
and event configuration statically, then exercise the actual click when
authorized. Calling the handler path separately checks its behavior but does
not prove event dispatch. Generators that bind object methods must include
the `"events"` those methods need, not just `"method"`.

When editing a `.4DForm` with Python's `json` module, check the original
encoding, indentation, line endings and trailing-newline state and review the
resulting diff. `json.dump(data, fh, ensure_ascii=False, indent="\t")` can
match tab-indented files, but it does not guarantee byte-identical
round-tripping; default 2-space indentation can rewrite every line.

## Project Compatibility Version

The form is loaded by whichever 4D version opens the project, and that is
governed by `compatibilityVersion` in the `.4DProject` file. The encoding
and the tool4d compatibility rule are owned by the `4dproject` skill --
see `skills/4dproject/SKILL.md`.

## Rendering a Form for Verification

To render a form to PNG or PDF from the command line, and to know what the
static template actually shows per object type, see
`references/screenshot-rendering.md`. For the tool4d binary itself -- version
requirements, flags, startup methods, and the `DIALOG` + `CALL FORM` render
cycle -- see the `4dcli` skill (`skills/4dcli/SKILL.md`).

## Application Settings that Affect Forms

Application settings are stored in `Project/Sources/settings.4DSettings` (XML
format). Only the form-facing shortcuts are covered here; for the settings
file itself see `skills/4dsettings/SKILL.md`.

Reference: https://developer.4d.com/docs/settings/overview

**Important**: Default values are NOT explicitly stored in the file. Only non-default settings appear. For example, Enter to accept and Escape to cancel are defaults that work without any explicit configuration.

### Keyboard Shortcuts (Accept / Cancel)

The settings file can define application-wide keyboard shortcuts for form interaction:

```xml
<shortcuts>
  <accept_input_form alt="false" command="false" ctrl="false" key_code="19459" shift="false"/>
  <cancel_input_form alt="false" command="false" ctrl="false" key_code="13595" shift="false"/>
  <add_subform alt="false" command="false" ctrl="false" key_code="0" shift="false"/>
</shortcuts>
```

- **`accept_input_form`** (default: Enter) -- validates and accepts the current form
- **`cancel_input_form`** (default: Escape) -- cancels and dismisses the current form
- **`add_subform`** (default: none) -- adds a subrecord in a subform

These interact with form objects: when a focusable object (checkbox, input, etc.) has focus, pressing Return either advances to the next object in entry order, or triggers the **default button** if one exists. The default button is typically associated with the accept action.

**Selection-driven UI and list box events** (measured on 21.2 LTS (100695)):
`LISTBOX SELECT ROW` performs the selection "like a user click" but fires
**no event** — a probe list box subscribed to `onSelectionChange` and
`onClick` logged nothing when rows were selected programmatically. Two
consequences for buttons whose enabled state follows the list selection
(e.g. a PDF export button that needs a selected row):

1. For the observed binding-timing issue, subscribe to `onSelectionChange`
   and, if needed, `onClick`, and run the same idempotent enabled-state
   update in both branches (`(FORM Event.code=On Selection Change) | (FORM
   Event.code=On Clicked)`). Check the binding and event sequence on the
   target runtime; do not make a click perform non-idempotent work twice.
   Earlier guidance described `currentItemSource` as applied before the
   `On Clicked` object method; that timing is not established here as a
   general contract.
2. **Programmatic list reloads are event-silent too.** After
   `LoadXxx(...)` replaces the collection behind the list box, the selection
   resets without any event, so the buttons would stay enabled with a Null
   current item. Disable them at the end of the loader method (it runs in
   the form context, so `OBJECT SET ENABLED(*; "btn"; False)` reaches the
   form's objects).

Keep the `Null` guard inside the button method as a safety net either way.
Synthetic verification of the click path is awkward: System Events
`click at` did not deliver clicks to the 4D window in testing, so the
event-fires-on-user-click side rests on documented 4D behaviour plus the
On Clicked fallback.
