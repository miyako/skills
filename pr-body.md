Findings from porting the Claris FileMaker sample 「アパレル顧客管理」 (app0130, by 株式会社スプラッシュ) to a 4D 21.2 project, following the app 0140 round.

Repo: https://github.com/miyako/FMP_ApparelCustomers

## 4dtools — fmp2json/fmp2sqlite are missing from the published release

`4dtools/SKILL.md` lists `fmp2json` / `fmp2sqlite` among the release assets and `4dfmp12` depends on them, but the latest published release (`v0.1.0`, 2026-11-08) ships **no fmptools assets** — verified against the GitHub API asset list (xmllint, boon, jq, tool4d-lsp-stdio, fourdform, 4d-language-*, 4d-catalog-diagram, xsltproc only). Provisioning for a fresh project fails and has to fall back to copying binaries from an earlier project's `tools/4dfmp12/`. This PR adds a dated caveat with the asset-presence check; the real fix is publishing the fmptools build in the next release workflow run.

## 4dfmp12 — two record-dump traps (Limitations additions)

Both found on app0130 and verified programmatically across all 15 child rows:

- **FK/reference columns may not store the related primary key verbatim.** 購入.顧客外部キー holds the related customer's UUID with every hex letter `[A-F]` and the dashes stripped (digits only): `CBF9579B-CB11-43BD-813A-CE65A5238713` → `95791143813655238713`. A port that joins on the raw value silently loses every relationship. The added note says to re-derive the rule from the parent rows, assert every child row resolves, and keep the original token in a provenance column (the port keeps `fmCustomerKey` next to the resolved longint FK, and its headless test re-asserts the rule on all rows).
- **Container columns are not extracted** — the dump holds the internal reference token (`0A`, `08`), not the picture. The note says to port such columns as empty picture/blob fields and record that in the port notes. Follow-up on app0130: the payloads are recoverable in principle — the .fmp12 embeds the three 478×640 JPEGs in a chunked blob store (4096-byte blocks, up to four 1000-byte sub-chunks per block, each prefixed `07 <idx> 03 e8`, with the MAIN image stream, an XOR-obfuscated FNAM filename stream and metadata atoms interleaved). The per-chunk stream identity is not decoded yet, so the limitation note stands; partial reverse-engineering notes are in the port repo's `docs/PORT_NOTES.md`.

## 4dlang — `throw("message")` is a compiled-mode type error (pitfalls row)

`throw` has no single-Text form: the signature is `throw ( errorCode {; description } )` or `throw ( errorObj )`. `throw("SeedData: … failed")` passes `tool4d-lsp-stdio check-syntax` with 0 diagnostics, while the IDE's 構文チェック flags every call site with タイプが一致しません (4D 21.2 LTS 100695). The trap bites precisely where tests don't look — the failure branches of seed/test methods are where a runtime `throw` fires, and an interpreted run never reaches them. Added to `4dlang/references/pitfalls.md` with the offline signature lookup (`4D.app/Contents/Resources/ja.lproj/syntaxJA.json`, key `_command_/throw`).

## 4dlsp — headless compiled-mode gate with `Compile project` (SKILL.md addition)

The skill already documents that `validate`/`check-syntax` are interpreter-grade, but its advice for compiled-mode checking was "compile in 4D Developer and read the compiler error file". app0130 produced a measured headless recipe, now in `4dlsp/SKILL.md` ("Compiling headless with `Compile project`"):

- `Compile project()` in a startup method runs the full type checker with no GUI and no error-file setting; verdict in `$status.success`, per-error objects in `$status.errors` (property set varies — no `.file` for project methods — so dump each with `JSON Stringify`).
- Drive it with the **full 4D binary**, not tool4d: tool4d intercepts the compiler's progress `MESSAGE` and aborts the method even under `MESSAGES OFF` — this corrects the existing "needs `tool4d` or 4D" sentence.
- Write the verdict to a file (the full binary does not reliably wire `LOG EVENT` to stdout) and kill the 4D process afterwards: `QUIT 4D` hangs in a `--startup-method` context and the instance keeps the data file locked, which then blocks every other headless run against that data file.
- A full pass takes a few minutes; the gate catches what the LSP passes (`throw("text")`, `CONFIRM(...)#1`, …). Validate the gate with a negative control before trusting clean results — done on app0130 (reintroduced broken `throw` → `success: false` with the same message the IDE reported).

## Not submitted (already covered by the skillset)

- `Else if` is a syntax error in 4D — already in `4dlang/references/pitfalls.md`.
- `multiline: "wordwrap"` fails the form schema (only `yes`/`no`/`automatic`) — already in `4dform/references/objects/input.md`.
- `End for each ($v)` trailer rejection inside a project — already in `4dlang/references/pitfalls.md`.
- `CONFIRM` has no return value (the `CONFIRM(...)#1` variant of it) — already at `4dlang/references/pitfalls.md` rows `CONFIRM has no return value` / `Form cancelled`.
- Auto-sized forms take their size from the rightmost/bottommost object edge plus `rightMargin`/`bottomMargin`, and `Open form window` sizes the outer rect to that form size (verified with a `GET WINDOW RECT` probe) — already in `4dform/references/form-concepts.md`; the port only had to apply it (margins 0 → 20 on the two list forms).
