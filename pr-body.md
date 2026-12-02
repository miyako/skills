Third round of findings from porting the Claris FileMaker sample 「不動産管理」 (app 0126) to a 4D 21.2 project, following #155.

## 4dorda — empty text round-trips as NULL through the datastore

Assigning `""` to a text attribute and `.save()`ing stores NULL: the in-memory entity shows `""` (`Value type`=2, not Null), but a fresh read from the data file returns Null. This mirrors the FileMaker dump semantics, where empty fields are absent keys — so the port's `NzText` guard on every display path is not paranoia, it is required. Verified empirically: new entity with `title:=""` → in-memory `isNull=False`, reloaded via `ds.Invoices.get($id)` → `isNull=True`.

Beware the ORDA entity cache when verifying this: `ds.X.all().first()` immediately after a save can return the *same* entity object with the in-memory value, so a read-back that looks non-Null proves nothing about disk. Use `ds.X.get($id)` on a fresh read (or `CLEAR ENTITY SELECTION`) before asserting storage semantics. Measured on 21.2 LTS (100695).

## 4dlang — `Floor()` and `Integer()` do not exist

Both parse as calls to a project method of that name: `tool4d-lsp-stdio validate` reports a bare `Syntax error` on the line, hover finds nothing, and a GUI run stops on a modal error dialog. Truncation toward zero is `Int($x)` — for positive amounts (fee rounding `Int((rent*feeRate)/100)*100`, summing invoice lines) this equals floor; round half away from zero with `Round($x; 0)`. Hit on real data in the 0126 port (fee rounding and invoice-totals summing). Measured on 21.2 LTS (100695).

## 4dcli — GUI captures hang silently on runtime errors; SIGTERM doesn't kill 4D

- A runtime error inside a form's On Load chain (here: NULL `sentDate` passed to `FormatDateJP($day : Date)` → `[54] Argument types are incompatible`) surfaces in GUI 4D as a modal error dialog. The `dialog_screenshot` capture then hangs indefinitely with **zero bytes on stdout** — indistinguishable from a slow startup. Diagnosis recipe: instrument the suspect form method with `LOG EVENT(Into system standard outputs; ...)` markers, re-run the capture with `timeout -k 5 90`, and read which marker never prints; then run the suspect method headless (it was a pure function here) to get the exact error code.
- Corollary: GUI-mode `4D` **ignores `SIGTERM`** — `timeout 90` alone expired without killing the process; only `timeout -k 5 90` (follow-up SIGKILL) terminated it. Cost: dirty journal / possible data-file corruption — acceptable only when data is reproducible from seed (re-seed and re-run Test_All afterwards; done here, PASS).

Also: `tool4d` auto-dismisses `DIALOG` so On Load never fires in headless mode — a probe form opened via `dialog_screenshot` under tool4d executes nothing and prints nothing. On Load logic can only be exercised in full GUI 4D (or via the `FORM LOAD` pattern).

## 4dfmp12 — fmp2json rows are keyed objects; Shift-JIS zip extraction

- `fmp2json` rows are keyed objects `{column: value}`, not positional arrays aligned with `columns`. Iterating keys avoids column/record misalignment entirely.
- `.fmp12` files are zip containers whose member names may be Shift-JIS-encoded: `unzip` fails with `Illegal byte sequence` on macOS. Extract with Python `zipfile` + `name.encode('cp437').decode('shift-jis')`.
- Claris jpapps sample apps live at `https://content.claris.com/jpapps/<NNNN>`; the download delivers the source as `app<NNNN>.bin` (the `.fmp12` under a generic name).

## 4dform — with margins 0 and no full-bleed background, the canvas shrinks to the content

The `rightMargin`/`bottomMargin` row already documented the unpainted-strip direction; the 0126 port hit the converse: five list forms declared 1000×660 windows but, with margins 0 and no background rectangle, the canvas shrank to the rightmost/bottommost object extent (980×636) — the window showed unpainted black strips right/bottom and edge buttons appeared to touch the window frame (user-reported). Fix: a full-bleed background rectangle on **page 0** (visible on all pages, multi-tab forms included) plus a generator-side `>=20px` inset assertion for every other object. Also pins `"colorScheme": "light"` on every form of the light-only design (same white-on-white failure mode as the 0140 round, re-confirmed by user report on a dark-mode desktop).
