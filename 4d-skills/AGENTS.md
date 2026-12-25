# 4D Development Agent Instructions

## Purpose

This repository provides a collection of Agent Skills for 4D development.

The skills provide 4D-specific knowledge, validation rules, schemas, and
workflows for working with 4D source projects and their associated files.

When working on a 4D project, prefer the most specific 4D skill available
rather than treating a 4D artifact as a generic JSON or XML document.

All paths in this file and in the skills (`skills/...`, `schemas/...`) are
relative to the folder that contains this `AGENTS.md` -- the skillset root.
In a consumer repository the skillset is usually mounted as a git submodule
at `.agents/`, so `skills/4dform/SKILL.md` is
`.agents/skills/4dform/SKILL.md` there. Paths such as `Project/...` and
`tools/...` always refer to the repository being worked on.

## 4D Source Artifacts

Recognize the following 4D-specific artifacts:

* `.4DProject` — 4D project definition
* `.4DForm` — 4D form definition
* `.4DCatalog` — 4D catalog
* `.4DSettings` — 4D settings

Other `.json` and `.xml` files may also occur in a 4D project.

Do not assume that a JSON or XML file is a generic document merely because
of its file extension. Determine whether it is a known 4D artifact before
applying generic processing.

## 4D Tooling

This skillset provides the `4dtools` skill for provisioning platform-specific
command-line tools used by the other 4D skills.

Use `4dtools` when a required tool is not available on the host.

Tools provisioned by `4dtools` are installed under `tools/` at the root of
the repository being worked on -- never inside the skillset (e.g. not under
`.agents/`).

Every tool currently provisioned is used by exactly one 4D skill, so
each is installed into a subdirectory named after that skill (e.g.
`tools/4dcatalog/`, `tools/4dform/`, `tools/4dlsp/`, `tools/4dlang/`),
keeping each skill's tooling isolated. A future tool genuinely needed by
more than one skill would instead stay directly under `tools/`. See
`skills/4dtools/SKILL.md` for the exact destination of each tool.

Git-ignore only those per-skill directories, never the whole `tools/`
folder: repositories may commit their own scripts there. The canonical
`.gitignore` is in `skills/4dproject/SKILL.md`.

Do not install these tools globally or modify the user's PATH.

Prefer an existing compatible system installation of a tool when the
applicable skill permits it. Otherwise use `4dtools` to provision the
required tool.

Do not duplicate tool-download or installation logic in individual 4D
skills.

Before every tool4d or LSP start, check the target project's
`Project/Sources/dependencies.json`, including when the project is nested
inside the repository. If declared dependencies need staging, follow
[4dcomponents](skills/4dcomponents/SKILL.md) before starting.

The `4dtools` skill currently provisions tools such as:

- `xmllint`
- `boon` (JSON Schema validator)
- `tool4d-lsp-stdio` (4D LSP bridge for validation and code intelligence)
- `dependencies-cli` (experimental component staging for tool4d; its
  releases are published separately in `miyako/dependencies-cli`)
- `4d-language-classic` (natural-language lookup service for 4D
  classic-language commands)
- `4d-language-oop` (natural-language lookup service for the 4D object
  (OOP) language class reference)
- `4d-catalog-diagram` (renders a `.4DCatalog` as an HTML diagram, SVG or
  PNG)
- `fourdform` (static `.4DForm` to PNG reference previews, macOS/Windows
  arm64/x64; not real 4D runtime captures or native screenshots)
- `fmp2json` / `fmp2sqlite` (FileMaker `.fmp12` table/record dumps for
  ports and surveys; macOS/Linux arm64/x64, Windows x64)
- `jetdb` (Microsoft Access `.mdb`/`.accdb` reader: tables, schema, CSV
  export, queries, VBA, forms/reports, macros; macOS/Linux arm64/x64,
  Windows x64)
- `dbf2json` (dBase / Clipper / FoxPro / Visual FoxPro `.dbf` reader:
  schema, JSON/CSV/SQL export, `.dbc` containers, index expressions;
  macOS/Linux arm64/x64, Windows x64)
- `px2json` (Borland Paradox `.DB`/`.MB` reader: schema, primary keys,
  JSON/CSV/SQL export, memos and BLOBs, encrypted tables, integrity
  checks; macOS/Linux arm64/x64, Windows x64)
- `tps2json` (Clarion TopSpeed `.tps` reader: every table in a file,
  schema with keys, JSON/CSV/SQL export, MEMO/BLOB extraction, OWNER
  passwords; macOS/Linux arm64/x64, Windows x64)
- `ixf2json` (IBM PC/IXF `.ixf` reader for Db2 exports: columns, primary
  key, Db2 indexes, JSON/CSV/SQL export, LOB and XML files, consistency
  checks; macOS/Linux arm64/x64, Windows x64)
- `sqlite2json` (SQLite 3 database reader: schema, keys, indexes, foreign
  keys, views and triggers, JSON/CSV/SQL export, column storage profiles,
  WAL and journal handling, integrity checks with an independent raw
  parser; macOS/Linux arm64/x64, Windows x64)
- `4dcompile-errors` (4D compiler diagnostic lookup and statement context;
  macOS universal, Linux x64/arm64 and Windows x64 releases from the
  separate `miyako/4d-compile-errors-cli` repository)

Individual skills specify which tools they require.

## Skill Selection

Use the most specific applicable skill. Each skill is a `SKILL.md` file
in the `skills/` directory relative to this file. Every topic has exactly
one owning skill; other skills link to it instead of restating it.

Inspect the repository and its artifacts before selecting a primary skill.
Start with that skill alone; add another when the work crosses an ownership
boundary, and open references only for the current task. Use the owning
skill's tools and schemas for exact details. If the available evidence does
not establish an API or behavior, report the gap rather than inventing it.
Demo routes apply to attendee-facing demos; technote routes require the
technote repository described below. Ordinary projects use the general
4D routes unless their task calls for a specialised workflow.

Skill folders are flat (`skills/<name>/`) so agent hosts discover them;
the group is in the name:

| Prefix | Group | Applies to |
|---|---|---|
| `4d*` | General 4D (artifacts, tooling, development topics) | any 4D project |
| `polish-*` (+ `4dcss`) | UI polish | improving the look of existing forms |
| `demo-*` | Demo repositories | demos shared with attendees |
| `technote-*` | Technote localisation | technote-localisation repositories only |

### Cross-skill task routes

Many changes cross artifact boundaries. Start at the owning skill, then follow
the other routes needed by the task; its route table selects its references
and reading budget.

| Task | Start and follow through |
|---|---|
| Create a new back-office desktop MVP from a business brief, or collect challenge lessons and evaluation feedback | [create-new-application-from-brief](skills/create-new-application-from-brief/SKILL.md) owns the bounded challenge; follow its routes to the existing implementation skills. |
| Design or change form JSON, object properties, events or layout | [4dform route table](skills/4dform/SKILL.md#route-table) selects the form and object references; use [4dform's done-gate](skills/4dform/SKILL.md#definition-of-done) for schema and wiring checks. |
| Write a form method or object method | [4dform skeleton](skills/4dform/SKILL.md#starting-skeleton) covers file paths, bindings and events; [form method](skills/4dform/SKILL.md#the-form-method) covers its context. Look up code in [4dlang](skills/4dlang/SKILL.md), validate with [4dlsp](skills/4dlsp/SKILL.md), then exercise behavior with [4dcli](skills/4dcli/SKILL.md#automated-testing). |
| Change a project method or its visibility | [4dmethods](skills/4dmethods/SKILL.md) owns project method attributes, not form/object method wiring; use [4dlang](skills/4dlang/SKILL.md) for syntax and [4dlsp](skills/4dlsp/SKILL.md) for validation. |
| Look up a 4D command, class member or language pitfall | [4dlang](skills/4dlang/SKILL.md#route-table), then [4dlsp](skills/4dlsp/SKILL.md#validate-command) for changed code. |
| Fix a 4D compiler or Check Syntax diagnostic by message/id | [4dcompile-errors](skills/4dcompile-errors/SKILL.md) for the exact message and repair procedure; use [4dlang](skills/4dlang/SKILL.md) for the correct API and [4dlsp](skills/4dlsp/SKILL.md#validate-command) to revalidate. |
| Convert a binary database to a project or interpret its conversion log | [4dconversion](skills/4dconversion/SKILL.md) coordinates safe export, focused remediation and verification. |
| Investigate or dismiss a specific missing-picture conversion error | [4dmissingpicture](skills/4dmissingpicture/SKILL.md) for evidence, recovery and case-specific acceptance. |
| Resolve unsupported legacy Mandatory fields in a project migration | [4dmandatory](skills/4dmandatory/SKILL.md) for per-field decisions, entry and NULL semantics, and parity checks. |
| Validate code, compilation and runtime behavior | [4dlsp](skills/4dlsp/SKILL.md#validate-command) checks changed `.4dm` files; its [compiled-mode limitations](skills/4dlsp/SKILL.md#compiled-mode-errors-the-lsp-does-not-catch) route to a real compile. Use [4dcli](skills/4dcli/SKILL.md#task-router) for compilation, runtime tests or captures; syntax checks alone do not prove behavior. |
| Run tool4d or LSP on a project with component dependencies | [4dcomponents](skills/4dcomponents/SKILL.md) stages and verifies dependencies before starting tool4d; then use [4dlsp](skills/4dlsp/SKILL.md) or [4dcli](skills/4dcli/SKILL.md). |
| Pass or construct file paths | [4dlang's path guidance](skills/4dlang/SKILL.md#route-table) covers `File` / `Folder` modes; [4dcli path arguments](skills/4dcli/SKILL.md#path-arguments) covers shell-to-4D boundaries. |
| Style or localise a form | [4dform](skills/4dform/SKILL.md#route-table) for objects; [4dcss](skills/4dcss/SKILL.md) for themes and stylesheets, [4dlocalise](skills/4dlocalise/SKILL.md) for XLIFF and language behavior, and [4dcli](skills/4dcli/SKILL.md#task-router) for runtime captures. |
| Create a project or open its first form | [4dproject](skills/4dproject/SKILL.md#route-table) for layout and version; [4dstartup](skills/4dstartup/SKILL.md) for startup/window flow; [4dform](skills/4dform/SKILL.md) for form authoring. |

### Application challenges

| Task | Skill | File path |
|---|---|---|
| Creative brief-to-MVP challenge, reusable agent prompt, diverse briefs and generalizable trial/feedback learning | create-new-application-from-brief | `skills/create-new-application-from-brief/SKILL.md` |

### 4D artifacts and tooling

| Task / artifact | Skill | File path |
|----------|-------|-----------|
| `.4DCatalog` (database schema) | 4dcatalog | `skills/4dcatalog/SKILL.md` |
| `.4DForm` (form design + validation, list box defaults, layout geometry, doc index, standalone PNG preview with `fourdform`) | 4dform | `skills/4dform/SKILL.md` |
| `.4DProject`, project layout, version detection, token suffixes, `.gitignore`, `menus.json`, component release tags / Dependency manager version rules, hosted CI release-pipeline failure triage | 4dproject | `skills/4dproject/SKILL.md` |
| Stage `dependencies.json` components for tool4d or LSP | 4dcomponents | `skills/4dcomponents/SKILL.md` |
| `.4DSettings` (settings) | 4dsettings | `skills/4dsettings/SKILL.md` |
| `.4dm` validation / syntax check / LSP / MCP | 4dlsp | `skills/4dlsp/SKILL.md` |
| `.fmp12` (and legacy `.fp3`/`.fp5`/`.fp7`) FileMaker source files: dumping tables, columns, records and foreign keys with `fmp2json`/`fmp2sqlite` for ports and surveys | 4dfmp12 | `skills/4dfmp12/SKILL.md` |
| `.mdb` / `.accdb` (Access 97–2019) database files: schema/DDL, CSV data export, saved queries, VBA, forms/reports, macros and object properties with `jetdb` for ports and surveys | 4djetdb | `skills/4djetdb/SKILL.md` |
| `.dbf` (dBase III/IV, Clipper, FoxBASE, FoxPro 2.x, Visual FoxPro) tables with `.dbt`/`.fpt` memos, Visual FoxPro `.dbc` database containers and `.cdx`/`.idx`/`.ndx`/`.ntx` index definitions: schema, JSON/CSV/SQL data export, long field names, relations, stored procedures with `dbf2json` for ports and surveys | 4ddbf | `skills/4ddbf/SKILL.md` |
| `.DB` Paradox tables (Paradox 3–7, Database Desktop, Delphi / C++Builder BDE applications) with `.MB` memo/BLOB files and `.PX`/`.Xnn`/`.VAL` siblings: schema, primary keys, JSON/CSV/SQL data export, images and BLOBs, encrypted tables, integrity checks with `px2json` for ports and surveys | 4dparadox | `skills/4dparadox/SKILL.md` |
| `.tps` (Clarion TopSpeed) database files: every table in a file, field/MEMO/BLOB/key definitions, JSON/CSV/SQL data export, MEMO text and BLOB files, OWNER-password files, structural verification and recovery with `tps2json` for ports and surveys | 4dtps | `skills/4dtps/SKILL.md` |
| `.ixf` (IBM PC/IXF, Db2 `EXPORT ... OF IXF` / `db2move`) files with their `.lob`/`.xml` files: column definitions, primary key, Db2 index records, JSON/CSV/SQL data export, LOB and XML content, code pages, consistency checks with `ixf2json` for ports and surveys | 4dixf | `skills/4dixf/SKILL.md` |
| SQLite 3 database files (`.db`, `.sqlite`, `.sqlite3`, `.db3` or any extension, with `-wal`/`-journal` sidecars): schema, keys, indexes, foreign keys, views and triggers, JSON/CSV/SQL data export, BLOBs, per-column storage profiles for 4D field types, integrity checks and damaged-file reading with `sqlite2json` for ports and surveys | 4dsqlite | `skills/4dsqlite/SKILL.md` |
| 4D command / OOP class member lookup, doc and forum search; `QUERY BY SQL`, the SQL server and 4D's SQL dialect | 4dlang | `skills/4dlang/SKILL.md` |
| Reporting a bug to 4D: report template (environment, steps, expected/actual), standalone reproduction project, `run_repro.py` across installed 4D builds, isolating the trigger with controls | 4dbugreport | `skills/4dbugreport/SKILL.md` |
| Running tool4d / 4D from the command line (tests, compile, render); obtaining tool4d and digest-pinning exact builds; background launch, PID-scoped window capture (never quit 4D by name or path), per-language / `formClass` / other-process window screenshots and helper-process cleanup on a shared desktop | 4dcli | `skills/4dcli/SKILL.md` |
| Tool provisioning | 4dtools | `skills/4dtools/SKILL.md` |

### 4D development topics

| Task | Skill | File path |
|----------|-------|-----------|
| Native C/C++ plugin string ownership, text-array lifetimes, callbacks and non-release validation | 4dplugin | `skills/4dplugin/SKILL.md` |
| Method attributes, `invisible`, Run Method dialog | 4dmethods | `skills/4dmethods/SKILL.md` |
| `C_*` → `var` / `#DECLARE`, deprecated `_o_` commands | 4dmodernise | `skills/4dmodernise/SKILL.md` |
| Compiler / Check Syntax diagnostics by exact message or id in any UI language, syntax/type repair, build errors | 4dcompile-errors | `skills/4dcompile-errors/SKILL.md` |
| Binary-to-project conversion, logs, compatibility changes and remediation | 4dconversion | `skills/4dconversion/SKILL.md` |
| Missing-picture conversion errors and case-specific acceptance | 4dmissingpicture | `skills/4dmissingpicture/SKILL.md` |
| Unsupported legacy Mandatory fields in project conversion | 4dmandatory | `skills/4dmandatory/SKILL.md` |
| XLIFF localisation and generation scripts, `Localized string`, stored enumerations (key stored, label shown), language-following attributes, following the OS language or an in-app language switch | 4dlocalise | `skills/4dlocalise/SKILL.md` |
| Startup / first window, chaining forms, `DIALOG(...; *)` | 4dstartup | `skills/4dstartup/SKILL.md` |
| 4D AI Kit, async callbacks and streaming | 4daikit | `skills/4daikit/SKILL.md` |
| Local embedding models (llama.cpp component + AI Kit), Hugging Face GGUF download, embedding-model acceptance test | 4dembeddings | `skills/4dembeddings/SKILL.md` |
| ORDA: queries, entity selections, null handling, saving and locking, `fromCollection`, vector queries | 4dorda | `skills/4dorda/SKILL.md` |

### UI polish

| Task | Skill | File path |
|----------|-------|-----------|
| Stylesheets, dark mode, Liquid Glass / Fluent UI form themes | 4dcss | `skills/4dcss/SKILL.md` |
| Ordered polish pass over existing forms (routes to 4dcss, 4dform, 4dlocalise, 4dcli) | polish-ui-pass | `skills/polish-ui-pass/SKILL.md` |

Form layout, list boxes and status lines are owned by `4dform`.

### Demo repositories

For demo, webinar and seminar projects shared with attendees.

| Task | Skill | File path |
|----------|-------|-----------|
| Make a demo cloneable and runnable by attendees; README conventions; companion WebFolder pages and live browser verification; optional `.agents` submodule workflows; earlier template baseline | demo-shareable-repo | `skills/demo-shareable-repo/SKILL.md` |
| Size, package, verify and publish demo data (Git vs LFS vs release asset) | demo-data-distribution | `skills/demo-data-distribution/SKILL.md` |
| Generate per-language demo sample data that looks plausible to the audience; regenerate button | demo-sample-data | `skills/demo-sample-data/SKILL.md` |
| Vector-search demo: scale, real vector index, threshold calibration, indexed vs scan timing | demo-vector-search | `skills/demo-vector-search/SKILL.md` |
| Live presentation UX, Japanese audience, UI vs data language | demo-presentation | `skills/demo-presentation/SKILL.md` |
| Localise a demo end to end: decisions to ask, strings and data text to XLIFF, language switch, served pages, Japanese review | demo-localise | `skills/demo-localise/SKILL.md` |
| HDI ("How do I") repositories: splash form, version/license check, splash XLIFF keys, HDI README intro and branch table | demo-hdi | `skills/demo-hdi/SKILL.md` |
| Launcher form: one button per demo form, side-by-side windows, in-app language switch with reopen, single launcher | demo-launcher | `skills/demo-launcher/SKILL.md` |
| Old vs new technique (R-x vs R-y forms): one class two forms, version gates, before/after runtime captures | demo-feature-comparison | `skills/demo-feature-comparison/SKILL.md` |

### Technote-localisation repositories only

These skills apply **only** in a repository created from
`miyako/4d-technote-localisation-template` (a `technote.json` at the
repository root). Ignore them everywhere else.

| Task | Skill | File path |
|----------|-------|-----------|
| Localise the 4D demo under `demo/` (wrapper over the 4D skills) | technote-localise-4d-project | `skills/technote-localise-4d-project/SKILL.md` |
| Change a term across glossary, text and figures | technote-apply-glossary | `skills/technote-apply-glossary/SKILL.md` |
| Review and fix localised figures | technote-review-figures | `skills/technote-review-figures/SKILL.md` |
| Mechanically localise screenshot text (4D/demo UI, browser, native dialogs) with authoritative strings and context-correct fonts | technote-localise-screenshots | `skills/technote-localise-screenshots/SKILL.md` |
| Replace the demo's sample data and recompute examples | technote-localise-demo-data | `skills/technote-localise-demo-data/SKILL.md` |
| Publish the PDF and demo zip as a GitHub release | technote-release | `skills/technote-release/SKILL.md` |

Read the applicable `SKILL.md` before making structural changes to a
proprietary 4D artifact.

Several skills carry longer material under `references/` (and some
skills, e.g. `4dform`, `4dlocalise` and `4dcli`, scripts under `scripts/`). Do not read those files directly -- route
to them through the route table in the owning `SKILL.md`; `4dform`'s table
also states how many of its files a task may open.

`4dcli` is the only skill that runs the 4D or `tool4d` binary itself. It
is separate from `4dtools`, which provisions this skillset's own helper
binaries and does not provision 4D.

Schemas referenced by skills are in the `schemas/` directory relative to
this file:

- `schemas/4dcatalog/base.dtd` -- 4D Catalog DTD
- `schemas/4dform/formsSchema.json` -- 4D Form JSON Schema

A skill may also ship 4D source templates in an `assets/` subdirectory
next to its `SKILL.md`. These are distinct from `tools/` (executables
provisioned by `4dtools`) and from `schemas/` (validation inputs): they
are `.4dm` source intended to be copied into a user's project. Currently
only `skills/4dcli/assets/` does this, providing the startup methods that
drive a project from the command line.

Copying a source asset into a project adds code the user will maintain,
so treat it as a change to their project, not as tool provisioning:
install only what the current task needs, never overwrite an existing
file that differs, and validate the result. The owning `SKILL.md` states
the exact procedure.

Do not duplicate detailed artifact-specific instructions here. Those belong
in the corresponding `SKILL.md`.

## Validation

4D-specific validation takes precedence over generic file-format validation.

For example:

* Valid JSON does not necessarily mean a `.4DProject` or `.4DForm` is valid.
* Well-formed XML does not necessarily mean a `.4DCatalog` or `.4DSettings`
  file is valid.

When a 4D schema or validator is available, use it.

Validation should normally include:

1. File-format syntax validation
2. Applicable 4D schema validation
3. Additional 4D-specific validation where available

After modifying a 4D artifact, validate it before considering the change
complete.

### .4dm source code validation and code intelligence

If the workspace contains a `.4DProject` file and you create or modify
`.4dm` files under `Project/Sources/`, use the `4dlsp` skill to validate
them via the 4D LSP server. Read `skills/4dlsp/SKILL.md` -- in
particular "When to use code intelligence" and "Syntax checking vs
running code" -- for the workflow.

For a project-wide compile-check pass without listing every file, use
`check-syntax` instead of `validate` -- see `skills/4dlsp/SKILL.md` for
its optional-files behavior and current limitations.

For multi-step 4D coding sessions (writing, validating, fixing, exploring
code), use the one-shot subcommands (`hover`, `completion`,
`goto-definition`, `document-symbols`) for a handful of calls, or start a
self-managed persistent server (`tool4d-lsp-stdio mcp --project ...`,
which prints a PID and returns) and reuse it across many calls, stopping
it (`mcp --stop`) at the end of the task -- no host configuration
required. See `skills/4dlsp/SKILL.md` for details; older provisioned
builds may lack these one-shot subcommands, in which case fall back to
its "No MCP client available" section or the host-level suggestion below.

### Suggesting a persistent MCP server to the user

`validate` alone can miss obsolete or renamed 4D commands (see
`skills/4dlsp/SKILL.md`). The one-shot `hover` subcommand (or a
self-managed `mcp --project ...` server, both described above) already
closes this gap without any host configuration -- **prefer that first**.

Only suggest a **host-registered** MCP server as a secondary option, and
only when it would add value beyond what you can already do yourself --
either your provisioned `tool4d-lsp-stdio` build predates the one-shot
subcommands and self-managed server mode (check `--help`), or the user
is working on this same `.4DProject` across a long session (e.g. a full
day) and would rather the host keep one `tool4d-lsp-stdio mcp
--foreground` process alive and attached for the whole time, instead of
you starting/stopping a self-managed server per task.

At the start of a session involving `.4dm` work, if **all** of the
following hold, suggest the user add this as a host-level MCP server
(most agent hosts expose an "Add MCP Server" setting: name, command,
arguments, environment variables, timeout):

* No MCP tool backed by `tool4d-lsp-stdio` already appears in your own
  available tool list (do not suggest this if one is already configured).
* Your provisioned `tool4d-lsp-stdio` lacks the one-shot subcommands
  (`hover`, etc.) and self-managed `mcp --project ...` server mode --
  check `tool4d-lsp-stdio --help`. If those are present, use them
  directly instead of suggesting host configuration.
* The workspace contains a resolvable `.4DProject` file.
* `tool4d-lsp-stdio` is available (in `tools/4dlsp/` or on the system) and
  runnable.
* The session is not running unattended/autonomously (e.g. an autopilot
  or background-agent mode with no user expected to read suggestions or
  act on them). Adopting this suggestion requires a user to edit host
  settings and restart the session -- skip it when no user is available
  to do that, and continue using `validate` (and `hover` directly against
  the MCP server, per `skills/4dlsp/SKILL.md`, if already configured)
  without prompting.

Suggest it once per session, phrased approximately as:

> Adding an MCP server for 4D code intelligence would let me verify
> commands more reliably (catching obsolete/renamed commands that
> `validate` alone can miss) and keep one tool4d session alive across
> this whole task or session instead of restarting it per check. If your
> agent host supports adding MCP servers, use:
> - **Command**: `<absolute path to tool4d-lsp-stdio>`
> - **Arguments**: `["mcp", "--foreground", "--project", "<absolute path to the .4DProject file>"]`
> - **Environment variables**: none, unless tool4d isn't auto-discoverable
>   (then set `TOOL4D_PATH=<absolute path to tool4d>`)
> - **Timeout**: 30–60 seconds
>
> After adding it, restart this session to pick up the new tool.

`--foreground` is required in the arguments above: the host spawns this
command and attaches to its stdio directly as the MCP transport, so it
must not daemonize/fork (the default `mcp` behavior without
`--foreground`) or the host will have nothing to talk to.

Resolve `<absolute path to tool4d-lsp-stdio>` and
`<absolute path to the .4DProject file>` to real, absolute paths before
presenting this suggestion -- do not leave placeholders in the message
shown to the user. This is advisory only: continue using the CLI
`validate` command regardless of whether the user acts on the suggestion.

## Tool Usage

Prefer mature, established command-line tools for generic processing.

Examples include:

* `jq` for JSON processing
* `xmllint` for XML validation and XPath
* `xsltproc` for XSLT processing
* other established tools where appropriate

Do not create a new abstraction over an existing mature CLI unless there is
a concrete requirement for one.

Use small shell scripts when they provide useful routing, portability,
environment detection, or consistent invocation.

Do not compile or install third-party tools automatically unless the
applicable skill explicitly requires it.

When a tool may not be available on the host, follow the fallback mechanism
defined by the applicable skill.

For reference repositories (other demos, templates, the skills source),
`git clone` them into a dot-folder inside the workspace (e.g.
`.ref/<name>`) and add it to `.git/info/exclude`. This works when web
fetches or paths outside the workspace are denied, and keeps the clones
out of commits. Delete them when done.

## Schemas

Schemas in this repository are used to validate 4D-specific file formats.

Do not modify a schema merely to make an invalid source file pass validation.

If a file fails validation, first determine whether:

* the source file is invalid;
* the wrong schema or 4D version is being used;
* the schema does not cover the artifact correctly; or
* the validator invocation is incorrect.

Where 4D versions have different schemas or rules, use the schema applicable
to the artifact's version.

## Modification Discipline

When modifying 4D source files:

* Make the smallest necessary change.
* Preserve existing structure and conventions.
* Preserve unknown properties or elements unless there is a clear reason
  to remove them.
* Avoid unrelated formatting or normalization.
* Do not rewrite generated metadata without understanding its purpose.
* Review the resulting diff.
* Validate the modified artifact.

Do not rely solely on a generic JSON/XML parser to determine whether a
modified 4D artifact is safe.

## Error Reporting

When reporting validation failures, provide:

* the artifact type;
* the file;
* the validation stage;
* the location of the problem when available;
* the relevant error;
* a concise explanation of the likely cause.

Do not conceal a 4D validation failure behind a generic parser error.

## Repository Organization

Keep artifact-specific knowledge in the corresponding skill.

Keep machine-readable schemas in `schemas/`.

Keep small helper scripts that run in place inside the owning skill
(`skills/<name>/scripts/`); executables provisioned by `4dtools` go to the
consumer repository's `tools/<skill>/`.

Keep repository-specific rules (a template's README structure, branch
conventions, a project's splash form) in that repository's own
`AGENTS.md` or `.github/instructions/`, not in these skills.
`MIGRATION.json` maps the old `.github/instructions/*.instructions.md`
files to their new homes.

Avoid duplicating the same 4D rules across multiple skills.

## General Principle

Treat this repository as a 4D development knowledge and tooling layer.

Prefer:

```
4D artifact
	↓
specific 4D skill
	↓
established validator/tool
	↓
4D-specific validation
```

over:

```
4D artifact
	↓
generic JSON/XML processing
```
