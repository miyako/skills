## demo-launcher
A launcher form for a 4D demo that shows several forms or variants: one button per demo form, a "side by side" button that places windows from Screen width, an in-app language toggle that closes and reopens ever …
Rules (extracted):
- 1. In the launcher's form method, collect each task-owned demo window (form name and rect) and close it with `CALL FORM($window; Formula(CANCEL))` only after preserving or explicitly resolving unsaved changes. Do not identify ownership by localized title alone: titles can collide.
- The toggle's current index comes from `Get database localization(Current localization)="ja@"` (pass the constant explicitly). Every string on the launcher, the demo forms and the menus must use **project** XLIFF IDs: built-in `Common*` IDs do not follow the switch (`4dlocalise`).
More: read_section("demo-launcher", id). Sections: related, layout, methods, smoke-test, checklist
