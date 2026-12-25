---
name: technote-localise-4d-project
description: >
  Localise the 4D demo project(s) under demo/ of a technote-localisation
  repository for the target language: the survey-and-plan checkpoint,
  which generic 4D skills to apply, headless verification with the
  repository's tools/tool4d.py, and how to split the commits. Use for any
  change to demo/**. Only applies in a 4D technote-localisation repository
  (one with a `technote.json` file at the root); do not use elsewhere.
---

# Localise the 4D demo project

> **Scope:** technote-localisation repositories only -- the repository root
> has a `technote.json`. The `demo/`, `tools/` and `make` paths belong
> to that repository structure. Elsewhere, use the
> generic 4D skills directly.

This skill is the technote-specific wrapper. The 4D know-how lives in the
generic skills, which apply to `demo/**`:

| Topic | Skill |
|---|---|
| XLIFF, `:xliff:`, `Localized string`, names that follow the UI language | `4dlocalise` |
| Startup / splash window and documented blocking or non-blocking dialog flows | `4dstartup` |
| `C_*` → `var` / `#DECLARE`, deprecated commands | `4dmodernise` |
| Method visibility | `4dmethods` |
| List box defaults, form JSON | `4dform` |
| Stylesheets, dark mode, Liquid Glass | `4dcss` |
| `menus.json`, `.gitignore`, version, token suffixes | `4dproject` |
| `.4dm` syntax | `4dlsp` |

## 0. Survey first, then make a plan (checkpoint)

Survey the project as described in "Survey first" in
`skills/4dlocalise/SKILL.md` (forms and their strings, user-facing strings in
code, per-language fields in `catalog.4DCatalog`, `On Startup` /
`On Server Startup` and any chained `DIALOG` calls). Present the plan and
ask about: scope (UI labels only, or data and messages too), languages,
new attributes (e.g. `nameJA`), whether displayed names should follow the
UI language, and whether to track `Settings/` in git.

## 1. Git hygiene

* The template's `.gitignore` excludes `demo/*/Data/`, `userPreferences.*/`,
  `Project/DerivedData/` and `Logs/`; compare with the canonical list in
  `skills/4dproject/SKILL.md`. Review changes before adding ignore rules;
  preserve tracked files and intentional project-specific choices.
* Preserve each 4D file's line endings (they mix CRLF and LF); never convert
  in bulk.

## 2. Verify headlessly with `tools/tool4d.py` (when available)

The template's `tools/tool4d.py` is intended to run tool4d on a temporary
copy of the project. Inspect the target repository's actual script and
output paths before running it; a project copy is not a sandbox and code can
still access external files or services. Run only reviewed and authorized
tests on appropriate data:

```sh
python tools/tool4d.py demo/<Name> --compile           # full compile: expect success true, no errors
python tools/tool4d.py demo/<Name> test.4dm [--data]   # run a custom test method
```

* Check individual `.4dm` files with `4dlsp` while editing; use `--compile`
  for a whole-project compile before committing (see "Syntax checking vs
  running code" in `skills/4dlsp/SKILL.md`).
* A test method can write results to a new, task-owned file in an authorized
  temporary package, then call `QUIT 4D`. Check that the output path is absent
  and that this is the isolated run, not an existing project or data file.
  Useful tests: the XLIFF test in `skills/4dlocalise/SKILL.md`, the
  `orderBy` test in `skills/4dlocalise/references/language-attributes.md`,
  and a data import with `--data` (check counts and that new fields are
  filled).
* When tool4d is not available (e.g. the cloud agent), say clearly that the
  4D code was not compiled. Headless previews and captures can help inspect
  layout, but do not prove real window flow or event behavior; use the
  appropriate `4dform` and `4dcli` checks and report what was not tested.

## 3. Commit when requested

Commit each concern separately -- XLIFF, attributes, startup UX, data -- with
messages that explain the user-visible effect.
