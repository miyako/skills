# skills

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

[Agent Skills](https://agentskills.io/home) for 4D development.

The skillset lives in [`4d-skills/`](4d-skills): a root
[`AGENTS.md`](4d-skills/AGENTS.md) that routes tasks to skills, one folder
per skill under [`4d-skills/skills/`](4d-skills/skills) (each with a
`SKILL.md`), and the validation schemas under
[`4d-skills/schemas/`](4d-skills/schemas). Every topic has exactly one
owning skill; the others link to it.

Skill folders are flat so agent hosts discover them; the group is in the
name: `4d*` general (any 4D project), `polish-*` UI polish, `demo-*`
attendee-shared demos, `technote-*` technote localisation only.

## Which distribution to use

> **These skills are written for frontier models.** If you run a coding model **locally** (a small
> model with a limited context), do **not** install them directly: use the **router distribution**.

| Your model | Use |
|---|---|
| Frontier model (the default) | [`dist`](https://github.com/miyako/skills/tree/dist) branch: [Using the skills in a 4D repository](#using-the-skills-in-a-4d-repository) |
| Local model | [`dist-local`](https://github.com/miyako/skills/tree/dist-local) branch: see below |

### Local models

A small proxy sits between your coding tool and `llama-server`, and adds short guidance for only the
skills each request needs. Do not install the skills in the tool's own skills folder as well.

```sh
git clone -b dist-local https://github.com/miyako/skills.git ~/4d-skills-local
```

```sh
llama-server -m /path/to/model.gguf -c 32768 -np 1 --jinja --port 8931
```

```sh
LLAMA_PORT=8931 python3 ~/4d-skills-local/4d-router/router/proxy.py --model qwen4-35b --listen 8932
```

Point your tool at `http://127.0.0.1:8932/v1`. Full instructions are in the
[install guide](https://github.com/miyako/skills/blob/main/4d-router/INSTALL.md), and what to expect
is in the [summary](https://github.com/miyako/skills/blob/main/4d-router/SUMMARY.md). Local models
still write much wrong 4D code with it.

## Skills

[`4d-development`](4d-skills/skills/4d-development/SKILL.md) is a collection
entry point; it does not replace the topic-specific skills or install them.

### Application challenges

| Skill | Scope |
|---|---|
| [`create-new-application-from-brief`](4d-skills/skills/create-new-application-from-brief/SKILL.md) | Creative 4D back-office MVP from a business brief: [reusable agent prompt](4d-skills/skills/create-new-application-from-brief/references/agent-prompt.md), [12 business briefs](4d-skills/skills/create-new-application-from-brief/references/business-briefs.md), supervised four-hour limit and [evidence-based learning/feedback loop](4d-skills/skills/create-new-application-from-brief/references/learning-and-feedback.md) |

### 4D artifacts and tooling

| Skill | Scope |
|---|---|
| [`4dproject`](4d-skills/skills/4dproject/SKILL.md) | The project as a whole: `.4DProject`, version detection, token suffixes, folder layout, `menus.json`, the canonical `.gitignore`, component release tags and Dependency manager version rules, hosted CI release-pipeline failure triage |
| [`4dcomponents`](4d-skills/skills/4dcomponents/SKILL.md) | Experimental `dependencies-cli` staging and verification of declared components before tool4d or LSP work |
| [`4dcatalog`](4d-skills/skills/4dcatalog/SKILL.md) | `.4DCatalog` database schema: structure, DTD validation, diagrams |
| [`4dform`](4d-skills/skills/4dform/SKILL.md) | `.4DForm` JSON: objects, list box defaults, layout geometry and overlap checks, form documentation index, schema validation, quick PNG assessment with `fourdform` (macOS/Windows), then 4D/tool4d captures for a second opinion when needed |
| [`4dsettings`](4d-skills/skills/4dsettings/SKILL.md) | `.4DSettings` handling and cautious, read-only lookup in a caller-supplied reference |
| [`4dlsp`](4d-skills/skills/4dlsp/SKILL.md) | `.4dm` validation, syntax check and code intelligence with `tool4d-lsp-stdio` |
| [`4dlang`](4d-skills/skills/4dlang/SKILL.md) | Classic command and OOP class member lookup; documentation and forum search |
| [`4dcli`](4d-skills/skills/4dcli/SKILL.md) | Running tool4d / 4D from the command line: tests, compile, form rendering; obtaining tool4d and digest-pinning exact builds; non-intrusive GUI capture (per-language, `formClass` and other-process windows) and helper-process cleanup on a shared desktop |
| [`4ddap`](4d-skills/skills/4ddap/SKILL.md) | Live 4D debugging over DAP with `tool4d-dap-stdio`: attach/launch, breakpoints, stack/scopes/variables, safe evaluate, stepping, events, disconnect — CLI, daemon, MCP and scenario modes |
| [`4dfmp12`](4d-skills/skills/4dfmp12/SKILL.md) | FileMaker source files (`.fmp12`, legacy `.fp3`/`.fp5`/`.fp7`): dumping tables, columns and records with `fmp2json`/`fmp2sqlite` and identifying candidate foreign-key columns for ports and surveys |
| [`4djetdb`](4d-skills/skills/4djetdb/SKILL.md) | Microsoft Access database files (`.mdb`/`.accdb`, Access 97–2019): schema/DDL, CSV data export, saved queries, VBA, forms/reports, macros and object properties with `jetdb` for ports and surveys |
| [`4ddbf`](4d-skills/skills/4ddbf/SKILL.md) | dBase / Clipper / FoxPro / Visual FoxPro tables (`.dbf` with `.dbt`/`.fpt` memos), `.dbc` database containers and index definitions: schema, JSON/CSV/SQL data export, long field names, relations and stored procedures with `dbf2json` for ports and surveys |
| [`4dparadox`](4d-skills/skills/4dparadox/SKILL.md) | Borland Paradox tables (`.DB` with `.MB` memo/BLOB files; Paradox 3–7, Delphi / C++Builder BDE applications): schema, primary keys, JSON/CSV/SQL data export, images and BLOBs, encrypted tables and integrity checks with `px2json` for ports and surveys |
| [`4dtps`](4d-skills/skills/4dtps/SKILL.md) | Clarion TopSpeed database files (`.tps`): every table in a file, field/MEMO/BLOB/key definitions, JSON/CSV/SQL data export, MEMO text and BLOB files, OWNER-password files, verification and recovery with `tps2json` for ports and surveys |
| [`4dixf`](4d-skills/skills/4dixf/SKILL.md) | IBM PC/IXF files (`.ixf` from Db2 `EXPORT ... OF IXF` / `db2move`, with their `.lob`/`.xml` files): column definitions, primary keys, Db2 indexes, JSON/CSV/SQL data export, LOB and XML content and consistency checks with `ixf2json` for ports and surveys |
| [`4dsqlite`](4d-skills/skills/4dsqlite/SKILL.md) | SQLite 3 database files (any extension, with `-wal`/`-journal` sidecars): schema, keys, indexes, foreign keys, views and triggers, JSON/CSV/SQL data export, BLOBs, column storage profiles, integrity checks and damaged-file reading with `sqlite2json` for ports and surveys |
| [`4dtools`](4d-skills/skills/4dtools/SKILL.md) | Provisioning the helper binaries the other skills use |

### 4D development topics

| Skill | Scope |
|---|---|
| [`4dplugin`](4d-skills/skills/4dplugin/SKILL.md) | Native C/C++ plugin string ownership, text-array lifetimes, callbacks and non-release validation |
| [`4dmethods`](4d-skills/skills/4dmethods/SKILL.md) | Method attributes and which methods to hide from the Run Method dialog |
| [`4dmodernise`](4d-skills/skills/4dmodernise/SKILL.md) | `C_*` → `var` / `#DECLARE`, deprecated `_o_` commands and their replacements |
| [`4dconversion`](4d-skills/skills/4dconversion/SKILL.md) | Coordinate binary-to-project export, diagnostic sub-skills, compatibility changes and safe verification |
| [`4denablebutton`](4d-skills/skills/4denablebutton/SKILL.md) | Review obsolete enable/disable button calls and migrate approved current-form cases |
| [`4dscrollablearea`](4d-skills/skills/4dscrollablearea/SKILL.md) | Review and migrate supported grouped legacy scrollable areas |
| [`4dmissingpicture`](4d-skills/skills/4dmissingpicture/SKILL.md) | Investigate missing-picture conversion errors and assess case-specific acceptance without changing the exporter result |
| [`4dmandatory`](4d-skills/skills/4dmandatory/SKILL.md) | Decide and validate project-mode remediation of unsupported legacy Mandatory fields without conflating entry and NULL rules |
| [`4dcompile-errors`](4d-skills/skills/4dcompile-errors/SKILL.md) | 4D compiler and Check Syntax diagnostics by exact message/id in all available UI localizations: lookup, safe syntax/type repair, caller/callee conflicts, object syntax and build errors; read-only CLI binaries for macOS, Linux and Windows |
| [`4dbugreport`](4d-skills/skills/4dbugreport/SKILL.md) | Reporting a bug to 4D: title, summary, environment (OS version and build, architecture, 4D version and build number), steps, expected/actual results, notes; a standalone reproduction project run headless on every installed build with `run_repro.py`, and isolating the real trigger with controls |
| [`4dlocalise`](4d-skills/skills/4dlocalise/SKILL.md) | XLIFF localisation and generation scripts, `Localized string`, stored enumerations (key stored, label shown), attributes that follow the UI language, following the OS language or an in-app language switch |
| [`4dstartup`](4d-skills/skills/4dstartup/SKILL.md) | The non-blocking startup window pattern and chaining forms |
| [`4daikit`](4d-skills/skills/4daikit/SKILL.md) | 4D AI Kit: chat, vision, async callbacks and streaming |
| [`4dembeddings`](4d-skills/skills/4dembeddings/SKILL.md) | Local embedding models with the llama.cpp component and AI Kit, GGUF download, embedding-model acceptance test (`check_gguf.py`) |
| [`4dorda`](4d-skills/skills/4dorda/SKILL.md) | ORDA queries, converting classic `QUERY`, saving and locking, data model classes, events and privileges, client/server tuning, `fromCollection`, vector similarity |

### UI polish

| Skill | Scope |
|---|---|
| [`4dcss`](4d-skills/skills/4dcss/SKILL.md) | Form stylesheets, dark mode, Liquid Glass / Fluent UI form themes |
| [`polish-ui-pass`](4d-skills/skills/polish-ui-pass/SKILL.md) | Ordered polish pass over existing forms, routing to `4dcss`, `4dform`, `4dlocalise` and `4dcli` |

### Demo repositories

For demo, webinar and seminar projects shared with attendees.

| Skill | Scope |
|---|---|
| [`demo-shareable-repo`](4d-skills/skills/demo-shareable-repo/SKILL.md) | Making a demo cloneable and runnable by attendees; README conventions; companion WebFolder pages and live browser verification; optional `.agents` submodule workflows; earlier template baseline |
| [`demo-data-distribution`](4d-skills/skills/demo-data-distribution/SKILL.md) | Sizing, packaging, verifying and publishing demo data (Git vs LFS vs release asset) |
| [`demo-sample-data`](4d-skills/skills/demo-sample-data/SKILL.md) | Per-language generated sample data that looks plausible to the audience, with a regenerate button |
| [`demo-vector-search`](4d-skills/skills/demo-vector-search/SKILL.md) | Vector-search demos: scale, real vector index, threshold calibration, indexed vs scan timing |
| [`demo-presentation`](4d-skills/skills/demo-presentation/SKILL.md) | Live-demo UX, Japanese audience, UI vs data language |
| [`demo-localise`](4d-skills/skills/demo-localise/SKILL.md) | Localising a demo end to end: decisions to ask, then routing to `4dlocalise`, `4dstartup` and `demo-presentation`; companion browser pages |
| [`demo-hdi`](4d-skills/skills/demo-hdi/SKILL.md) | HDI ("How do I") repositories: splash form, version and license check, README intro and branch table (replaces the HDI_Template instructions) |
| [`demo-launcher`](4d-skills/skills/demo-launcher/SKILL.md) | Launcher form: one button per demo form, side-by-side windows, in-app language switch, single launcher, smoke test |
| [`demo-feature-comparison`](4d-skills/skills/demo-feature-comparison/SKILL.md) | Old vs new technique demos: one class two forms, version gates, before/after runtime captures |

### Technote-localisation repositories only

Used only in repositories created from
[4d-technote-localisation-template](https://github.com/miyako/4d-technote-localisation-template)
(a `technote.json` at the root).

| Skill | Scope |
|---|---|
| [`technote-localise-4d-project`](4d-skills/skills/technote-localise-4d-project/SKILL.md) | Localising the 4D demo under `demo/` |
| [`technote-apply-glossary`](4d-skills/skills/technote-apply-glossary/SKILL.md) | Changing a term across glossary, text and figures |
| [`technote-review-figures`](4d-skills/skills/technote-review-figures/SKILL.md) | Reviewing and fixing localised figures |
| [`technote-localise-screenshots`](4d-skills/skills/technote-localise-screenshots/SKILL.md) | Mechanical screenshot text replacement with authoritative UI strings, context-correct fonts and rendering verification |
| [`technote-localise-demo-data`](4d-skills/skills/technote-localise-demo-data/SKILL.md) | Replacing the demo's sample data and recomputing the examples |
| [`technote-release`](4d-skills/skills/technote-release/SKILL.md) | Publishing the PDF and demo zip as a GitHub release |

## Using the skills in a 4D repository

The [`dist`](https://github.com/miyako/skills/tree/dist) branch contains
only the skillset: the content of `4d-skills/` at its root (`AGENTS.md`,
`skills/`, `schemas/`, `MIGRATION.json`) plus this README and `VERSION`.
It is published automatically from `main` by
[`publish-dist.yml`](https://github.com/miyako/skills/blob/main/.github/workflows/publish-dist.yml).
Add it as a submodule at `.agents`:

```sh
git submodule add -b dist https://github.com/miyako/skills.git .agents
```

After cloning a repository that already has it:

```sh
git submodule update --init .agents
```

(`--recursive` is not needed: the `dist` branch has no submodules.) To pick
up a newer skillset, run `git submodule update --remote .agents` and commit
the new submodule commit.

Once mounted:

* skills live at `.agents/skills/<name>/SKILL.md`, where agent hosts that
  scan `.agents/skills/` discover them;
* schemas live at `.agents/schemas/`;
* `.agents/AGENTS.md` holds the skill-selection table. Point to it from the
  repository's own root `AGENTS.md` (e.g. "For 4D work, read
  `.agents/AGENTS.md` and the skills under `.agents/skills/`"), since a
  nested `AGENTS.md` is not read automatically;
* tools provisioned by `4dtools` still go under the **consumer** repository's
  `tools/` (e.g. `tools/4dlsp/` or shared `tools/fixerupper/`), never inside
  `.agents/`. Git-ignore only those directories, not the whole `tools/` folder -- see
  [`4dproject`](4d-skills/skills/4dproject/SKILL.md) for the canonical
  `.gitignore`.

## Third-party tools

The skillset itself is [MIT licensed](LICENSE). The external command-line
tools it uses are separate projects, generally pinned as submodules under `vendor/`
and distributed under their own licenses (`dbf2json`, `px2json`,
`tps2json`, `ixf2json` and `sqlite2json` are the exceptions: they are
maintained in this repository, under this repository's license):

| Tool | Project | License |
|---|---|---|
| `boon` | [santhosh-tekuri/boon](https://github.com/santhosh-tekuri/boon) | MIT OR Apache-2.0 |
| `jq` | [jqlang/jq](https://github.com/jqlang/jq) | MIT (bundled Oniguruma: BSD-2-Clause; docs: CC BY 3.0) |
| `xmllint` | [GNOME/libxml2](https://gitlab.gnome.org/GNOME/libxml2) | MIT |
| `xsltproc` | [GNOME/libxslt](https://gitlab.gnome.org/GNOME/libxslt) | MIT |
| `fmp2json`, `fmp2sqlite` | [evanmiller/fmptools](https://github.com/evanmiller/fmptools) | MIT |
| `jetdb` | [dominion525/jetdb](https://github.com/dominion525/jetdb) | MIT OR Apache-2.0 |
| `dbf2json` | in-tree ([`vendor/dbf2json`](https://github.com/miyako/skills/tree/main/vendor/dbf2json)), built on [tmontaigu/dbase-rs](https://github.com/tmontaigu/dbase-rs) | MIT |
| `px2json` | in-tree ([`vendor/px2json`](https://github.com/miyako/skills/tree/main/vendor/px2json)) | MIT |
| `tps2json` | in-tree ([`vendor/tps2json`](https://github.com/miyako/skills/tree/main/vendor/tps2json)) | MIT |
| `ixf2json` | in-tree ([`vendor/ixf2json`](https://github.com/miyako/skills/tree/main/vendor/ixf2json)) | MIT |
| `sqlite2json` | in-tree ([`vendor/sqlite2json`](https://github.com/miyako/skills/tree/main/vendor/sqlite2json)) | MIT |
| `dependencies-cli` | [miyako/dependencies-cli](https://github.com/miyako/dependencies-cli) | MIT |
| `4dcompile-errors` | [miyako/4d-compile-errors-cli](https://github.com/miyako/4d-compile-errors-cli) | MIT |
| `4dref` | [miyako/4dref](https://github.com/miyako/4dref) | MIT |

The released `fmp2json` and `fmp2sqlite` binaries also statically include
[yajl](https://github.com/lloyd/yajl) (ISC) and
[SQLite](https://sqlite.org/copyright.html) (public domain). See each
submodule's `LICENSE`, `COPYING` or `Copyright` file for the full terms.
The `boon`, `jq`, `xmllint`, `xsltproc`, `fmp2json` and `fmp2sqlite`
release archives ship these license files under `licenses/<tool>/`, next
to the executable.
The released `dbf2json` binaries statically include the Rust crates
pinned in `vendor/dbf2json/Cargo.lock`, among them
[dbase](https://crates.io/crates/dbase) (MIT),
[yore](https://crates.io/crates/yore) (MIT) and
[encoding_rs](https://crates.io/crates/encoding_rs) (MIT OR Apache-2.0,
data under BSD-3-Clause). The released `px2json` binaries likewise
include the crates pinned in `vendor/px2json/Cargo.lock` (among them
`yore`, `encoding_rs`, `clap` and `serde_json`, all MIT or MIT OR
Apache-2.0). px2json's decryption tables are the Paradox constants
documented by [pxlib](https://pxlib.sourceforge.net/) (GPL-2.0); no pxlib
code is used. The released `tps2json` binaries likewise include the
crates pinned in `vendor/tps2json/Cargo.lock` (`clap`, `serde_json`,
`yore`, `encoding_rs`); its OWNER-password decryption
implements the algorithm reverse-engineered in
[ctrl-alt-dev/tps-parse](https://github.com/ctrl-alt-dev/tps-parse)
(Apache-2.0). The released `ixf2json` binaries likewise include the
crates pinned in `vendor/ixf2json/Cargo.lock` (`clap`, `serde_json`,
`yore`, `encoding_rs`); no third-party IXF code is used. The released
`sqlite2json` binaries statically include
[SQLite](https://sqlite.org/copyright.html) (public domain), compiled from
the amalgamation bundled by
[rusqlite](https://crates.io/crates/rusqlite) /
`libsqlite3-sys` (MIT), and the other crates pinned in
`vendor/sqlite2json/Cargo.lock` (among them `clap`, `serde_json` and
`encoding_rs`, all MIT or MIT OR Apache-2.0).

## Helper tool releases

Helper binaries are built from pinned sources by the **Build and Release**
workflow and published as assets of
[`miyako/skills` releases](https://github.com/miyako/skills/releases).
The `dist` branch carries skills and installers, not the binaries.
Updating the skillset does not build or replace installed tools.
`dependencies-cli` is an exception: its assets are published by its own
upstream release, not by the skills release.
The optional `4dref` v1.1.0 tool is also published separately. Its pinned
provisioning steps and snapshot/compatibility limitations are documented in
[`4dtools`](4d-skills/skills/4dtools/references/tool-provisioning.md#4dref).

By default, an Ubuntu planning job reuses unchanged tools from the latest
previous stable release of this repository. Build keys bind source submodule
pins (or tracked source trees), the tool's inline build recipes and toolchain
references, and relevant signing/test helpers. Every archive in a tool's group
must download successfully and match the previous `SHA256SUMS` before its
build jobs are skipped, without allocating macOS or Windows runners.
`xmllint`/`xsltproc` and `fmp2json`/`fmp2sqlite` are paired groups; changing
any platform recipe rebuilds the whole group on all supported platforms.

Reused archives are transferred unchanged, preserving macOS signatures and
notarization. Publication checks the complete archive inventory and publishes
new `SHA256SUMS` and `BUILD_KEYS.json` assets without changing installer asset
names or checksum format. Missing/incompatible build metadata requires a full
bootstrap build; missing or corrupt tool archives rebuild that tool instead.
Select **force_rebuild** when dispatching to rebuild everything, including
after rotating signing credentials or deliberately refreshing floating
toolchains and runner images. Build keys track declared inputs, not changes
to floating package/toolchain contents. Planning and publication still require
Ubuntu runners and archive downloads.

Every Windows target executable is submitted to the pinned
`miyako/4d-windows-signing` reusable workflow as one unsigned artifact,
then the signed files are restored to their release archives before
packaging. The central policy allowlists the exact 26 executable paths;
the workflow must keep that inventory in sync with
`.github/scripts/windows_signing.py`. The non-publishing identity probe is
`.github/workflows/windows-signing-identity.yml`.

All macOS release targets use `.github/scripts/notarize.py`: submit once,
then poll the same submission ID for up to 20 minutes. Failed status
requests are retried every 15 seconds (each request is capped at two
minutes); only `Accepted` allows packaging to continue. Rejected/invalid
submissions fail immediately with Apple's diagnostic log. Submission
requests have a separate five-minute limit and are not retried automatically
because a failed upload request can have an unknown outcome.

The submission ID is printed before polling. To resume an existing submission
without uploading again, set `APPLE_ID`, `APPLE_PASSWORD`, and `TEAM_ID`
securely in the environment, then run:

```sh
python3 .github/scripts/notarize.py --submission-id <submission-uuid>
```

Resuming only checks notarization; it does not resume a GitHub Actions job.
Rerunning an old workflow uses that run's original code and submits again,
so it does not validate this retry helper.

`fourdform` follows this model: the pinned `vendor/4d-form` source uses
the merged Windows-support revision from
[`miyako/4d-form#2`](https://github.com/miyako/4d-form/pull/2), while the
CLI version remains `0.1.0`. `_fourdform-macos` builds
`fourdform-macos-arm64.tar.xz` and `fourdform-macos-x64.tar.xz`; these
macOS 12+ builds remain Developer ID signed and notarized. Windows
builds use upstream `scripts/build-windows.ps1` to produce
`fourdform-windows-x64.zip` and `fourdform-windows-arm64.zip`; every
release executable is Authenticode-signed by the centrally enrolled
`miyako/4d-windows-signing` service before the archive is published.
Windows 10+ and the Evergreen Microsoft Edge WebView2 Runtime are required.
Linux is unavailable.

After merging the release integration, dispatch **Build and Release**
with a release tag before provisioning the new assets. The installer
uses the latest stable skills release, verifies `SHA256SUMS` and available
GitHub asset digests, checks `--version` and `--help`, and installs the
staged, verified files into `tools/4dform/` with rollback on write failure.
The multi-file installation is not concurrently atomic.
The executable is `fourdform` on macOS or
`fourdform.exe` on Windows; Windows packages include companion Swift/MSVC
DLLs and the WebView2 license notice, all installed side by side.
It does not fall back to the older upstream release.

From a **consumer 4D repository** with the skillset mounted at `.agents`:

```sh
python3 .agents/skills/4dtools/scripts/provision_fourdform.py --repo-root "$PWD"
```

The `miyako/skills` **source checkout** has no `.agents` submodule.
To use its installer, pass the actual consumer repository path:

```sh
python3 4d-skills/skills/4dtools/scripts/provision_fourdform.py \
  --repo-root /path/to/4d-project
```

On Windows, use `python` with the same script and `--repo-root` arguments
(for example, `--repo-root (Get-Location).Path` in PowerShell).
Compatible existing installations are reused; incompatible installations
require `--replace`. Use it also to explicitly reprovision, including
migration from an older universal binary. See
[`4dtools`](4d-skills/skills/4dtools/SKILL.md) for the complete installation
and platform checks, and [`4dform`](4d-skills/skills/4dform/SKILL.md) for
platform-specific themes. These are static reference previews, not real
4D runtime captures or native screenshots.

## Updating language lookup data

The CLI submodule pins use a **21 R5 BETA** snapshot from
`miyako/4d-static-docs` commit
`1dfd4e7eb832d19361f8ec1f4801603899087ca3`, containing 1,460 classic commands
and 528 OOP members. Source documentation, syntax/constants captures,
reviewed conflicts and fixture `checkSyntax` evidence are hash-bound upstream.
This is not a runtime or full-application compilation guarantee.

For a new 4D release, update and review both corpora in `4d-static-docs`
first. In each CLI repository, import the same explicit upstream commit:

```sh
scripts/refresh-vendor.sh <source-commit> <local-4d-static-docs-clone>
cargo test
cargo build --release
```

Review lookup changes and beta/version provenance, commit and publish the
two CLI revisions, then update their `vendor/` submodule pins here. Dispatch
the **Build and Release** workflow with a release tag to publish new helper
binaries. Updating `.agents` in a consumer repository does not replace its
installed tools; reprovision both `tools/4dlang/` binaries using `4dtools`
after the updated release is available. See
[`4dlang`](4d-skills/skills/4dlang/SKILL.md#corpus-version-and-verification-scope)
for verification limits and conflict inventory locations.

## Migration from `.github/instructions`

Many 4D repositories used to carry copies of the same
`.github/instructions/*.instructions.md` files and `.github/skills/`
folders. Their generic 4D content now lives in the skills above;
repository-specific rules stay in each repository.
[`4d-skills/MIGRATION.json`](4d-skills/MIGRATION.json) maps every old file to
its new home (`instructions.<file>.status`: `skill`, `instruction` or
`deleted`; legacy `.github/skills/` folders are under `skills`).

| Old file | New home |
|---|---|
| `variable.declarations`, `deprecated.commands` | `4dmodernise` |
| `method.visibility` | `4dmethods` |
| `menu` | `4dproject` |
| `listbox` | `4dform` |
| `css`, `tahoe.css` | `4dcss` |
| `localisation` | `4dlocalise` |
| `aikit.async` | `4daikit` |
| `startup` | `4dstartup` (generic pattern); HDI splash specifics → `demo-hdi` |
| `4d-docs`, `4d-form-layout` skills | `4dform` (doc index, layout, `form_layout_calc.py`); search fallback in `4dlang` |
| `apply-glossary`, `review-figures`, `localise-demo-data`, `release-technote`, `localise-4d-project` skills | `technote-*` skills (generic 4D parts of `localise-4d-project` → `4dlocalise` and the other 4D skills) |
| `readme.structure`, `readme.branches` | `demo-hdi` (HDI parts); generic demo-README conventions are in `demo-shareable-repo` |
| `technote-translation` | Stays in its repositories under `.github/instructions/` |
| `copilot-instructions.md` | The repository's root `AGENTS.md` |
| `readme.usage.guidance`, `readme.hdi` | Deleted |
| `4d-project-instructions`, `tool4d-cli`, `plugin-dev` | Not migrated yet; left in their repositories |

## Checks

Every pull request and push that touches the skillset runs the **Skills
integrity** workflow: `.github/scripts/validate_skills.py` (front matter,
links, paths, `MIGRATION.json`) and `.github/scripts/check_skill_integrity.py`
(section references and anchors, duplicate headings, the skill tables here
and in `AGENTS.md`, the canonical `.gitignore`, form-example keys against
`formsSchema.json`, and no project-specific names in skills). Run both
locally before pushing. When a review generalises a note taken from one
project, add that project's name to `DENYLIST` in the integrity script.

The [skill inventory summary](docs/INVENTORY.md) lists entry-point and
reference sizes. Source-repository inventory, explicit skill-link analysis and
reproducible committed-source bundle commands are documented in
[`docs/MIGRATION.md`](https://github.com/miyako/skills/blob/main/docs/MIGRATION.md).
These optional tools do not
change the published `dist` workflow.
