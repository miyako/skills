## technote-localise-4d-project
Localise the 4D demo project(s) under demo/ of a technote-localisation repository for the target language: the survey-and-plan checkpoint, which generic 4D skills to apply, headless verification with the repository's tools/tool4d.py, and how to split the commits. Use for any change to demo/**. Only applies in a 4D technote-localisation repository (one with a `technote.json` file at the root); do not use elsewhere.
Rules (extracted):
- Preserve each 4D file's line endings (they mix CRLF and LF); never convert in bulk.
- When tool4d is not available (e.g. the cloud agent), say clearly that the 4D code was not compiled. Headless previews and captures can help inspect layout, but do not prove real window flow or event behavior; use the appropriate `4dform` and `4dcli` checks and report what was not tested.
More: read_section("technote-localise-4d-project", id). Sections: 0-survey-first-then-make-a-plan-checkpoint, 1-git-hygiene, 2-verify-headlessly-with-tools-tool4d-py-when-available, 3-commit-when-requested
