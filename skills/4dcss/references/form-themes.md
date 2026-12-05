# Form Themes: Liquid Glass & Fluent UI

References:
- Liquid Glass announcement: https://blog.4d.com/the-new-macos-tahoe-design-comes-to-your-4d-applications/
- CSS media queries: https://developer.4d.com/docs/FormEditor/stylesheets#media-queries
- `FORM theme` command: https://developer.4d.com/docs/commands/form-theme
- Apple Liquid Glass: https://developer.apple.com/documentation/technologyoverviews/liquid-glass

Starting with macOS Tahoe (macOS 26) and 4D 21 R3, Apple's Liquid Glass
visual language is applied automatically to 4D desktop applications. No
code change is strictly required, but push buttons and dropdowns need
height adjustments to render correctly. Version gates: "4D Version
Detection" in `skills/4dproject/SKILL.md`. Stylesheet files, syntax and
specificity: `../SKILL.md`.

## Form Theme Media Queries

4D supports the `form-theme` media feature in CSS stylesheets. This allows you to write theme-specific rules that apply automatically based on the active platform rendering.

### Available `form-theme` Values

| Value | Platform | Description |
|-------|----------|-------------|
| `liquid-glass` | macOS Tahoe+ (4D 21 R3+) | Apple's translucent Liquid Glass rendering |
| `mac-classic` | macOS (pre-Tahoe or compatibility mode) | Traditional macOS control rendering |
| `fluent-ui` | Windows 11+ (4D 21 R2+) | Microsoft Fluent UI rendering |
| `win-classic` | Windows (classic) | Traditional Windows control rendering |

### Available `prefers-color-scheme` Values

| Value | Description |
|-------|-------------|
| `light` | Light colour scheme |
| `dark` | Dark colour scheme |

> **Note:** Colour schemes are not supported with the `win-classic` platform theme.

> **4D 21.2 LTS does not evaluate `form-theme` queries.** On 21.2 (100711)
> a rule nested in `@media (form-theme: mac-classic)` never applied, while
> plain `prefers-color-scheme` rules did. Put rules an LTS project needs
> outside any `form-theme` query; theme queries are for 21 R2+ / 21 R3+
> only. Conversely, a project that keeps a 21.2 `compatibilityVersion` *is*
> drawn with Liquid Glass by 4D 21 R5 on macOS 26+ (`FORM theme` =
> `"LiquidGlass"` measured with 21 R5 100227 on macOS 27), so the same
> stylesheet serves both ([miyako/FMP_Tuition](https://github.com/miyako/FMP_Tuition)).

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


## Button Sizing for Liquid Glass

### The Problem

In Liquid Glass, push buttons have two visual variants based on height:

- **Regular variant** — square corners (shorter buttons)
- **Large variant** — rounded corners with Liquid Glass translucency (taller buttons)

The switch between these variants occurs at a **one-pixel threshold**. A button must be at least **27px high** to receive the rounded Liquid Glass appearance.

Many legacy forms use hardcoded button heights of 20px or 23px. These render as flat, square buttons under Liquid Glass, which looks inconsistent with the rest of the Tahoe UI.

### The Fix

Use CSS media queries in `styleSheets_mac.css` to set appropriate button heights per theme. Define height on **both** the class-only selector (`.default`) and the compound type+class selector (`button.default`):

```css
@media (form-theme: liquid-glass) {
    .default {
        height: 27px;
    }

    button.default {
        height: 27px;
    }
}

@media (form-theme: mac-classic) {
    .default {
        height: 23px;
    }

    button.default {
        height: 23px;
    }
}
```

**Why both selectors?** See "Matching quirk" in `../SKILL.md`: the class-only `.default` makes the rule apply reliably; the compound `button.default` is kept for when other object types also use the `default` class.

**This was discovered in practice**: a button with `"class": "default"` and no `height` in the form JSON rendered as a flat, square button because only `button.default` was defined in the CSS. Adding `.default` alongside it fixed it immediately.

### Mandatory Audit Scope: Every Button and Dropdown in Every Form

Control height is a project-wide concern, not a single-form concern. Before
declaring this migration done, enumerate every button **and** every
dropdown in **every** `form.4DForm` file in the project -- not just the
form you happen to be looking at, and not just the first control you
notice.

```
grep -rn '"type": "button"\|"type": "dropdown"' Project/Sources/Forms/ Project/Sources/TableForms/
```

For each button, check the enclosing object for a `height` (or `bottom`)
property and a `class` property. A button is only "done" once **both**:

1. `height`/`bottom` has been removed, and
2. `"class": "default"` (or the appropriate class) has been added.

**This was missed in practice**: a pass migrated the one button on the
first form, confirmed that no *other object* used the new class yet, and
stopped -- while five buttons on a second form kept a hardcoded
`height: 20`/`21` and rendered flat and square next to the one rounded
button.

**Rule:** "no other button uses this class yet" is not a stopping point --
it is a prompt to find every other button that should use it.

**Exclude from the height audit** buttons with `"style": "custom"` (no
native chrome, so the 27px threshold does not apply: coloured tiles,
toolbar icons) and `"display": false` hit areas laid over another object.
Listing them produces false positives. A custom button that paints
nothing or a grey pill under Liquid Glass is missing
`"borderStyle": "custom"` (`skills/4dform/references/objects/button.md`,
"Coloured buttons").

### Critical: CSS Specificity vs Form JSON

A property in the `.4DForm` JSON beats CSS ("Specificity" in `../SKILL.md`). For CSS-driven sizing to work:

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

Dropdown and popup menu controls (`"type": "dropdown"`) follow the **same 27px height threshold** as push buttons. A dropdown must be at least **27px high** to receive the rounded Liquid Glass appearance; at 26px or below it renders as a flat, square control.

Unlike buttons, dropdowns are usually **not** managed via CSS classes -- their height stays in the form JSON. Ensure every dropdown in the project has `"height": 27` (or greater), using the same project-wide grep as for buttons.

**This was missed in practice**: one dropdown was 26px while its sibling on the same form was 27px; one rendered with Liquid Glass styling and the other without.

### Sequences of Buttons

If a form contains multiple buttons in a row, ensure they all have **consistent heights**. A one-pixel difference can cause some buttons to render as square and others as rounded, creating a visually jarring mix.

### Fluent UI (Windows): Unverified Heights

The 27px threshold is a Liquid Glass fact. No equivalent threshold has
been verified for `fluent-ui`. Projects copying the macOS sheet into
`styleSheets_windows.css` with a 23px or 27px height have only been checked
on macOS. Until it is captured on Windows 11 with 4D 21 R2+, put the
Windows rule behind `@media (form-theme: fluent-ui)`, keep the height
equal to the existing Windows forms, and record "Fluent UI unverified"
in the PR description instead of asserting it works.

One en/ja demo (21 R5) used `fluent-ui` 32 px / `win-classic` 23 px
next to `liquid-glass` 27 px / `mac-classic` 23 px. The Windows values
are still unverified on Windows.

### Fluent UI (Windows): Enabling It

Fluent UI is opt-in. It is a project setting (Settings > Interface) or a
per-form JSON property, `"fluentUI": true` (absent = inherited from the
project; ignored on macOS). The project setting lives in `Settings/`,
which many repositories ignore: set the **form** property when the
project is shared (an attendee demo), so the choice travels with the
repository. The 4D blog (October 2025) says Fluent UI needs the Windows
App SDK (1.7.3) at runtime; without it the form falls back to the classic
theme with no error. Treat that as unverified until captured on Windows.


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
look explicit and reviewable. Behaviour details (the multiline
scroll-bar fallback, the numeric constant map, the padding interplay)
are owned by `4dform`:
`../4dform/references/objects/input.md`, "System Rounded".


## Runtime Theme Detection

`FORM theme` does not exist on 21.2 LTS. Code that must run on both (a
capture harness logging the active theme) can read it as
`Try(Formula from string("FORM theme").call())`: Null on 21.2, no error
raised, the theme name on 21 R3+.

The `FORM theme` command returns the current rendering mode as a string at runtime. Possible return values include:

| Value | Meaning |
|-------|---------|
| `"LiquidGlass"` | Liquid Glass is active (verified casing, 4D 21 R5 build 100189 on macOS 26) |
| `"classic"` | Classic rendering |

Use this when you need to adjust behaviour programmatically beyond what CSS can handle — for example, dynamically setting meta-source colours in listboxes, or keeping buttons resized in code at 27px or more: `$height:=(FORM theme="LiquidGlass") ? 27 : $classicHeight`.

`FORM theme` returns `""` outside a form context (e.g. in a startup method before the form is open). Call it from the form or a `CALL FORM` callback.

Code that resizes controls must re-apply the same minimums after a theme switch. `OBJECT GET BEST SIZE` on an input under the System theme returned ~18px, shorter than the text line; clamp it (`$height:=($best<28) ? 28 : $best`).

```4d
If (FORM theme="LiquidGlass")
    // adjust programmatic styling for Liquid Glass
End if
```

> **Compare case-insensitively.** The value observed at runtime is
> `"LiquidGlass"` with both words capitalised; older notes and examples
> used `"liquidGlass"`. Verify the exact value on your build before
> relying on `=`.

> **Prefer CSS over runtime detection** whenever possible. CSS media queries are declarative, automatic, and require no method code.


## Anti-Patterns to Avoid

### ❌ Leaving `height` in the form JSON when using CSS

```json
"height": 20,
"class": "default"
```

**Why:** The JSON property overrides CSS. The button will remain 20px regardless of your CSS rules.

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

**Why:** This gives 27px on classic macOS too, where 23px is the standard button height. Always use media queries to set theme-appropriate values.

### ❌ Putting macOS-specific rules in `styleSheets.css`

```css
/* In styleSheets.css — WRONG */
@media (form-theme: liquid-glass) {
    button.default { height: 27px; }
}
```

**Why:** `liquid-glass` and `mac-classic` are macOS-only themes. Place them in `styleSheets_mac.css`. Similarly, `fluent-ui` and `win-classic` rules belong in `styleSheets_windows.css`. Cross-platform rules (e.g., `prefers-color-scheme`) belong in `styleSheets.css`.

### ❌ Inconsistent button heights in a button group

```json
"BtnOK":     { "type": "button", "height": 27 },
"BtnCancel": { "type": "button", "height": 26 }
```

**Why:** A one-pixel difference causes one button to render rounded and the other square under Liquid Glass. Always use the same class and let CSS set a consistent height.

### ❌ Forgetting the `class` property on buttons

Creating a CSS rule for `button.default` but not adding `"class": "default"` to the button in the form JSON. The rule will not match.

### ❌ Using only the compound `button.default` selector

```css
/* WRONG — may not match at runtime */
@media (form-theme: liquid-glass) {
    button.default { height: 27px; }
}
```

**Why:** the compound selector may not match at runtime ("Matching quirk" in `../SKILL.md`). Define height on **both** `.default` and `button.default`.

### ❌ Migrating only the first form/button you find

**Why:** Fixing one button and checking that no other object uses the class
*yet* leaves every other button (and dropdown) on every other form
unmigrated. Always grep `Project/Sources/Forms/` and
`Project/Sources/TableForms/` project-wide -- see "Mandatory Audit Scope"
above.

## Disabling Liquid Glass (Merged Applications Only)

For merged (engine-based) applications that need a transition period, add the `UIDesignRequiresCompatibility` key to the application's `Info.plist`:

```xml
<key>UIDesignRequiresCompatibility</key>
<true/>
```

This retains the classic visual style while you adapt interfaces. This key has **no effect** on 4D and 4D Server applications — they always use Liquid Glass on macOS 26+.


## Checklist

When adapting a 4D project for Liquid Glass:

- [ ] Ran `grep -rn '"type": "button"\|"type": "dropdown"' Project/Sources/Forms/ Project/Sources/TableForms/` and accounted for **every** result across **every** form — not just the form initially in scope
- [ ] `styleSheets_mac.css` exists in `Project/Sources/`
- [ ] `@media (form-theme: liquid-glass)` rule sets `height: 27px` for **both** `.default` and `button.default`
- [ ] `@media (form-theme: mac-classic)` rule sets `height: 23px` for **both** `.default` and `button.default`
- [ ] `style: custom` buttons and `display: false` hit areas left out of the height audit; coloured custom buttons carry `borderStyle: custom`
- [ ] All target buttons in `form.4DForm` have `"class"` assigned (e.g., `"default"`)
- [ ] `height` property removed from target buttons in `form.4DForm`
- [ ] `bottom` property removed from target buttons in `form.4DForm` (if present)
- [ ] Only `top`, `left`, `width` (or `right`) remain as positioning properties
- [ ] All buttons in a visual group use the same class for consistent rendering
- [ ] All dropdowns (`"type": "dropdown"`) have `"height": 27` or greater in the form JSON
- [ ] No `!important` used to override JSON-defined heights (remove from JSON instead)
- [ ] Radio buttons and checkboxes reviewed for spacing under Liquid Glass
- [ ] Combo boxes reviewed for background transparency under Liquid Glass
- [ ] macOS-specific rules are in `styleSheets_mac.css`, not `styleSheets.css`
- [ ] Windows-specific rules (if any) are in `styleSheets_windows.css`
