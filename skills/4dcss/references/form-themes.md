# Form Themes: Liquid Glass & Fluent UI

References:
- FORM theme command and supported versions: https://developer.4d.com/docs/commands/form-theme
- Form theme media queries: https://developer.4d.com/docs/FormEditor/stylesheets#media-queries
- Form theme settings: https://developer.4d.com/docs/FormEditor/propertiesForm#form-theme-on-windows
- Liquid Glass announcement: https://blog.4d.com/the-new-macos-tahoe-design-comes-to-your-4d-applications/
- CSS media queries: https://developer.4d.com/docs/FormEditor/stylesheets#media-queries
- Apple Liquid Glass: https://developer.apple.com/documentation/technologyoverviews/liquid-glass

Starting with macOS Tahoe (macOS 26) and 4D 21 R3, 4D and 4D Server use
Liquid Glass on macOS. Review form layouts under each supported theme.
Version gates: "4D Version Detection" in `skills/4dproject/SKILL.md`.
Stylesheet files, syntax and specificity: `../SKILL.md`.

## Form Theme Media Queries

4D supports the `form-theme` media feature in CSS stylesheets. Use it to
write rules for a documented form theme, and check the target 4D version
before relying on a version-specific feature.

### Available `form-theme` Values

| Value | Platform | Description |
|-------|----------|-------------|
| `liquid-glass` | macOS | Liquid Glass rendering (supported by `FORM theme` starting in 4D 21 R3) |
| `mac-classic` | macOS | Classic macOS rendering |
| `fluent-ui` | Windows | Fluent UI rendering (supported by `FORM theme` starting in 4D 21 R2) |
| `win-classic` | Windows | Classic Windows rendering |

### Available `prefers-color-scheme` Values

| Value | Description |
|-------|-------------|
| `light` | Light colour scheme |
| `dark` | Dark colour scheme |

> **Note:** Colour schemes are not supported with the `win-classic` platform theme.

The `FORM theme` history documents its availability from 4D 21 R2 and
Liquid Glass support from 4D 21 R3. Do not infer stylesheet behavior for
other versions or compatibility settings from these command history
entries; verify on the target version.

### Syntax

```css
@media (form-theme: liquid-glass) {
    /* macOS Tahoe Liquid Glass rules */
}

@media (form-theme: mac-classic) {
    /* classic macOS rules */
}

@media (form-theme: fluent-ui) {
    /* Windows Fluent UI rules */
}

@media (form-theme: win-classic) {
    /* classic Windows rules */
}
```

Media queries can be nested for theme + colour scheme combinations:

```css
@media (form-theme: fluent-ui) {
    .myClass {
        stroke: #2A2A2A;
    }

    @media (prefers-color-scheme: dark) {
        .myClass {
            stroke: #E0E0E0;
        }
    }
}
```


## Sizing Controls for Each Theme

4D's official documentation describes the form themes and stylesheet media
queries, but does not specify a universal pixel-height threshold for
buttons or dropdowns. Set sizes to suit the form and theme, then verify
each supported target in the running 4D version. A stylesheet can scope
the values by theme:

The dimensions below are illustrative only; they are not recommended
defaults or 4D-specified thresholds.

```css
@media (form-theme: liquid-glass) {
    .default {
        height: 28px;
    }
}

@media (form-theme: mac-classic) {
    .default {
        height: 24px;
    }
}
```

### Audit Buttons and Dropdowns in Scope

Shared rules can affect controls beyond the requested edit scope. Enumerate
buttons and dropdowns across affected forms before changing a shared rule;
for a project-wide migration, inspect every form. Do not edit out-of-scope
controls without authorization.

```
grep -rn '"type": "button"\|"type": "dropdown"' Project/Sources/Forms/ Project/Sources/TableForms/
```

This grep is a preliminary search and can miss differently formatted JSON.
Parse the forms structurally for a complete inventory. For each button selected
for CSS-controlled height, check its `height` (or `bottom`) and `class`:

1. `height`/`bottom` has been removed, and
2. `"class": "default"` (or the appropriate class) has been added.

This is a CSS-driven sizing pattern, not a requirement to remove geometry
or assign a class to every button. Preserve existing layout when it is not
part of the approved change and verify geometry in the target runtime.
Treat `"style": "custom"` buttons (coloured tiles or toolbar icons) and
`"display": false` hit areas laid over another object separately from
native-theme height recommendations. A custom button that paints
nothing or a grey pill under Liquid Glass is missing
`"borderStyle": "custom"` (`skills/4dform/references/objects/button.md`,
"Coloured buttons").

### Critical: CSS Specificity vs Form JSON

A property in the `.4DForm` JSON beats a normal CSS declaration; `!important`
can override it ("Specificity" in `../SKILL.md`). For CSS-driven sizing without
that override:

1. **Remove** the `height` property from the button definition in `form.4DForm`
2. **Remove** the `bottom` property if present (it implicitly constrains height)
3. **Keep only** positioning properties: `top`, `left`, `width` (or `right`)
4. **Add** a `"class"` property to the button (e.g., `"class": "default"`) so the CSS selector matches

**Before (CSS will NOT take effect):**
```json
"MyButton": {
    "type": "button",
    "top": 520,
    "left": 614,
    "width": 90,
    "height": 20,
    "text": "OK"
}
```

**After (CSS controls height):**
```json
"MyButton": {
    "type": "button",
    "top": 520,
    "left": 614,
    "width": 90,
    "text": "OK",
    "class": "default"
}
```

### Choosing a CSS Class Name

Use a class name that reflects the button's role or style tier. Common conventions:

| Class | Use case |
|-------|----------|
| `default` | Standard push buttons (OK, Cancel, etc.) |
| `toolbar` | Toolbar-style buttons with different sizing |
| `small` | Intentionally compact buttons |

You may combine type and class selectors in CSS: `button.default` targets only buttons with the `default` class — it will not affect other object types.


## Adapting Other Controls

### Radio Buttons and Checkboxes

Under Liquid Glass, radio buttons and checkboxes render slightly larger. Review spacing and alignment around these controls to ensure they do not overlap adjacent objects.

### Combo Boxes

Combo boxes use translucent rendering under Liquid Glass, meaning background objects may show through. If overlapping objects exist behind a combo box, adjust their visibility or z-order to prevent visual clutter.

### Dropdown / Popup Menus

Dropdown and popup menu controls (`"type": "dropdown"`) also need visual
review under each supported theme. Do not assume their sizing behavior
matches buttons; use the form property reference and verify in the target
runtime.

### Sequences of Buttons

If a form contains multiple buttons in a row, ensure they all have **consistent heights**. A one-pixel difference can cause some buttons to render as square and others as rounded, creating a visually jarring mix.

### Fluent UI (Windows)

Test Fluent UI rules on Windows and macOS rules on macOS; do not treat a
capture on one platform as evidence for another.

### Fluent UI (Windows): Enabling It

Fluent UI can be configured at the application or form level on Windows.
See the official form-theme settings reference; test deployment
requirements on the target Windows environment.


## Input Border Style: System vs System Rounded

4D 21 R5 adds a second native input border style, `systemRounded` (the
rounded macOS 26 field border). The JSON value, the runtime constant and
the stylesheet value are three faces of the same style:

```json
"borderStyle": "systemRounded"
```

```4d
OBJECT SET BORDER STYLE(*; "myInput"; Border System Rounded)  // 8
```

```css
.demo-input {
    borderStyle: system;
}

@media (form-theme: liquid-glass) {
    .demo-input {
        borderStyle: systemRounded;
    }
}
```

The media query is what makes the stylesheet form safe on every host:
on pre-Tahoe macOS and on Windows the rounded style renders like
`system` anyway, but expressing the intent per theme keeps the classic
Look explicit and reviewable. Behaviour details (the multiline
scroll-bar fallback, the numeric constant map, the padding interplay)
are owned by `4dform`:
`../4dform/references/objects/input.md`, "System Rounded".


## Runtime Theme Detection

The `FORM theme` command returns the current rendering mode as a string at runtime. Possible return values include:

| Value | Meaning |
|-------|---------|
| `"LiquidGlass"` | Liquid Glass is active on macOS |
| `"FluentUI"` | Fluent UI is active on Windows |
| `"Classic"` | Classic rendering |

Use this when code must respond to the active theme and CSS is not
sufficient. Do not treat this command as a sizing specification; consult
the form-object property reference and test the result in each target
runtime.

`FORM theme` returns an empty string when there is no current form. Call
it in a form context or through an appropriate form callback.

Code that resizes controls may need to re-apply its chosen sizes after a
theme switch. In one observation, `OBJECT GET BEST SIZE` on a System-theme
input returned ~18px, shorter than the text line; the example clamp
`$height:=($best<28) ? 28 : $best` was one workaround. Neither value is a
universal threshold: choose and validate sizes for the target controls,
versions and themes.

```4d
If (FORM theme="LiquidGlass")
    // adjust programmatic styling for Liquid Glass
End if
```

> **Prefer CSS over runtime detection** whenever possible. CSS media queries are declarative, automatic, and require no method code.


## Anti-Patterns to Avoid

### ❌ Leaving `height` in the form JSON when using CSS

```json
"height": 20,
"class": "default"
```

**Why:** The JSON property overrides normal CSS. An `!important` declaration
can override it, but prefer removing the JSON property for an approved
CSS-managed height.

### ❌ Using `!important` to override form JSON heights

```css
button.default {
    height: 27px !important;
}
```

**Why:** While this works, it makes the CSS harder to maintain and override later. Remove the property from the JSON instead.

### ❌ Using `bottom` to constrain height

```json
"top": 520,
"bottom": 540
```

**Why:** The `top` + `bottom` combination implicitly defines height. Remove `bottom` and let CSS control height.

### ❌ Hardcoding a single height without theme differentiation

```css
button.default {
    height: 27px;
}
```

**Why:** Different themes and controls may need different dimensions.
Use media queries where appropriate, then verify every supported
platform/theme.

### Organizing platform-specific rules

```css
/* In styleSheets.css */
@media (form-theme: liquid-glass) {
    button.default { height: 27px; }
}
```

`liquid-glass` and `mac-classic` are macOS-only themes; `fluent-ui` and
`win-classic` are Windows themes. The shared `styleSheets.css` can contain
theme media queries, as shown in the 4D stylesheet reference. Putting
platform-specific rules in `styleSheets_mac.css` or
`styleSheets_windows.css` is an organization convention, not a syntax
requirement. Check load order and shared-rule effects whichever layout is used.

### ❌ Inconsistent button heights in a button group

```json
"BtnOK":     { "type": "button", "height": 27 },
"BtnCancel": { "type": "button", "height": 26 }
```

**Why:** In the observed case a one-pixel difference caused one button to
render rounded and the other square under Liquid Glass. Where consistent
sizing is intended, a shared class can help; verify the target theme.

### ❌ Forgetting the `class` property on buttons

Creating a CSS rule for `button.default` but not adding `"class": "default"` to the button in the form JSON. The rule will not match.

### ❌ Migrating only the first form/button you find

**Why:** Fixing one button does not complete a project-wide migration. Inventory the
affected forms structurally, and account for controls not covered by the
authorized change -- see [Audit Buttons and Dropdowns in Scope](#audit-buttons-and-dropdowns-in-scope).

## Disabling Liquid Glass (Merged Applications Only)

For merged (engine-based) applications that need a transition period, add the `UIDesignRequiresCompatibility` key to the application's `Info.plist`:

```xml
<key>UIDesignRequiresCompatibility</key>
<true/>
```

This retains the classic visual style while you adapt interfaces. This key has **no effect** on 4D and 4D Server applications — they always use Liquid Glass on macOS 26+.


## Checklist

When adapting a 4D project for Liquid Glass:

- [ ] Inventoried buttons and dropdowns in affected forms; accounted for the authorized scope and any shared-rule impact
- [ ] `styleSheets_mac.css` exists in `Project/Sources/`
- [ ] Theme-specific rules use documented 4D property names and selectors
- [ ] Theme-specific sizing has been visually checked in the target runtime
- [ ] `style: custom` buttons and `display: false` hit areas left out of the height audit; coloured custom buttons carry `borderStyle: custom`
- [ ] For approved CSS-managed heights, target buttons have an appropriate class and conflicting `height`/`bottom` removed; other geometry is preserved
- [ ] Buttons intended to match have consistent rendering
- [ ] Dropdown sizing has been visually checked in the target runtime
- [ ] No `!important` used to override JSON-defined heights (remove from JSON instead)
- [ ] Radio buttons and checkboxes reviewed for spacing under Liquid Glass
- [ ] Combo boxes reviewed for background transparency under Liquid Glass
- [ ] Platform-specific rules have the intended scope and load order
