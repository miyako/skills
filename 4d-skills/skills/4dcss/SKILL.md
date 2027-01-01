---
name: 4dcss
description: >
  4D form stylesheets: styleSheets.css / styleSheets_mac.css /
  styleSheets_windows.css and the form "css" property, 4D CSS syntax and
  specificity (form JSON normally beats CSS), class assignment, dark mode with
  prefers-color-scheme and the "automatic" / "automaticAlternate" colour
  values, resolving theme colours at runtime with hidden reference objects,
  and macOS Tahoe Liquid Glass / Fluent UI form themes (form-theme media
  queries, theme-specific sizing, FORM theme).
---

# 4D CSS, Dark Mode & Form Themes

## Scope

How 4D form objects get their appearance from stylesheets rather than from
hardcoded values in `.4DForm` JSON:

* where stylesheets live and how they are loaded
* 4D CSS syntax and specificity
* dark mode -- `automatic` colours, `prefers-color-scheme`, runtime colour
  resolution -- `references/dark-mode.md`
* platform form themes -- Liquid Glass (macOS Tahoe), Fluent UI (Windows),
  `form-theme` media queries, control heights -- `references/form-themes.md`

### Not in this skill

| Topic | Skill |
|---|---|
| Form JSON structure, object types, every property's JSON/CSS name | [`4dform` property reference](../4dform/references/property-reference.md) |
| Icons and `_dark` picture variants | [`4dform` icons](../4dform/references/form-icons.md) |
| Rendered border/radius/focus-ring offsets when laying out objects | [`4dform` layout](../4dform/references/layout.md) |
| Version detection (Fluent UI needs 21 R2, Liquid Glass 21 R3) | `4dproject` |

## Route Table

| Task involves | Open |
|---|---|
| Dark mode, hardcoded colours, `automatic`, listbox row colours, meta-source colours | `references/dark-mode.md` |
| Liquid Glass, Fluent UI, button/dropdown heights, `form-theme`, `FORM theme` | `references/form-themes.md` |
| Where to put a rule, specificity, syntax, what CSS cannot do | this file |

References:
- CSS in 4D: https://developer.4d.com/docs/FormEditor/stylesheets
- Form `css` property: https://developer.4d.com/docs/FormEditor/propertiesForm#css
- Form object properties (camelCase names): https://developer.4d.com/docs/FormObjects/propertiesReference

## Stylesheet Files

4D loads these from `Project/Sources/` automatically, in this order:

| File | Scope |
|---|---|
| `styleSheets.css` | all platforms -- dark/light rules (`prefers-color-scheme`) go here |
| `styleSheets_mac.css` | macOS only -- `liquid-glass` / `mac-classic` rules go here |
| `styleSheets_windows.css` | Windows only -- `fluent-ui` / `win-classic` rules go here |

A form can load more stylesheets with its `"css"` property (loaded last).
Only the three files **directly under `Project/Sources/`** auto-load -- a
stylesheet placed elsewhere (e.g. `Project/Sources/Forms/styleSheets.css`)
is silently ignored. `prefers-color-scheme` is resolved when each form
loads, so theme changes need a form close/reopen (or app restart) to take
effect; runtime colour logic (meta expressions) should read a hidden
reference rectangle via `OBJECT GET RGB COLORS` instead of trusting the
stylesheet value.
Paths use the file-system prefixes `/DATA/`, `/LOGS/`, `/PACKAGE/`,
`/PROJECT/`, `/RESOURCES/`, `/SOURCES/`; a file next to the `.4DForm` can be
named by file name alone:

```json
{ "css": ["myCustomStyles.css"] }
```

## Syntax

4D CSS uses CSS **selector syntax**, but property names are **4D form object
property names** (`fill`, `stroke`, `alternateFill`, `borderStyle`,
`horizontalLineStroke`, ...), not web CSS properties. A few accept a web
alias (`background-color` for `fill`, `color` for `stroke`, `font-size`,
...); look names up in `skills/4dform/references/property-reference.md`
rather than assuming a web property exists.

* Hex colours are `#RRGGBB` only -- **no alpha channel** (`#RRGGBBAA` is not
  supported).
* Selectors: `button` (object type), `.myClass` (the object's `"class"`),
  `#myObject` (the object's name). Combine as `button.default`.
* Assign classes in the form JSON: `"class": "label primary"` (space
  separated).
* Media queries: `@media (prefers-color-scheme: light|dark)` and
  `@media (form-theme: liquid-glass|mac-classic|fluent-ui|win-classic)`;
  they can be nested.

## Specificity (critical)

From lowest to highest:

1. type selector -- `button { }`
2. class selector -- `.myClass { }`
3. name selector -- `#MyButton { }`
4. **a property written directly in the `.4DForm` JSON**
5. `!important` (discouraged)

A value left in the form JSON wins over a normal CSS declaration;
`!important` can override it, as documented by 4D's 21 R5 beta
[stylesheet reference](https://developer.4d.com/docs/FormEditor/stylesheets#json-vs-style-sheet).
Verify behavior in the target version. To move a value into CSS after
reviewing the affected forms and preserving intended overrides:

1. **remove** the property from the object in `.4DForm`;
2. **add** a `"class"` to the object;
3. **define** the value for that class in the right stylesheet.

Prefer a reviewed move over using `!important` to override a JSON value.
Do not remove an intentional per-object override merely to make a class win.

## What stays in JSON

If removing a property from the JSON would change **which native widget is
drawn or how it behaves** (not just how it looks), keep it in the JSON:

| Keep in JSON (structural) | Why |
|---|---|
| `style` | selects the native widget (`roundedBevel`, `toolbar`, `regular`, ...) |
| `textPlacement` | icon position relative to text |
| `sizingX`, `sizingY` | resizing behaviour |
| `splitterMode` | resize vs collapse |
| `multiline`, `wordwrap`, `enterable` | entry behaviour |
| `scrollbarVertical`, `scrollbarHorizontal` | scrolling |
| `hideFocusRing` | focus ring |
| `rowHeight`, `headerHeight` | list box geometry |

Visual properties that can be styled in CSS include `fill`, `stroke`, `alternateFill`,
`fontSize`, `fontWeight`, `fontStyle`, `borderStyle`, `borderRadius`,
`textAlign`, `verticalAlign`. Check object support and review the effect on
every form using a shared rule before moving existing values.

* Use the property names and value formats in 4D's form-object property
  reference. Do not assume that browser CSS properties or units are valid
  in 4D stylesheets.
* A CSS class for a `roundedBevel` button must set `textAlign: center` and
  an explicit `fontSize`; without `fontSize` the property list shows `0` and
  a runtime error follows.
* The Form Editor's CSS preview (v18 R5+) may not simulate structural
  properties set only in CSS -- one more reason to keep them in JSON.
* `borderStyle` / `borderRadius` change the rendered size of the object;
  see `skills/4dform/references/layout.md`.
* **Coloured tiles**: use a base class plus a colour class per tile, and
  verify the appearance in the target 4D version and platform.

## Fonts

* For new UI text, consider leaving `fontFamily` unset so the system font
  follows the OS, the theme and the UI language. Before removing an existing
  setting, review its purpose and verify the resulting appearance.
* Do not use Lucida Grande or other Latin-only fonts for text that may be
  localised: it has no CJK glyphs, so Japanese falls back to a mismatched
  font. Several older demos set it on every object.
* Prefer classes for shared size and weight (`fontSize`, `fontWeight`);
  retain intentional per-object differences.

## Limits

| Limit | Rule |
|---|---|
| Not settable from CSS | `method`, `type`, `class`, `events`, and the list attributes `choiceList`, `excludedList`, `labels`, `list`, `requiredList` |
| Web alias + 4D value | 4D-specific values (e.g. `sunken`) work only with the 4D name: `borderStyle: sunken;`, not `border-style: sunken;` |
| `stroke: none;` | Causes a 4D CSS parse error (observed on rectangle borders in 4D 21.3 LTS, build `21.100719`). Use `borderStyle: none;` to suppress a border, and pair `stroke: #RRGGBB;` with `borderStyle: solid;` to show one. |
| `borderRadius` | Use only for object types and border styles listed in 4D's property reference. |
| `style: "custom"` button CSS `fill` (macOS 21.3 LTS) | On macOS `4D 21.3 LTS (100719)`, `style: "custom"` buttons whose background relied solely on a CSS `fill` rule dropped that fill at runtime (white-text `stroke: "#FFFFFF"` buttons became invisible on light backgrounds; inactive dark-sidebar buttons rendered as white macOS pills with faint text). For cross-version builds, place a rounded `"type": "rectangle"` backing object (`borderRadius: 6`, matching `sizingX`/`sizingY`) immediately behind a transparent `style: "custom"` button (`fill: "transparent"`, `borderStyle: "none"`, explicit `stroke`), or set explicit `fill`/`stroke` in `.4DForm` JSON and update them at runtime. On 21 R5+, `"style": "custom"` + `"borderStyle": "custom"` is also available (`skills/4dform/references/objects/button.md`, "Coloured buttons (21 R5)"). |
| Button colours | Use only properties supported by the button's documented style. On macOS, `style: "regular"` buttons keep the native light/dark system surface and ignore CSS `fill` (verified in 4D 21.3 LTS); choose `stroke` for the system surface (dark text in light mode, light text in dark mode, or `"automatic"`) instead of assuming a custom `fill` painted the background. See `skills/4dform/references/objects/button.md` and verify the result in the target runtime. |
| Vertical text alignment | Check the property's supported object types and version in `skills/4dform/references/property-reference.md`; do not infer support from browser CSS. |
| List box `verticalAlign` | `automatic` (default) means **bottom** for text (top for pictures). Set `verticalAlign: middle` explicitly on list box classes. |
| No web border box model | Use the 4D property reference rather than assuming browser box-model properties such as `borderWidth` or `borderColor` are supported. For a divider, use a `line` object. |

References:
- CSS in 4D: https://developer.4d.com/docs/FormEditor/stylesheets
- Form JSON properties: https://developer.4d.com/docs/FormEditor/jsonReference
- Text vertical alignment: https://developer.4d.com/docs/FormObjects/propertiesText#vertical-alignment
- Corner radius: https://developer.4d.com/docs/FormObjects/propertiesCoordinatesAndSizing#corner-radius

## Verification

* Re-read the edited `.4DForm` files and check whether JSON values override
  the class you added; preserve overrides that are intentional.
* Inspect forms that can be affected by a shared rule, including outside the
  requested edit scope; shared appearance rules can have project-wide effects.
  Do not expand edits beyond the authorized scope.
* Test light/dark appearance and form themes on the platform concerned,
  using an authorized test environment. Do not change a shared desktop's
  system appearance without approval; record untested configurations.
* Check the intended platform scope and load order of each stylesheet
  ("Stylesheet Files"); platform-specific files are a useful convention,
  not a requirement for `form-theme` media queries.
* Keep stylesheet comments generic so copied sheets do not carry unrelated
  project-specific names.
