---
name: polish-ui-pass
description: >
  Ordered checklist for a visual polish pass on an existing 4D project:
  stylesheet split per platform, brand header band, typography classes,
  dark mode, Liquid Glass / Fluent UI control heights, fitted list boxes,
  callback-driven status lines, label fit in every UI language, and
  verification captures that do not disturb the user's desktop. Routes
  each step to the skill that owns it. Use when asked to polish, modernise
  the look of, or "make presentable" a 4D form or demo.
---

# UI Polish Pass

This skill only orders the work and routes it. The owning skill holds the
rules. Polish comes **after** the code works: never restyle and
change behaviour in the same commit.

## Order

| # | Step | Owner |
|---|---|---|
| 1 | Survey: form list, existing stylesheets, hard-coded colours and heights, window sizing; which colours are the demo's subject (exempt) | `4dform`, `4dcss` |
| 2 | Localise first (strings to XLIFF), so later layout is checked with real label lengths | `4dlocalise` |
| 2a | Review fake buttons (hidden button over a rectangle and a label) for safe conversion; preserve externally referenced objects and ambiguous matches. Review per-object fonts for missing glyphs (e.g. CJK in Lucida Grande) and change them only when their effects are understood | `4dform` (`scripts/fake_buttons.py`), `4dcss` ("Fonts") |
| 3 | Stylesheet split: brand and typography in `styleSheets.css`; control heights per theme in `styleSheets_mac.css` / `styleSheets_windows.css` | `4dcss` |
| 4 | Header band and background: full-bleed, `rightMargin: 0` when a band spans the form | [`4dform` concepts](../4dform/references/form-concepts.md) |
| 5 | Dark mode: every custom colour has a `prefers-color-scheme: dark` pair, unless every form pins `colorScheme` (demos: `demo-presentation`, "Appearance"); review JSON `fill`/`stroke` and styled-text colours that override classes, preserving intentional or referenced values | [`4dcss` dark mode](../4dcss/references/dark-mode.md) |
| 6 | Control heights: buttons and dropdowns ≥ 27 px under Liquid Glass; Fluent UI opt-in (`"fluentUI": true` on shared forms) and not verified (say so). Heights set in code must hold after every theme switch (best-size inputs shrank to ~18 px) | [`4dcss` form themes](../4dcss/references/form-themes.md) |
| 7 | Layout: alignment grid, spacing, no overlaps | [`4dform` layout](../4dform/references/layout.md) |
| 8 | List boxes: defaults, or the fitted exception for a fixed window | [`4dform` list boxes](../4dform/references/objects/listbox.md) |
| 9 | Status and feedback: callback-fed status lines, disabled actions until ready | [`4dform` async UI](../4dform/references/async-ui.md) |
| 10 | Verify: render every form in every UI language, light and dark | below |

## Values That Worked (demo, 4D 21)

* Header band: light `#0F3D6E`, dark `#12263D`; title `#FFFFFF` /
  `#F2F6FB`; subtitle `#C9DCF2` / `#9DB7D5`.
* Feature-prefixed typography classes in `styleSheets.css` (e.g.
  `<prefix>HeaderTitle` 22 px bold, `<prefix>HeaderSubtitle` 13 px,
  `<prefix>Query` 15 px, `<prefix>Caption` 12 px) instead of per-object fonts; colours only inside the
  `prefers-color-scheme` blocks.
* List box class: `alternateFill: automaticAlternate`, transparent grid
  lines, `verticalAlign: middle`.
* Button heights per theme: [`4dcss` form themes](../4dcss/references/form-themes.md); the
  Windows values there are unverified.
* Semantic colour classes in `styleSheets.css` with dark overrides
  (`brand`, `muted`, `panel`); platform sheets hold only fonts and
  heights. A brand blue `#289FE8` became `#5CB8FF` in dark mode for
  contrast.
* Theme swatch buttons (a button that switches to a theme) mirror that
  theme: same fill, border and corner radius (e.g. 8 / 4 / 14 px), so the
  button previews the result. Coloured buttons need `style` and
  `borderStyle` both `custom` ([`4dform` buttons](../4dform/references/objects/button.md)).

## Japanese Label Fit

Each Japanese glyph is about one font size wide, whatever the word. Budget
`width ≥ characters × fontSize + horizontal padding` for a Japanese label,
button or tab, and check the English width separately. Measure in a
runtime capture.

## Exemption: colours that are the feature

"No hard-coded colours" is for the product's own chrome. When a demo
exists to show colour APIs (`OBJECT SET RGB COLORS`, coloured buttons,
themes set in code), those colours are the subject: keep them in the
form JSON and code, and move only the surrounding chrome to CSS.

## Verify

1. `fourdform` quick preview and the 4dform done-gate for structure.
2. Real rendering with 4D in the background, captured by window ID with
   no clicks or keystrokes, selecting only the PID you started
   ([`4dcli` shared desktop](../4dcli/references/shared-desktop.md)). Never quit 4D by app name
   or path: the user may have their own 4D open.
3. For each intended UI language (for example en and ja): no truncated labels, no clipped
   buttons, no horizontal list-box scroll bar.
4. Light and dark appearance (only the pinned one when forms pin `colorScheme`):
   on macOS, switch in-process with `SET APPLICATION COLOR SCHEME("light")`
   and `SET APPLICATION COLOR SCHEME("dark")` without changing the host
   desktop appearance, closing and reopening each form window after switching
   so `@media (prefers-color-scheme)` rules re-evaluate
   ([`4dcss` dark mode](../4dcss/references/dark-mode.md#in-process-verification-with-set-application-color-scheme)).
5. Exercise at least one interactive path per changed form -- a launcher
   button that opens a browser form, a save, a dropdown pick. A clean
   capture proves layout, not wiring: a button missing `"events"` in its
   form JSON renders identically and only fails on click (see `4dform`,
   "Object Method Wiring"). For actions that change data or trigger external
   effects, use authorized disposable data and obtain approval first.
6. Write down what you could not verify (Windows / Fluent UI; `Common*`
   strings on a Japanese OS; or any appearance not exercised via
   `SET APPLICATION COLOR SCHEME` + window reopen) with the work or in an
   existing PR.
   Do not claim it.

## Checklist

- [ ] Behaviour unchanged; polish in separate commits
- [ ] Hard-coded colours and button heights reviewed; intentional values preserved
- [ ] Every custom colour has a dark-mode value, unless the forms pin `colorScheme`
- [ ] Fake buttons and localised-text fonts reviewed; ambiguous or externally referenced objects preserved
- [ ] Every form captured in each UI language, light and dark (or the pinned scheme only)
- [ ] At least one interactive path exercised per changed form (capture alone does not prove wiring)
- [ ] Unverified platforms recorded with the work or in an existing PR
