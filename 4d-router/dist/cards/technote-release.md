## technote-release
Publish the localised PDF and the zipped 4D demo as a GitHub release. Use when the user asks to release, tag, or publish the localised technical note. Only applies in a 4D technote-localisation repository (one with a `technote.json` file at the root); do not use elsewhere.
Rules (extracted):
- > **Scope:** technote-localisation repositories only -- the repository root > has a `technote.json`. The `make` targets, `src/`, `figures/`, `demo/` and > `tools/` paths below belong to that template. In any other repository, > do not use this skill.
- Inspect the `make check`, `make`, and release target effects and required tools before execution. Run the checks and build in the isolated copy described below; do not overwrite existing outputs as a preflight.
- Check the PDF's page count and the zip's contents (`unzip -l`): no `Data/`, `DerivedData/` or `userPreferences.*`. Record the exact paths and hashes of the approved assets; do not publish other files merely because they match a wildcard.
- 7. Report the release URL and the asset sizes. Remove only temporary files created by this task after preserving needed evidence; do not delete a pre-existing `notes.md`.
More: read_section("technote-release", id). Sections: 
