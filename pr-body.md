Second round of findings from porting the Claris FileMaker sample 「バイクショップ店舗管理」 (app 0140) to a 4D 21.2 project, following #154.

## 4dform — pin the form's colorScheme (dark mode)

A form with hardcoded light fills but no form-level `colorScheme` follows the system appearance. On a dark-mode desktop the native widgets and default text colours render dark-appearance (white text, dark control fills) on top of the hardcoded light fills — white text on a white background, reported by the user as "the main menu has white font on white background". 4D 21.2 LTS honours `"colorScheme": "light"`: verified by A/B runtime captures (the same form renders broken without the pin and correct with it) and by pixel histograms of the header band (99.6% accent blue, 0 dark text pixels with the pin).

Also documents `fontColor` as a concrete invented-property example: it validates clean against the form schema and is silently ignored — the text colour property is `stroke`.

## 4dcatalog — 4D rewrites the catalog on every GUI open

Opening the project in the design environment re-serialises `catalog.4DCatalog` and `catalog_editor.json` (comments stripped, canonical formatting). Verified the element inventory is preserved by comparing the `(element, uuid)` multiset before/after. Consequence: don't keep documentation in catalog comments, and commit the canonical rewrite after the first GUI open.

## 4dlang — Check Syntax signature gaps (invisible to tool4d-lsp-stdio validate)

All three found when Check Syntax flagged a project that `tool4d-lsp-stdio validate` reported as clean:

- `$result:=DIALOG(...)` fails with 型が一致しません (no assignable return) — same class as the documented `CONFIRM` row; use the `OK` system variable.
- `LOG EVENT(Into system log; ...)` — the constant parses as an undefined variable; pass the numeric channel (`6` = stderr, the only one visible in tool4d runs).
- `FORM LOAD($forms[$i])` — a collection element passed straight to a typed parameter fails with type mismatch + missing parameter; copy into a typed local first.
