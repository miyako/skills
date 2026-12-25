---
name: technote-apply-glossary
description: >
  Change a term or proper noun consistently across the glossary, the
  translated text and the figure label files. Use when the user changes
  terminology or asks to make wording consistent. Only applies in a 4D
  technote-localisation repository (one with a `technote.json` file at the root); do not use
  elsewhere.
---

# Apply a glossary change

> **Scope:** technote-localisation repositories only -- the repository root
> has a `technote.json`. The `make` targets, `src/`, `figures/`, `demo/` and
> `tools/` paths below belong to that template. In any other repository,
> do not use this skill.

1. Re-read `glossary.md` (the user may have edited it). If the request is
   only to commit the existing glossary, do not edit it or other files;
   review the index, commit only the requested changes, and stop.
2. Otherwise update or add the row: `| English | <tgt> | Notes |`.
3. Find the occurrences of the old term. Set `OLD` to the nonempty literal
   term and `TGT` to the target language identifier; inspect the paths first.
   For example, when matching figure-label files exist:
   ```sh
   grep -nF -- "$OLD" "src/${TGT}.md" figures/*."${TGT}".txt
   ```
   A missing file or failed search needs investigation; a no-match exit
   status is not a successful validation of the replacement.
   Also check inflected or compound forms. For Japanese, the term inside longer compounds: e.g. 観光地 inside
   観光地名. Report the counts per file to the user.
4. Replace only after confirmation. Respect the context: don't change code blocks, inline code or quoted UI strings
   that must match the demo. Show any ambiguous cases to the user instead of replacing them.
5. If figure labels changed: preserve existing generated artifacts first,
   inspect the targets' output paths, then run `make figures` and
   `make review FIGS="…"` for the affected figures (labels may now be longer).
6. Run `make`. If the user requested a commit, review the index and include
   only the intended changes, for example "Glossary: <old> → <new>". Do not
   include unrelated staged work.
