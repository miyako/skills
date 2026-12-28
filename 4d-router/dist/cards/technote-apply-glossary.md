## technote-apply-glossary
Change a term or proper noun consistently across the glossary, the translated text and the figure label files. Use when the user changes terminology or asks to make wording consistent. Only applies in a 4D technote-localisation repository (one with a `technote.json` file at the root); do not use elsewhere.
Rules (extracted):
- > **Scope:** technote-localisation repositories only -- the repository root > has a `technote.json`. The `make` targets, `src/`, `figures/`, `demo/` and > `tools/` paths below belong to that template. In any other repository, > do not use this skill.
- 1. Re-read `glossary.md` (the user may have edited it). If the request is only to commit the existing glossary, do not edit it or other files; review the index, commit only the requested changes, and stop.
- 4. Replace only after confirmation. Respect the context: don't change code blocks, inline code or quoted UI strings that must match the demo. Show any ambiguous cases to the user instead of replacing them.
- 6. Run `make`. If the user requested a commit, review the index and include only the intended changes, for example "Glossary: <old> → <new>". Do not include unrelated staged work.
More: read_section("technote-apply-glossary", id). Sections: 
