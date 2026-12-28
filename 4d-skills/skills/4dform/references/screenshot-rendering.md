---
object: "form"
json_type: null
keywords: ["FORM SCREENSHOT", "print form", "static template", "render", "PNG", "PDF", "CSS not applied", "preview", "verification"]
summary: "Standalone PNG previews with fourdform versus actual 4D runtime captures: the two capture commands, what the static template shows per object type, and which behaviors cannot be captured."
---

# Rendering a Form for Verification

A rendered preview or capture lets you see a `.4DForm` without opening the
IDE. It is a useful visual check, but does not replace schema, source or
runtime validation (see `skills/4dform/SKILL.md`). Use a capture to inspect
layout and styling, not prove correctness.

## Recommended Assessment Order

For a quick visual assessment on macOS or Windows, use `fourdform` first. Inspect
the PNG for the layout or appearance question at hand without starting
4D or installing capture methods. A clear static preview need not be
followed by a 4D capture automatically.

For a second opinion, an uncertain or unsupported preview, or a platform
where `fourdform` is unavailable, use the appropriate 4D/tool4d CLI
workflow in `skills/4dcli/SKILL.md`. Report a failed preview before
falling back, and identify which engine produced each result.

`project_form_to_image` uses `FORM SCREENSHOT` for the Form Editor's
static template, without executing form methods or applying CSS.
`print_form_to_file` supplies a CSS-aware printed PDF, not a screen
image -- but only if the form declares print-area markers
(`markerHeader`/`markerBody`); a printer form without markers prints
blank pages (see `printing.md`, "Markers"). For runtime data or
appearance after `On Load`, use full 4D
without `--headless` and the `dialog_screenshot` chain instead.
When the user explicitly requests one of these 4D-produced results,
skip the quick preview and use the requested capture directly.

Compare the relevant objects under matching page, language, and
appearance settings where supported. Explain renderer limitations and
differences; do not treat two agreeing images as validation of form code.
If the required engine is unavailable, state that the second opinion
is unavailable rather than manufacturing an equivalent result.

## Standalone PNG Preview -- No 4D Runtime

`fourdform` renders a `.4DForm` file to an actual PNG on macOS 12+ or
Windows 10+, arm64 or x64 (Linux is unavailable). Its parser and HTML
renderer reuse pinned `4d-ql` libraries, with platform-specific raster
adapters producing the image. The invocation, `--theme` values and
defaults, and the known Windows approximations are in
`skills/4dform/SKILL.md` ("Visual Assessment: Quick Preview First");
installation, source pin and platform prerequisites belong to
`skills/4dtools/SKILL.md`.

This is a static reference preview, not `FORM SCREENSHOT`, not a real
4D runtime capture or native screenshot, and not proof of pixel-identical
native controls.

The preview does not run the form, execute `.4dm` methods, evaluate runtime
data bindings, or verify every 4D stylesheet property. Report unsupported
features and rendering errors rather than presenting an approximation as
runtime evidence. Observed gaps: it shows built-in `:xliff:Common*` IDs
unresolved, and does not draw 21 R5 coloured buttons
(`borderStyle: "custom"`), so a start screen made of coloured tiles
previews empty. It shows data sources (`Form.name`), not values: use it for
layout, and `4dcli` runtime captures for content. It also draws SVG
toolbar icons as literal text and does not render the 21 R5 `padding*` /
`verticalAlign` text placement on inputs and text, so never use it as
evidence for a demo or polish change about those properties. Project `:xliff:` IDs do
resolve with `--language ja` (from `Resources/ja.lproj`), a quick check for
literals left in a form.

### SVG under tool4d

tool4d 21.2 LTS (100695) draws **no SVG** in `FORM SCREENSHOT`: a static
`picture` object and a button `icon` pointing at an `.svg` both render
blank -- no "Picture not found", just nothing -- and
`CONVERT PICTURE($svg; ".png")` writes a **0-byte** PNG without raising an
error. Ship icons that must be verified headlessly as PNG (with an `@2x`
variant) rather than SVG on 21.2 projects, or verify them in a GUI capture.

tool4d 21.3 LTS (100719, macOS) still does not rasterise SVG built in code,
by either route, with no error raised:

| Route (same valid 200x100 SVG) | tool4d: size / dimensions / PNG | `4D --headless` |
|---|---|---|
| `BLOB TO PICTURE(blob; pic; ".svg")` | 168 / 0x0 / 0 bytes | 168 / 200x100 / 701 bytes |
| `DOM Parse XML variable` + `SVG EXPORT TO PICTURE` | 16 / 0x0 / 0 bytes | 185 / 200x100 / 701 bytes |

`Picture size` is therefore **not** proof that anything was drawn: assert the
width from `PICTURE PROPERTIES`, or the size of the converted PNG. Code that
prints or exports SVG (charts in a `Print form` PDF, for instance) produces
blank areas under tool4d; run it with full 4D, `--headless` included.

These are version-specific runtime observations, not a 4D specification;
verify SVG behavior in the target runtime.

## Deterministic Output

With a pinned `fourdform` build and theme, three observed invocations of the
same `.4DForm` produced byte-identical PNGs; a preview committed a day earlier
also matched. This is not a guarantee for every platform or environment.
A committed preview can serve as a regression fixture, but investigate a
hash mismatch before updating it: form, renderer, theme, platform, fonts or
other environment inputs may differ. Pin and record relevant inputs, and
review the visual change rather than assuming its cause.

Use actual 4D runtime captures below when their behavior is needed. The
static-template observations in the following sections describe
`FORM SCREENSHOT`, not a universal promise about `fourdform`.

For the tool4d binary, its version requirements, and the runtime patterns
that drive these captures, see the `4dcli` skill
(`skills/4dcli/SKILL.md`).

## The Two Capture Commands

Use a new private output path and review any output before sharing.

### Screenshot -- `FORM SCREENSHOT`, no CSS applied

```bash
/Applications/4D\ 21\ R3/tool4d.app/Contents/MacOS/tool4d \
  --startup-method=project_form_to_image \
  --dataless \
  --project=<path>/example.4DProject \
  --user-param=<FormName>:<PageNumber>:<OutputPath.png>
```

### Print to PDF -- CSS applied

```bash
/Applications/4D\ 21\ R3/tool4d.app/Contents/MacOS/tool4d \
  --startup-method=print_form_to_file \
  --dataless \
  --project=<path>/example.4DProject \
  --user-param=<FormName>:<PageNumber>:<OutputPath.pdf>
```

`FORM SCREENSHOT` called with a form name renders the static template and
does **not** apply CSS stylesheets or the form theme. To verify anything
driven by a stylesheet, use the print-to-PDF output instead. After
`FORM LOAD`, `FORM SCREENSHOT($pict)` does resolve stylesheets: measured on
21 R5 (100233) in headless tool4d, `OBJECT GET COORDINATES` reported the
CSS height of a button styled under `@media (form-theme: liquid-glass)` and
`FORM theme` returned `"LiquidGlass"`. The off-screen picture still drew
the Liquid Glass button bodies **without their labels**, while a full-GUI
capture (`DIALOG` + `FORM SCREENSHOT` in the form context) showed every
label. In this observation the headless capture supported a stylesheet
geometry check, not a label-rendering claim; check Liquid Glass labels in a
full-GUI capture.

In one **dark appearance** capture, `FORM SCREENSHOT` returned a picture
with a real alpha channel and a form background only ~9 % opaque; opening
the raw PNG over white looked washed out and the header read as mid-grey.
Inspect the capture's alpha and composite over the colour you want to
present (`#1E1E1E` reproduces what the dark window actually looks like)
before committing a capture to a README
(`skills/4dcli/scripts/flatten_screenshot.py`). `FORM theme` is a getter;
the form's `colorScheme`, system appearance and runtime can affect the
result. Do not change an existing form solely for a capture. Compare runs
under the same documented appearance and say which appearance an image
came from.

Text inside an input whose border is `Border System Rounded` (set with
`OBJECT SET BORDER STYLE`) is not drawn by `FORM SCREENSHOT` (4D 21 R5).
For review or README images, capture the real window instead
(`skills/4dcli/references/shared-desktop.md`): it has an opaque background
and draws what the user sees. Keep `FORM SCREENSHOT` for layout checks.

`project_form_to_image` and `print_form_to_file` are helper project
methods, not built-in 4D commands. A project that does not define them
cannot be captured this way until they are installed -- the `4dcli` skill
ships their source, their `--user-param` contracts and the install
procedure, see `skills/4dcli/SKILL.md` ("Bundled Startup Methods").

## Static Template Behavior

`FORM SCREENSHOT` called with a form name
(`FORM SCREENSHOT(formName; formPict; pageNum)`) renders the Form Editor's
**static template** for that page, not a live running form. It never
executes `On Load` and never reflects any `Form.xxx` value, array content,
or field value assigned by form-object-method code.

This is the single most common source of false alarms: an object that
"shows the wrong text" in a screenshot is usually rendering correctly --
the static template is showing the data-source expression itself.

### Observed Static Template Output per Object Type

These are observations, not a guarantee of runtime equivalence; check the
target 4D version and the specific properties being assessed.

| Object type | Static template shows |
|-------------|----------------------|
| **Input** (all expression types, including picture/boolean) | Literal `dataSource` expression text (e.g. `Form.myText`) -- never the actual value/image |
| **Drop-down list** (object/array/choice-list/hierarchical) | Literal `dataSource` expression text -- never a resolved value or first list item |
| **Drop-down list** (`gotoPage`, no `dataSource`) | Object name in quotes (e.g. `"dropGotoPage"`) |
| **Combo box** (all kinds) | Literal `dataSource` expression text |
| **Tab control** (object/array/hierarchical) | Literal `dataSource` expression text (single tab) |
| **Tab control** (static `labels` list, no `dataSource`) | **Real tab strip with all configured labels** (the one exception -- content is fully known at design time) |
| **Picture pop-up menu** | **Frame 0** of the picture at the object's declared size -- never literal text |
| **Static picture** | Real image content |
| **Group box** | Group box styling as rendered by the static template |
| **Button / Checkbox / Radio** | Label and style as rendered by the static template |

### Inline Properties Observed in the Static Template

- Visual styling including `borderStyle`, `borderRadius`, `fill`, `stroke`,
  `fontFamily`, `fontSize`, `fontWeight`, `fontStyle`, `textDecoration`,
  `textAlign`
- Hex colors, named colors, and `"transparent"` all honored
- `%password` font shows the literal dataSource text (not masked characters
  -- masking is runtime-only)

### Properties Not Reflected in the Static Template

- `enterable: false` -- no visible difference from enterable
- `choiceList` on an input -- no pop-up affordance shown
- Runtime values, array contents, `Form.xxx` bindings -- always show the
  literal expression text
- `%password` character masking -- literal text shown instead

### Interactive-Only Behaviors

Some behaviors cannot be observed via `FORM SCREENSHOT` at all and require
running the form interactively (see Pattern 4 in `skills/4dcli/SKILL.md`):

- Drop-down / combo box populated/selected state
- Combo box `automaticInsertion`, `excludedList` alerts
- Animated GIF playback in static picture objects
- Any behavior driven by `On Load` or user interaction

## Programmatic Selection and the Render Cycle

A selection change made in the **same cycle** as a list box dataSource
reassignment is overwritten by the end-of-cycle re-render — all three of
`Form.selectedX:=$entity` (the `currentItemSource` binding), an immediate
`LISTBOX SELECT ROW`, and the highlight the user just had. The row shows
as unselected although the entity is selected. The fix is the same
one-cycle-per-render-step rule the screenshot hops already follow: defer
the visible re-select through `CALL FORM`:

```4d
// in the object method, right after re-assigning the dataSource
Form.menus:=ds.Menus.all().orderBy("menuName")
Form.selectedMenu:=$menu
CALL FORM(Current form window; Formula(SelectDeferred); $menu)
```

```4d
// SelectDeferred — runs one cycle later, after the re-render
#DECLARE($menu : cs.MenusEntity)
var $row : Integer
$row:=$menu.indexOf(Form.menus)  // recomputed here: the re-sort may have moved the row
If ($row>=0)
	LISTBOX SELECT ROW(*; "lbMenus"; $row+1)  // rowPosition is 1-based
End if
```

For a row **appended** to the selection (`.add()` on an alterable
selection) the timing is stricter — two deferred cycles:

* cycle N+1: the current-item binding (`Form.selectedX:=$entity`) plus the
  detail sync. This updates the detail pane but paints **no** row
  highlight, and `LISTBOX SELECT ROW` must NOT run in the same stage: the
  appended row is not indexed by the list box yet, and the command writes
  **Null back** through the `currentItemSource` binding — the next read of
  `Form.selectedX.someAttr` dies with
  `オブジェクトあるいはコレクションが想定されています` (an object or
  collection was expected).
* cycle N+2: `LISTBOX SELECT ROW(*; object; $entity.indexOf($selection)+1)`
  — this is what actually paints the highlight.

Verification traps measured on 21.2 LTS (100695):

* `LISTBOX GET CELL POSITION(*; object; $col; $row)` reports the cell of
  the **last mouse click / keyboard selection** — it keeps returning the
  edited cell while a cell editor is open, so it is *not* proof that the
  row is visibly highlighted.
* `POST KEY` into an open list box cell editor does not arrive from a
  `CALL FORM` helper: the committed value stays unchanged, so On Data
  Change never fires and the commit path is never exercised. To test the
  commit path, replicate its statements (reassign the dataSource, re-point
  the selection entity, defer the re-select) directly in a helper hop.
* To assert the **visible** highlight, read the row backgrounds out of the
  PNG: in dark mode unselected rows render `(30,30,30)` and the selected
  row `(70,70,70)` (its anti-aliased edge pixels read `(69,69,69)` — match
  the dominant row colour, not an exact value; row pitch readable from the
  separator lines). OCR cannot see a highlight.
* An open cell editor suppresses the row highlight while it is open; the
  deferred re-select after the commit restores it.
