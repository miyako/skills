## technote-review-figures
Visually review and fix localised figures using contact sheets and per-label diagram layout overrides; route screenshots to technote-localise-screenshots. Use after translating figures/fig-NN.<tgt>.txt, when the user reports a figure problem, or before release. Only applies in a 4D technote-localisation repository (one with a `technote.json` file at the root); do not use elsewhere.
Rules (extracted):
- > **Scope:** technote-localisation repositories only -- the repository root > has a `technote.json`. The `make` targets, `src/`, `figures/`, `demo/` and > `tools/` paths below belong to that template. In any other repository, > do not use this skill.
More: read_section("technote-review-figures", id). Sections: 
