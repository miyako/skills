## 4dcss
4D form stylesheets: styleSheets.css / styleSheets_mac.css / styleSheets_windows.css and the form "css" property, 4D CSS syntax and specificity (form JSON normally beats CSS), class assignment, dark mode with pr …
Rules (extracted):
- Prefer a reviewed move over using `!important` to override a JSON value. Do not remove an intentional per-object override merely to make a class win.
- Use the property names and value formats in 4D's form-object property reference. Do not assume that browser CSS properties or units are valid in 4D stylesheets.
- A CSS class for a `roundedBevel` button must set `textAlign: center` and an explicit `fontSize`; without `fontSize` the property list shows `0` and a runtime error follows.
- Do not use Lucida Grande or other Latin-only fonts for text that may be localised: it has no CJK glyphs, so Japanese falls back to a mismatched font. Several older demos set it on every object.
- Inspect forms that can be affected by a shared rule, including outside the requested edit scope; shared appearance rules can have project-wide effects. Do not expand edits beyond the authorized scope.
Routes (extracted):
- Task involves -> Open
- Dark mode, hardcoded colours, `automatic`, listbox row colours, meta-source colours -> `references/dark-mode.md`
- Liquid Glass, Fluent UI, button/dropdown heights, `form-theme`, `FORM theme` -> `references/form-themes.md`
- Where to put a rule, specificity, syntax, what CSS cannot do -> this file
More: read_section("4dcss", id). Sections: scope, route-table, stylesheet-files, syntax, specificity-critical, what-stays-in-json, fonts, limits, verification. Reference files: references/dark-mode.md, references/form-themes.md
