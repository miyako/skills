# Dark Mode

References:
- Color scheme setting: https://developer.4d.com/docs/settings/interface#color-scheme
- `Get application color scheme`: https://developer.4d.com/docs/commands/get-application-color-scheme
- `FORM Get color scheme`: https://developer.4d.com/docs/commands/form-get-color-scheme
- CSS in 4D: https://developer.4d.com/docs/FormEditor/stylesheets

Dark/light rules are cross-platform: put them in `styleSheets.css`. File
locations, syntax and the specificity rule (form JSON beats CSS) are in
`../SKILL.md`.

## `prefers-color-scheme`

```css
@media (prefers-color-scheme: light) {
  .my-class {
	fill: #F1F6FB;
	stroke: #2C435A;
  }
}

@media (prefers-color-scheme: dark) {
  .my-class {
	fill: #1e2d3d;
	stroke: #B8D4E8;
  }
}
```

Colour schemes are not supported with the `win-classic` form theme.

## CSS Is Evaluated Once, When the Form Loads

4D resolves the stylesheet, the object's `class`, and any
`prefers-color-scheme` media query **once, at form load**. It does not
re-resolve them when macOS/Windows changes appearance while the form is
open.

Practical consequences:

- Changing the system appearance with a form already displayed does **not**
  restyle CSS-class fills and strokes. The objects keep the colours that were
  resolved when that form was loaded.
- Native controls whose appearance is automatic (buttons, inputs, popups,
  list boxes) may still redraw with the new OS appearance. Mixing those live
  native colours with stale class colours is how a half-light/half-dark form
  appears.
- To apply the new appearance, reload the form: close and reopen its window,
  or restart the application. (`FORM LOAD` loads a form off-screen for
  printing or `FORM SCREENSHOT`; it does not reload a form already on screen.) The main
  form, opened once at startup, therefore needs an application restart unless
  the code explicitly reloads it.
- For testing, do not just toggle the OS appearance and inspect the open
  window. Launch the app (or reopen the form) under each appearance, or
  toggle first and then close/reopen every form before capturing.

If live switching is a requirement, do not rely on class-based colours for
the affected window: reload the form after an appearance change, or apply
theme colours at runtime (see "Runtime Color Detection" below) and refresh
the objects.

## Automatic Color Values

4D provides special color keywords that adapt to the system color scheme automatically:

| Keyword | Applies to | Behaviour |
|---------|-----------|-----------|
| `"automatic"` | `stroke`, `fill` | Adapts text/foreground and background to light or dark mode |
| `"automaticAlternate"` | `alternateFill` | Adapts the alternate row background in listboxes |

### Rules

- Use `"automatic"` for text `stroke` and background `fill` whenever a fixed colour is not required.
- Use `"automaticAlternate"` for listbox alternate row fills instead of hardcoded near-white values like `#F8FCFF`.
- When a column-level property is the **same** as the listbox-level property and there is only one column, remove the column-level override and define it at the listbox level only. Column-level properties are for overrides, not repetition.
- Replace hardcoded `#000000` or `#FFFFFF` (or near-equivalents like `#212121`) in `stroke` for text and shape primitives with `"automatic"` **only if** you want them to adapt. If specific branded colours are needed, use CSS instead.
- Form objects that **omit** `fill` or `stroke` entirely use a 4D-internal default, which is **not** the same as `"automatic"`. To ensure they adapt to dark mode, explicitly set `"fill": "automatic"` and/or `"stroke": "automatic"`. This is especially important for full-form background rectangles that rely on the implicit default fill.

- On 4D 21.2 (100711) a regular push button draws a **dark face with a
  light caption** in dark mode, so a button left without `stroke` reads
  correctly; do not force a dark caption for "classic dark" (it was
  measured as white-on-white elsewhere on an earlier build, so capture
  before writing a rule). Dark `FORM SCREENSHOT` captures are partly
  transparent: flatten them onto the window colour
  (`skills/4dcli/scripts/flatten_screenshot.py dark`) before judging
  contrast, or inputs and the page look white
  ([miyako/FMP_Tuition](https://github.com/miyako/FMP_Tuition)).
- Do not force a fixed light page (a full-form `#FFFFFF` rectangle) under native controls. Buttons and list box headers follow the system appearance, so in dark mode a forced white page left them light-on-light and unreadable (observed in a `FORM SCREENSHOT` capture on 21.2 LTS, build 100695). Give the page, text and list box classes light and dark values in `@media (prefers-color-scheme: ...)` instead, and capture the form in the appearance you claim to support.

- **A JSON colour beats a dark CSS rule for that object.** Symptom: in
  dark mode, panels stay white and their text (now light) is invisible.
  Cause: `"fill": "#FFFFFF"` (or a fixed `stroke`) left in the
  `.4DForm`, while the class gives a dark value. Remove the JSON value and
  give the class a `prefers-color-scheme` pair (`../SKILL.md`,
  "Specificity").
- Text on a fixed coloured band (brand header) is not page text: keep it
  on a band-safe class whose value stays light in both schemes (for
  example `#D6DFFF` / `#C9DCF2` on `#2F54E5`). Reusing the page
  `readout`/`muted` greys makes company/count labels dark-on-blue and
  hard to read. Measured on 21.2 LTS (100695) while porting FMP_Doctors.
  The band itself is pinned too ("Not Everything Should Follow: Pinned
  Substrates" below).
- **Styled-text inputs** carrying `<span style="color:#000000">` stay
  black on a dark page. Strip the colour from the spans (the text, not the
  object) and set `"stroke": "automatic"` on the input. Do not write
  `color:automatic` into the spans (next section).

### ⚠️ Scope: `"automatic"` is a form-object CSS property value, not an HTML/rich-text colour

`"automatic"` and `"automaticAlternate"` are only meaningful as the value of a `fill`/`stroke`/`alternateFill` **property on a form object or CSS class** (in `form.4DForm`, `styleSheets*.css`). They are **not** valid inside inline HTML/rich-text markup such as `<span style="color:#000000">` embedded in JSON sample data, area/4D Write Pro content, or any other string that is rendered by an HTML/rich-text parser rather than 4D's own form-CSS engine.

A real mistake to avoid: a project-wide grep-and-replace for hardcoded hex colours accidentally rewrote `color:#000000`/`color:#01168B` inside `<span style="color:...">` tags in `Resources/*.json` sample text (data consumed by a styled-text/rich-text area, not a form object) to `color:automatic`. This silently breaks rendering, since `automatic` is not a real CSS/HTML colour keyword outside 4D's own form styling. Before replacing any hardcoded colour, confirm the string is a `.4DForm`/CSS property value, not the *content* of a JSON/text/HTML field that merely happens to contain colour-looking hex codes.


## Runtime Color Detection (Hidden Reference Objects)

### The Problem

4D has no API to directly query whether the current theme is dark or light in a boolean fashion. The commands:

- `Get application color scheme` (returns `"light"`, `"dark"`, or `"inherited"`)
- `FORM Get color scheme` (returns `"light"`, `"dark"`, or `"inherited"`)

…may return `"inherited"`, meaning the system theme is in use but you don't know which one it resolved to without additional logic.

### The Workaround

Use **hidden rectangle objects** on the form as colour references. Their rendered colours are set by CSS media queries, and at runtime you read the actual resolved colour with `OBJECT GET RGB COLORS`.

#### Step 1: Add Hidden Rectangles to the Form

Place them on page 0 (shared/always loaded) so they are available during `On Load`:

```json
"refMyColour": {
  "type": "rectangle",
  "top": 0,
  "left": 0,
  "width": 1,
  "height": 1,
  "class": "ref-my-colour",
  "stroke": "transparent"
}
```

#### Step 2: Define Colours in CSS

```css
@media (prefers-color-scheme: light) {
  .ref-my-colour {
	fill: #FFCCCC;
	visibility: hidden;
  }
}

@media (prefers-color-scheme: dark) {
  .ref-my-colour {
	fill: #5C2020;
	visibility: hidden;
  }
}
```

Note: `visibility: hidden` is set in **both** media queries to ensure the rectangle is always invisible regardless of scheme.

#### Step 3: Read at Runtime

```4d
var $fg; $bg : Integer
OBJECT GET RGB COLORS(*; "refMyColour"; $fg; $bg)
  // $bg contains the resolved fill colour as a longint (0x00RRGGBB)
```

#### Step 4: Convert to Hex String

Use a helper method to convert the longint to `#RRGGBB`:

```4d
  // RGBToHex method
#DECLARE($rgb : Integer)->$result : Text

var $r; $g; $b : Integer
$r:=($rgb >> 16) & 0x0000FF
$g:=($rgb >> 8) & 0x0000FF
$b:=$rgb & 0x0000FF

var $hex : Text
$hex:=""

var $i; $val : Integer
var $digits : Text
$digits:="0123456789ABCDEF"

For ($i; 1; 3)
  Case of 
	: ($i=1)
	  $val:=$r
	: ($i=2)
	  $val:=$g
	: ($i=3)
	  $val:=$b
  End case 
  $hex:=$hex+$digits[[$val\16+1]]+$digits[[$val%16+1]]
End for 

$result:="#"+$hex
```

### Use Case: Listbox Meta Expression

When a listbox uses `"metaSource"` to dynamically style rows/cells with fill colours, those colours are hardcoded strings. Use the hidden-rectangle technique to resolve theme-appropriate colours at form load time, then build the meta objects with those resolved values.

The meta object's `fill`/`stroke` must be **string** CSS colours, and the row must be passed to the meta method as a parameter (`"MyMeta(This)"`); both traps are in `skills/4dform/references/objects/listbox.md` (`metaSource` row). Resolve the theme-dependent colours once, where the theme flag is known (the hidden rectangles or `Form.darkMode` read during `On Load`, stored as `$item.fontColor`/`$item.fillColor` or a per-style `{fill; stroke}` table), and let the per-row method only pick from them -- including the selected-row pair below -- rather than re-deriving the theme for every row.

Palette guidance from miyako/FMP_Farming: in dark mode keep row fills as **dark hues** (blue-800/green-800 family) with near-white text — mid-tone "light-mode" pastels look wrong on dark surfaces. For the selected row (`FORM Event.isRowSelected` + `hideSystemHighlight`), use a **lighter shade of the same hue** per style (a per-style `{fill; stroke}` pair resolved at build time, e.g. `Board_CardSelect`), not one bright accent for every row — a single `#60A5FA`-style highlight reads as neon, while a hue-matched lighter shade stays coherent. In light mode the inverse works: pastel fills, soft tint selection.

**This is easy to miss with a form-JSON-only audit.** A listbox's `rowFillSource` / `rowStrokeSource` / `rowStyleSource` properties (in `.4DForm`) just name an array or variable — the actual hardcoded colours live in `.4dm` method code (e.g. `_FontBackground{$i}:=0x00FFFFFF`), often in more than one file (an `On Load` initializer and a selection/refresh handler that has to stay in sync with it). A pure `grep`/scan of `.4DForm` for `fill`/`stroke` properties will never surface these. Always additionally:

1. `grep -rn "rowFillSource\|rowStrokeSource\|rowStyleSource" Project/Sources/Forms/` to find every listbox using a meta-expression.
2. For each hit, note the array/variable name(s) referenced.
3. `grep -rn` that exact name across **all** `.4dm` files (form method, object methods) to find every assignment site — there is often more than one (initial load vs. a change/refresh event).
4. If any assignment hardcodes an RGB/hex literal, replace it with a value resolved from a hidden reference rectangle (see above), and make sure every assignment site uses the same resolved variable so they can't drift out of sync.


## Listbox-Specific Guidelines

### alternateFill

- Use `"automaticAlternate"` at the **listbox level** for automatic dark/light adaptation.
- Remove a column-level `alternateFill` that repeats the listbox value (column-level properties are for overrides; see "Rules" above).

### Odd-row (`fill`) colour with light/dark variants

If you want a custom odd-row background (instead of fully automatic), do it via CSS classes and media queries:

1. Assign a class to the listbox in `form.4DForm` (for example, `"class": "my-list"`).
2. Remove JSON `fill` from the listbox and its columns so CSS can apply (JSON wins on specificity).
3. Keep `alternateFill` as `"automaticAlternate"` for even rows.
4. Define light/dark odd-row colours in `styleSheets.css`:

   Define the rule on **both** the bare class and the compound
   `listbox.my-list` selector (one of the two does not always match at
   runtime -- see "Matching quirk" in `../SKILL.md`):

```css
@media (prefers-color-scheme: light) {
  .my-list { fill: #FDFED3; }
  listbox.my-list { fill: #FDFED3; }
}

@media (prefers-color-scheme: dark) {
  .my-list { fill: #3A2F1F; }
  listbox.my-list { fill: #3A2F1F; }
}
```

### Meta Source Colours

- Never hardcode light-mode-only colours in meta source methods.
- Use the hidden-rectangle reference technique described above.
- White text (`#FFFFFF`) on a coloured background (e.g., red `#FF4040`) is acceptable in both modes because the cell fill provides contrast.
- Fix every assignment site of a meta-source array (load and refresh handlers), not only the first one -- see the audit steps under "Use Case: Listbox Meta Expression".


## Colour Palette Recommendations

When choosing dark-mode equivalents, follow these principles:

| Light mode | Dark mode | Rationale |
|-----------|-----------|-----------|
| Near-white backgrounds (`#FFFFFF`, `#F8FCFF`) | Dark grey (`#1E1E1E`, `#2A2A2A`) | Sufficient contrast without pure black |
| Near-black text (`#212121`, `#000000`) | Light grey (`#E0E0E0`) | Readable on dark backgrounds |
| Muted text (`#696969`) | Lighter muted (`#A0A0A0`) | Maintains hierarchy without being invisible |
| Link blue (`#1E90FF`) | Lighter blue (`#5CB8FF`) | Accessible contrast on dark |
| Alert red fill (`#FF4040`) | Muted red (`#CC3333`) | Less harsh on dark backgrounds |
| Light pink fill (`#FFCCCC`) | Dark red (`#5C2020`) | Retains semantic meaning |
| Light green fill (`#B8EDB8`) | Dark green (`#1E4D1E`) | Retains semantic meaning |
| Panel grey (`#C0C0C0`) | Dark panel (`#3A3A3A`) | Structural differentiation |


## Not Everything Should Follow: Pinned Substrates

Some windows exist to show something that a dark background would hide. A demo
of a soft, near-black shadow is the clearest case: a `#111827` shadow on a
`#15171C` page is not a demonstration of anything. Theme the **chrome** and
pin the **substrate**, deliberately and in writing:

- Keep the form following the OS (omit `colorScheme`; there is no `automatic`
  value) and move the page, card, caption and field colours into the CSS
  `prefers-color-scheme` pair -- never leave a `fill` in the `.4DForm`, which
  would win over the stylesheet.
- Pin the stage, the previews and any comparison tile to the light colour in
  **both** branches. Say why in a comment at the top of the stylesheet, or the
  next maintainer "fixes" it into `automatic`.
- Prefer baking the substrate into the picture over relying on the panel
  behind it. A transparent PNG on a themed panel changes meaning with the
  appearance; the same picture rendered on an opaque background does not. A
  shadow CLI that takes `--background` is the cheapest place to do this.
- Pin the brand band too. A logo lockup on a fixed dark bar reads the same in
  both appearances, and it stops the header from competing with the content.

Verified pair from a 4D demo form, same form, `colorScheme` absent:

| | page | panel | header band | stage |
| --- | --- | --- | --- | --- |
| light | `#F3F4F6` | `#FFFFFF` | `#111827` | `#FFFFFF` |
| dark | `#15171C` | `#1E2128` | `#111827` | `#FFFFFF` |

Note that "pin the substrate" is a decision per object, not per form: a form
whose stage is pinned and whose chrome follows the OS is not half-migrated,
it is finished.

## Three Controls That Will Not Be Themed

When the theme pass reaches a picture that must also be clickable, the obvious
4D answers do not work. All three were measured on 21.2/21.3 LTS:

1. **A flat button laid over a picture input, with `fill: transparent`.**
   A flat button paints an opaque face whatever the stylesheet says. The face
   was `#FFFFFF` in light appearance and `#1E1E1E` in dark, hiding the picture
   underneath in both. `fill: #FF0000` in the same class proves the selector
   reaches the object; `transparent` simply is not a face a button can have.
2. **`"events": ["onClick"]` on a picture input.** The form then never opened:
   the run sat at a modal dialog until it was killed. `onClick` itself is
   valid: it is the JSON name of the event whose code constant is
   `On Clicked`, and JSON property names do not always match the token used
   in code (`skills/4dform/references/objects/input.md`, "Supported
   Events"). Check the method's `FORM Event.code=On Clicked` branch (not an
   `onClick` token in code) and bisect before concluding that picture
   inputs take no clicks; the cause was not established.
3. **A `pictureButton` fed by `OBJECT SET PICTURE`.** A picture button is the
   one object that is both an image and a click target, and
   `{"type": "pictureButton", "rowCount": 1, "columnCount": 1, "events":
   ["onClick"]}` compiles and runs -- but every frame renders empty (the page
   shows through) when the picture is assigned at runtime.

So a non-transparent picture that must handle clicks has no single supported
object on these builds. Ship a reference sheet plus a separate control (a
dropdown, a button per row) rather than three hacks stacked, and say in the
README that the tiles are not clickable instead of leaving a dead target.


## Checklist for Dark Mode Migration

1. **Scan forms** for hardcoded `stroke` and `fill` colours across **every** object type, not just shapes — a `text` object's `fill` is its background and is just as easy to leave hardcoded as a rectangle's; check `stroke` and `fill` independently on each object since one can be `"automatic"` while the other is still a fixed hex value. Restrict this to `form.4DForm`/CSS property values, not colour-looking hex codes inside JSON/HTML/rich-text *content* fields (see scope note above).
2. **Scan forms** for objects that **omit** `fill` or `stroke` entirely — these use an internal default, not `"automatic"`. Add `"fill": "automatic"` or `"stroke": "automatic"` explicitly so they adapt to dark mode. Pay special attention to full-form background rectangles.
3. **Replace** `#000000`/`#FFFFFF` with `"automatic"` where appropriate.
4. **Replace** hardcoded `alternateFill` with `"automaticAlternate"`.
5. **Remove** column-level properties that duplicate listbox-level values.
6. **Move** branded/specific colours from `.4DForm` to CSS classes with media queries.
7. **For listboxes with custom odd-row colour**, set class-based `fill` in light/dark CSS and keep `alternateFill: "automaticAlternate"`.
8. **Add** hidden reference rectangles for any runtime colour logic (meta expressions, programmatic styling). Do not rely on a `.4DForm`-only scan to find these: `grep -rn "rowFillSource\|rowStrokeSource\|rowStyleSource"` across all forms, then `grep -rn` each referenced array/variable name across all `.4dm` files to find every assignment site (there is often more than one, e.g. load-time init plus a refresh/selection-change handler) and confirm none hardcode theme-specific RGB/hex.
9. **Create** `styleSheets.css` if it doesn't exist; define both `light` and `dark` media query blocks.
10. **Verify** no inline `.4DForm` property is overriding your CSS (specificity rule).
11. **Test** under each appearance by launching the app or reopening every form after toggling the system appearance. CSS and `prefers-color-scheme` are resolved only at form load; an already-open window will not restyle its class-based colours.
