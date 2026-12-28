---
name: technote-release
description: >
  Publish the localised PDF and the zipped 4D demo as a GitHub release.
  Use when the user asks to release, tag, or publish the localised
  technical note. Only applies in a 4D technote-localisation repository
  (one with a `technote.json` file at the root); do not use elsewhere.
---

# Release the localised technical note

> **Scope:** technote-localisation repositories only -- the repository root
> has a `technote.json`. The `make` targets, `src/`, `figures/`, `demo/` and
> `tools/` paths below belong to that template. In any other repository,
> do not use this skill.

These releases distribute a PDF and demo, not an installable component.
Use prefix-free tags in the examples below; this does not establish
Dependency manager compatibility. For component distribution, route through
[`4dproject`](../4dproject/SKILL.md) to its component release reference,
including the separate **Follow 4D version** rule.

1. **Preconditions:**
   - Inspect the `make check`, `make`, and release target effects and required
     tools before execution. Run the checks and build in the isolated copy
     described below; do not overwrite existing outputs as a preflight.
   - `git status` is clean (`make demo-zip` archives **committed** files only: `git archive HEAD:demo/<Name>`).
   - Uncommitted changes: list them and ask whether to commit them or leave them out. Deletions count too.
2. **README:** if `README.md` is still the template's usage guide, review the
   proposed replacement from `.github/templates/README.technote.md` before
   changing it; preserve any existing content that is still needed. Fill in
   every `{{PLACEHOLDER}}` from real data and remove template comments.
   `{{RELEASE_URL}}` is `https://github.com/<owner>/<repo>/releases/tag/<tag>`,
   or use `releases/latest/download/<file>` links. Commit only authorized
   release-preparation changes.
3. **Merge first** if the work is on a branch and the authorized release
   requires the default branch. Obtain authorization separately before
   pushing, opening a PR or merging; a release request alone does not
   authorize these operations.
4. **Confirm with the user (checkpoint):**
   - the README
   - the tag (e.g. `1.0.0`, with no leading `v`)
   - the release title (e.g. the translated document title)
   - the notes: a short description in the target language and/or English, plus what is included
   - the assets: `build/<stem>_<tgt>.pdf` and `build/<Name>.zip` for each project in `demo/`
5. **Build from a clean isolated copy of the exact authorized release commit.**
   Before running the targets, inspect their effects and ensure required tools
   are available. Preserve existing build outputs and independently back up
   irreplaceable results outside disposable worktrees; do not run `make clean`
   against the user's working tree. In the fresh copy:
   ```sh
   make check
   make
   make release-assets
   ```
   Check the PDF's page count and the zip's contents (`unzip -l`): no `Data/`, `DerivedData/` or
   `userPreferences.*`. Record the exact paths and hashes of the approved
   assets; do not publish other files merely because they match a wildcard.
6. **Publish only after explicit authorization.** Confirm the destination
   repository, exact commit and unused tag; do not overwrite an existing
   tag or release. For one PDF and one ZIP, set `TAG`, `PDF`, `ZIP`,
   `NOTES` and `COMMIT` to the reviewed values; ensure `REMOTE` and `REPO`
   identify the same authorized destination:
   ```sh
   git tag "$TAG" "$COMMIT" &&
   git push "$REMOTE" "refs/tags/$TAG:refs/tags/$TAG" &&
   gh release create "$TAG" "$PDF" "$ZIP" --repo "$REPO" --title "…" --notes-file "$NOTES"
   ```
   For additional projects, pass each reviewed ZIP explicitly.
   If a step fails, inspect the local tag and remote state before retrying;
   a failed push can leave the newly created local tag in place.
   Before relying on automated builds, inspect the destination's
   `.github/workflows/release.yml`: the original technote template triggers
   only on `v*` tags. For prefix-free tags, update that filter to match the
   chosen tag convention, or use its manual dispatch with the existing tag.
   Do not assume pushing `1.0.0` triggers an unchanged template workflow.
   In the cloud agent, without permission to create releases: push the tag only if allowed, otherwise ask the user
   to push it. The matching tag trigger or manual dispatch then builds the assets on Linux and attaches them. Tell the user that
   the Linux fonts differ from a macOS build.
7. Report the release URL and the asset sizes. Remove only temporary files
   created by this task after preserving needed evidence; do not delete a
   pre-existing `notes.md`.
