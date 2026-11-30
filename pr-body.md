Findings from porting the Claris FileMaker sample 「アパレル顧客管理」 (app0130, by 株式会社スプラッシュ) to a 4D 21.2 project, following the app 0140 round.

Repo: https://github.com/miyako/FMP_ApparelCustomers

## 4dtools — fmp2json/fmp2sqlite are missing from the published release

`4dtools/SKILL.md` lists `fmp2json` / `fmp2sqlite` among the release assets and `4dfmp12` depends on them, but the latest published release (`v0.1.0`, 2026-11-08) ships **no fmptools assets** — verified against the GitHub API asset list (xmllint, boon, jq, tool4d-lsp-stdio, fourdform, 4d-language-*, 4d-catalog-diagram, xsltproc only). Provisioning for a fresh project fails and has to fall back to copying binaries from an earlier project's `tools/4dfmp12/`. This PR adds a dated caveat with the asset-presence check; the real fix is publishing the fmptools build in the next release workflow run.

## 4dfmp12 — two record-dump traps (Limitations additions)

Both found on app0130 and verified programmatically across all 15 child rows:

- **FK/reference columns may not store the related primary key verbatim.** 購入.顧客外部キー holds the related customer's UUID with every hex letter `[A-F]` and the dashes stripped (digits only): `CBF9579B-CB11-43BD-813A-CE65A5238713` → `95791143813655238713`. A port that joins on the raw value silently loses every relationship. The added note says to re-derive the rule from the parent rows, assert every child row resolves, and keep the original token in a provenance column (the port keeps `fmCustomerKey` next to the resolved longint FK, and its headless test re-asserts the rule on all rows).
- **Container columns are not extracted** — the dump holds the internal reference token (`0A`, `08`), not the picture. The note says to port such columns as empty picture/blob fields and record that in the port notes.

## Not submitted (already covered by the skillset)

- `Else if` is a syntax error in 4D — already in `4dlang/references/pitfalls.md`.
- `multiline: "wordwrap"` fails the form schema (only `yes`/`no`/`automatic`) — already in `4dform/references/objects/input.md`.
- `End for each ($v)` trailer rejection inside a project — already in `4dlang/references/pitfalls.md`.
