---
name: 4dproject
description: >
  Work with a 4D project as a whole: the .4DProject file (compatibilityVersion,
  tokenizedText), detecting the 4D version a project targets, the rules for
  command/constant token suffixes (:C123, :K12:34) in .4dm code, the project
  folder layout and boilerplate files (folders.json, menus.json, roles.json,
  catalog_editor.json), menus.json standard actions, and the canonical
  .gitignore for 4D projects, component release version/tag conventions
  for the Dependency manager, installing and staging a component in a host
  project, and triage of hosted-CI (GitHub Actions) release-pipeline
  failures in 4D component repositories.
---

# 4D Project

## Scope

This skill owns project-level knowledge that every other 4D skill relies on:

* the `.4DProject` file itself -- the JSON anchor that identifies a project
* **4D version detection** from `compatibilityVersion` (other skills link here)
* **token suffix rules** for `.4dm` code (other skills link here)
* the canonical **`.gitignore`** for a 4D project
* project layout and boilerplate files -- `references/layout.md`
* `menus.json` standard actions vs method wrappers -- `references/menus.md`
* component release versions, prefix-free Git tags and the Dependency manager's
  **Follow 4D version** rule -- `references/component-releases.md`
* declaring, installing and staging a component dependency in a host project
  (`dependencies.json` descriptor, Dependency manager, `Components/` load
  priority, headless `tool4d` and its package-manager warning) --
  `references/dependencies.md`; for the LSP's expected unknown-component-class
  diagnostics see `4dlsp`
* staging declared dependencies for tool4d -- see `4dcomponents`
* hosted CI release-pipeline failures (zero-job workflow-file rejection,
  retired runner labels, cross-job artifact/evidence portability, PR creation
  permission, force-push lease rejection, Windows-runner gaps) --
  `references/hosted-ci-failures.md`

### Not in this skill

| Topic | Skill |
|---|---|
| `catalog.4DCatalog` | `4dcatalog` |
| `.4DForm` | `4dform` |
| `.4DSettings` | `4dsettings` |
| `.4dm` validation / code intelligence | `4dlsp` |
| method attributes (`//%attributes`, invisible) | `4dmethods` |
| `C_*` → `var`/`#DECLARE`, deprecated commands | `4dmodernise` |
| XLIFF / `Localized string` | `4dlocalise` |

## Route Table

| Task involves | Open |
|---|---|
| Creating a project, the folder tree, `folders.json`, `roles.json`, `catalog_editor.json`, default `menus.json` | `references/layout.md` |
| Adding/changing menu items, replacing `m_Quit`-style wrappers with `"action"` | `references/menus.md` |
| Component release/version/tag, Dependency manager compatibility, GitHub preview/prerelease | `references/component-releases.md` |
| Declaring a dependency, local `Components/` staging, compiled vs source component, headless `tool4d` without a Dependency manager | `references/dependencies.md` |
| GitHub Actions release run fails with no jobs, "configuration ... not supported", evidence/artifact path mismatches, PR creation refused, force-push rejected, Windows-runner utility missing | `references/hosted-ci-failures.md` |
| Investigating previously observed incorrect token mappings or tokenized parsing failures | `references/token-incidents.md` |
| Taking over a fork or someone else's demo | this file, "Surveying an Inherited Project" |
| Version, tokens, `.gitignore` | this file |

## File Format

A `.4DProject` file is a JSON document:

```json
{
  "$comment": "The project file serves as an anchor to locate other project files",
  "compatibilityVersion": 2130,
  "tokenizedText": false
}
```

### Location of the `.4DProject` file

The `.4DProject` file must sit at `Project/{Name}.4DProject`, one level above
`Sources/` — it is the anchor from which 4D resolves `Sources/Methods`,
`Sources/Forms`, `Project/Data`, and so on. A `.4DProject` placed inside
`Sources/` makes 4D resolve `Sources/Methods` as `Sources/Sources/Methods`:
every method "exists" in the file tree but `--startup-method` fails with
`[-10508] Project method not found` and form object methods never load.
Measured on 21.2 LTS (100695).

### `tokenizedText`

For a new agent-created project, use `false` unless the project requires
tokenized source. Preserve the setting of an existing project; changing it
requires an explicit, reviewed migration, not merely agent maintenance.
When `false`, write **plain 4D code without token suffixes** in new or
changed code. When absent, 4D defaults to the IDE's tokenized form; see
"Token Suffixes" below for what that means for code you write.

## 4D Version Detection

Read `compatibilityVersion` from `Project/{ProjectName}.4DProject`. It is a
four-character code `MMRL`:

* `MM` -- major version (`20`, `21`)
* `R` -- feature-release number, one character: `0`-`9`, then `A` = 10,
  `B` = 11, ... (`0` for an LTS line)
* `L` -- LTS minor version (`0` for a feature release)

| Value | Version |
|-------|---------|
| `2000` | 20 (LTS) |
| `2009` | 20.9 (LTS) |
| `2070` | 20 R7 |
| `20A0` | 20 R10 |
| `2100` | 21.0 (LTS) |
| `2101` | 21.1 (LTS) |
| `2102` | 21.2 (LTS) |
| `2120` | 21 R2 |
| `2130` | 21 R3 |
| `2140` | 21 R4 |
| `2150` | 21 R5 |
| `2160` | 21 R6 |

**Comparing versions.** Decode to the tuple `(major, R, L)` and compare
tuples; do not compare the raw value as a number (`20A0` is not numeric) or
as a string. Examples: `2009` = (20, 0, 9) < `2070` = (20, 7, 0) <
`20A0` = (20, 10, 0) < `2100` = (21, 0, 0). A 21.x LTS follows the
20 Rx release line, but this ordering does not prove that every feature,
behavior or bundled component remains unchanged.
Check the target release notes and the project's actual dependencies. For
example, [4D 21 changed standard-component packaging](https://blog.4d.com/en-whats-new-in-4d-21-since-4d-20-r10/).

Feature gates used by other skills:

| Gate | Condition |
|---|---|
| `C_*` declarations deprecated; simplified command names such as `Localized string` | >= 20 R7 (`2070`) |
| Fluent UI form theme | >= 21 R2 |
| Liquid Glass form theme | >= 21 R3 |
| `verticalAlign` and `padding*` on input and text objects; `OBJECT SET RGB COLORS` 4th parameter; coloured custom buttons | >= 21 R5 (`2150`) |
| `borderStyle: "systemRounded"` on inputs; `Border System Rounded` constant | >= 21 R5 (`2150`) |
| Any project in `.4DProject` form | >= v17 (version checks against older releases are dead code) |

A newer 4D or `tool4d` can run a project with an older
`compatibilityVersion` (e.g. tool4d 21 R3 running a `2101` project). The
reverse is not guaranteed: an older build may be unable to open the project
or support its commands and features. Verify the actual target build rather
than assuming compatibility. See `skills/4dcli/SKILL.md` for choosing a binary.

`compatibilityVersion` does not make a newer 4D reject syntax that only newer
builds accept. Run `Compile project` with the oldest version the project
supports as well, not only with the build installed locally.

## Token Suffixes

4D source may carry token suffixes on commands (`ALERT:Cnnn`) and constants
(`Plain form window:Knn:nn`). This is the single set of rules for them;
other skills link here rather than restating them.

* **Suffixes are optional.** A plain name works; 4D resolves it and adds the
  token on next save if the project is tokenized.
* **Never invent, guess or recall a token number.** A wrong token silently
  resolves to a *different, real* command or constant -- not to an error.
  A confidently remembered token is exactly as dangerous as a random one.
  For recorded mapping and parsing failures, see `references/token-incidents.md`.
* **The LSP can miss a wrong token number.** Both `New collection`
  inventions passed `4dlsp` / `tool4d-lsp-stdio validate` with 0
  diagnostics; only running the code exposed them, so `validate` passing is
  not evidence that every token is correct. A project-wide comparison can
  identify newly appearing token numbers for review:
  `git grep -hoE ":C[0-9]+|:K[0-9]+:[0-9]+" <bad-ref> -- Project/Sources`
  vs the same on the good ref, then sort unique output from both and use
  `comm -13` with the good revision first. A new token may be valid; inspect
  its associated name and verify the mapping rather than assuming it was
  invented. This comparison
  also misses an incorrect name paired with a token already in the good
  revision and does not establish that baseline tokens were correct.
* A bare tokenized call can fail to parse; a clean run of other tokenized
  lines proves nothing about the suspect one. See `references/token-incidents.md`
  for the observed example.
* **Mandatory grep-first check, every time:** before writing any `:CNNN` or
  `:KNN:NN`, grep the project's own source for that exact
  `Name:CNNN` / `Name:KNN:NN` string.
  * Match found → inspect the source and verify the name and mapping before
    copying it character for character; an existing occurrence may be wrong.
  * No match → write the plain name with no suffix.
* Verifying one command's token does not license guessing another in the
  same line or file.
* `var`, `#DECLARE`, `Function`, `Class`, `property` and other keywords
  never take tokens.
* Preserve tokens already present in code you are not otherwise changing.
  When you rewrite a statement (e.g. `C_LONGINT:Cnnn($x)` → `var $x : Integer`)
  the old token simply goes away.
* `tokenizedText: false` → write no suffixes in new or rewritten code; leave
  untouched code unchanged.
* Do not "fix" a deprecated command by changing only its token -- see the
  `4dmodernise` skill.

To check what an unfamiliar command really is, use the `4dlang` skill
(lookup) or `hover` in the `4dlsp` skill -- never a remembered token.

## .gitignore

This is the canonical `.gitignore` for a 4D project. Add missing entries to
a repository's existing `.gitignore` without disturbing its other entries.

```gitignore
# 4D data, logs and derived files
[dD][aA][tT][aA]/
Logs/
DerivedData/
Libraries/
userPreferences.*/

# Uncomment to ignore the trash
# Project/Trash

# System files
.DS_Store
ehthumbs.db
Thumbs.db

# Tools provisioned by the 4D skills (see the 4dtools skill)
/tools/4dcatalog/
/tools/4dform/
/tools/4dlsp/
/tools/4dcompile-errors/
/tools/4dlang/
/tools/4dcli/
/tools/4dcomponents/
/tools/fixerupper/
/tools/4dfmp12/
/tools/4djetdb/
/tools/4ddbf/
/tools/4dparadox/
/tools/4dtps/
/tools/4dixf/
/tools/4dsqlite/

# Staged components (fetched artifact; see references/dependencies.md)
/Components/

# Generated by the 4D compiler when settings.4DSettings has
# <compiler><options error_file="true" syntax_file="true"/>
Resources/*.lproj/syntax*.json
```

When the project sits in a subfolder of the repository (e.g. `demo/<Name>/`),
the unanchored patterns above still match; keep the `/tools/...` entries
anchored to the repository root, where the tools are provisioned.

Rules:

* **Anchor `[dD][aA][tT][aA]/` when the repo has nested `data/` source folders.**
  The unanchored `[dD][aA][tT][aA]/` pattern matches directories named `data/`
  anywhere in the tree — for example `site/src/data/` in an Astro or companion
  web site — silently excluding committed source files (in CI, ignoring
  `site/src/data/site.ts` broke `astro build`). Anchor it to the project data
  directory (e.g. `/[dD][aA][tT][aA]/`, plus `/demo/<Name>/[dD][aA][tT][aA]/`
  when nested) or add explicit negations such as `!/site/src/data/` and
  `!/site/src/data/**`.
* **Ignore only the provisioned tool directories**, never the
  whole `tools/` folder: some repositories commit their own scripts under
  `tools/` (the technote-localisation template does).
* **Ignoring does not untrack.** A `.gitignore` entry has no effect on files
  already committed. If a repository committed provisioned binaries before
  the entries were added, inspect the tracked files and obtain explicit
  approval before untracking them. With approval, run
  `git rm -r --cached tools/<skill>`; it changes the index while leaving the files on disk. Leave
  tracked scripts of the repository's own (e.g. `tools/assets/`) alone.
* **`Documentation/` is source.** It holds developer-written `.md` files
  attached to methods, classes and forms -- track it.
* **The compiler writes into the project.** A compile rewrites
  `Project/Sources/settings.4DSettings` (it adds `error_file="true"` next to
  `syntax_file`) and generates `Resources/<lang>.lproj/syntax*.json`.   Both are
  byproducts of following the advice to enable the compiler error file
  (`skills/4dlsp`). Review the settings diff and preserve intended settings
  and unrelated edits rather than blindly replacing the compiler's rewrite;
  ignore generated syntax files when appropriate for the repository.
* **`Settings/` is a per-repository decision.** It holds *user settings*
  (`settings.4DSettings`, `Backup.4DSettings`, `directory.json`, an optional
  `AIProviders.json`). Track it when those settings are meant to be shared
  (build, backup, users and groups); ignore it in demo/template repositories
  where they are machine-specific. If the repository has no rule yet, ask
  the user. Never commit a `Settings/AIProviders.json` (or any file) that
  contains API keys or other secrets, whichever way the folder is handled.
* A repository may add project-specific entries (build output, `.venv/`,
  ...); this list is the 4D baseline, not a ceiling.
* **No `.*` wildcard.** A repository that ignores `.*` wholesale also hides
  `.github/`, `.agents` and `.gitignore` itself. Before replacing it with
  narrower entries, review the newly visible files, including secrets and
  existing repository-specific ignore requirements.
* **Committed sample data.** A demo may ship `Data/data.4DD` on purpose so
  that it opens with records. Replace the `[dD][aA][tT][aA]/` line with
  narrower entries for what `demo-data-distribution` leaves out of
  `Data.zip` (`Data/Logs/`, `*.journal`, `*.Match`, backups, and
  `Data/Settings/` when machine-specific), and say in the README which
  language the data is in (`demo-shareable-repo`). Large data belongs in a
  release asset instead (`demo-data-distribution`).
* Add the `/tools/<skill>/` entries **before** provisioning (`4dtools`),
  once each.

## Surveying an Inherited Project

Before changing a project someone else wrote (a fork, a webinar demo),
check these; each was found in a real demo:

* **`compatibilityVersion` vs target.** A repository named for 21 R5
  carried `2160` (21 R6). Investigate mismatches with the targeted release
  and document the intended and verified builds. An **older** value
  (`2130` in a "21 R5" demo) is not necessarily a defect, but does not
  alone establish the lowest supported release: check APIs, dependencies
  and builds. Changing the value affects runtime behaviour; get the owner's
  decision rather than changing it as a side effect.
* **Hidden configuration.** Code that depends on git-ignored files
  (`Settings/AIProviders.json` model aliases, keys) does not run for
  anyone who clones the repository. Replace it with a self-contained setup
  or document the file.
* **Scratch and destructive methods.** Look for methods that null or drop
  data, end with `TRACE`, or carry default names (`Methode2`). Check their
  purpose and references before proposing removal from a shipped project;
  preserve methods needed by the application and obtain approval before
  deleting work.
* **Vendored agent files.** A copied `.agents/skills/` folder conflicts
  with the canonical skillset; use the documented skills distribution
  submodule ("Using the skills in a 4D repository" in the skillset README).
* **Foreign-locale defaults.** A French 4D install leaves `"Barre #1"` in
  `menus.json` and French folder names in `folders.json`. Preserve existing
  names unless a rename is requested; first inspect references and update
  them consistently.
* **Indexes and trash.** Check `catalog.4DCatalog` indexes against what the
  code assumes (`4dcatalog`, "Vector index"); an index on a trashed table
  does nothing for the live one.
* **FileMaker source files.** An `.fmp12` file shipped with or beside a
  ported project is authoritative for schema and sample data -- extract it
  instead of reconstructing from screenshots. The `4dfmp12` skill owns
  this: provision `fmp2json`/`fmp2sqlite` via `4dtools` and verify the
  extraction and port against the source where feasible. A dump alone does
  not establish complete extraction; retain unresolved limitations.
* **Large tracked files.** GitHub warns at 50 MB and rejects at 100 MB;
  check generated data files before committing.

## Modification

When working with a `.4DProject` file:

* Treat it as a 4D-specific artifact, not merely as generic JSON.
* Preserve existing structure and properties.
* Make the smallest necessary changes.
* Do not remove unknown properties or fields.
* Do not assume that valid JSON implies a valid 4DProject.
* Do not invent schema rules or project-specific properties.
* Keep it at `Project/<ProjectName>.4DProject`, beside `Project/Sources/` —
  not inside `Sources/`. A misplaced project file still parses as JSON and
  looks fine, but tooling that resolves the project from it (notably the
  `4dlsp` validator) silently analyzes nothing and reports 0 diagnostics
  (see `skills/4dlsp/SKILL.md`).
