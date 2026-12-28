## technote-localise-demo-data
Replace a demo's sample data (e.g. foreign cities and landmarks) with equivalents relevant to the target audience, sourced from Wikidata, and recompute every example number in the translated text and figures. Use only after the user agreed to localise the data. Only applies in a 4D technote-localisation repository (one with a `technote.json` file at the root); do not use elsewhere.
Rules (extracted):
- > **Scope:** technote-localisation repositories only -- the repository root > has a `technote.json`. The `make` targets, `src/`, `figures/`, `demo/` and > `tools/` paths below belong to that template. In any other repository, > do not use this skill; for generated per-language demo data, see > `demo-sample-data`.
- text ` ` blocks, the results tables and the counts. **Never change non-`text` code blocks:** `make check` will refuse.
More: read_section("technote-localise-demo-data", id). Sections: 1-understand-the-current-data, 2-agree-on-the-replacement-checkpoint, 3-fetch-from-wikidata, 4-write-the-data, 5-rewrite-the-examples-in-src-tgt-md-and-the-figures, 6-verify-and-optionally-commit
