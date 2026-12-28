## 4dlocalise
Localise a 4D project with XLIFF: Resources/<lang>.lproj/*.xlf files, :xliff: references in menus.json and .4DForm JSON, Localized string in .4dm code (Get localized string before 20 R7), ID-based vs object-name …
Rules (extracted):
- For an application whose approved choices are Japanese and English, this example selects Japanese for a Japanese OS and English otherwise. Do not replace an existing startup method or discard other supported languages; adapt the fallback to the application's requirements.
- File names carry a capitalised language suffix: `{name}{LANG}.xlf` (`menuEN.xlf`, never `menu.xlf`). Use the `.xlf` extension (files named `.xliff` were observed to be ignored).
- Window titles set in code** (`Open form window`, `SET WINDOW TITLE`) are user-visible strings too. A "find my window by title" reuse loop (`4dstartup`) must compare with the *localised* title.
- Collections built with `Localized string` for drop-downs and tabs must be rebuilt after the switch; keep the selected `index` and restore it.
- ID-based vs object-name-based -- never mix them in one `<group>`.**
Routes (extracted):
- Task involves -> Open
- Finding the strings to replace in `menus.json`, forms, `.4dm` -> `references/what-to-localise.md`
- Names/labels stored per language in the data -> `references/language-attributes.md`
- Status/category values stored as text and shown in lists, drop-downs, searches -> `references/stored-enumerations.md`
- UI text (descriptions, help, styled text) read from a table instead of the project -> `references/data-text-migration.md`
- Migrating legacy `tips.json` tooltip references -> `references/tips-migration.md`
More: read_section("4dlocalise", id). Sections: scope, route-table, survey-first, files, referencing-strings, switching-language-at-runtime, xliff-rules, id-naming, generating-xliff, verification, checklist. Reference files: references/data-text-migration.md, references/japanese.md, references/language-attributes.md, references/stored-enumerations.md, references/tips-migration.md, references/web-pages.md, references/what-to-localise.md
