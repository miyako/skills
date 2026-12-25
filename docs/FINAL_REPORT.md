# Implementation report

**Status: partial; acceptance criteria are not yet met.** Baseline metrics,
an initial inventory, pilot safety corrections and several reproducible
utilities are implemented. The complete semantic inventory, substantive-rule
audit, systematic skill refinement, model-based routing
evaluation and six-model bake-off remain unfinished.

## Architecture and changes

Originally and currently, `4d-skills/AGENTS.md` routes to flat skill
directories; detailed references and schemas remain canonical in
`4d-skills/`. The router now explicitly describes primary-skill selection
and conditional retrieval. The pilot clarifies `4dlang` ownership, allows
`4dform` references to be revisited for verification, corrects the count of
its required checks, and reconciles unsafe `4dcli` cleanup advice with
PID-scoped shared-desktop guidance. Web-area capture now follows the same
run-owned PID rule rather than matching a window by owner and title alone;
the TCC troubleshooting guidance also requires approval for desktop capture
and sensitive-data copies, and scopes its locked-screen observation to the
observed run. No new GUI capture was performed. Subsequent targeted safety changes cover
data files, untracking provisioned binaries and historical tool-installation
examples. The eight bundled 4dcli startup-method contracts and installation
guidance were moved intact to a task-specific reference, with routes from the
entry point. Tool4d discovery and installation details also moved to a
linked reference; download examples require trusted provenance, safe staging
and collision checks, which no general installer currently implements.
Startup-method patterns moved to a linked reference with privacy, authorized
data and modified-capture safeguards. Failure observations were retained.
Specialized test diagnostics, watched synthetic-click procedures and
runtime failure examples also moved to linked references. The stale-instance
guidance preserves unsaved user work and treats an unchanged error line as a
clue rather than proof. No new runtime test was performed for this extraction.
The suite example now requires a final completion
marker and report rather than treating an individual `PASS` line as proof;
mocked shell runs cover partial output and failing exit status.
The compile example now requires a fresh scratch copy and checks for method
and report collisions before its overwriting `setText` call.
The LSP fallback retains the observed full-4D hang but stops only the
verified run-owned PID, never processes selected by project path.
The language pilot retains essential result-discriminator and construction
rules in its entry point while routing detailed JSON examples and the class
taxonomy to a reference. Updating its lookup binaries now follows the
existing explicit-approval gate for replacements.
The form pilot likewise routes the starting skeleton and form-method/window
examples to a reference while retaining method-binding essentials. Sample
geometry is explicitly contextual, and real-window resizing requires a
user-authorized watched test; no new GUI behavior was validated.
The Mandatory skill keeps
its approval and validation gates in the entry point, with version-scoped
experimental observations moved unchanged to a linked reference; its entry
point fell from 12,641 to 8,801 bytes, not measured tokens. The catalog
visualization section was moved intact to a conditionally loaded reference,
reducing the catalog entry point from 30,372 to 27,599 bytes; this is not a
token measurement. Other skills have not yet been systematically refined.
The project skill's historical token incidents and parsing observation now
live in a conditional reference; its entry point retains token verification
rules and the LSP blind spot and decreased from 17,279 to 16,483 bytes.
This is a byte comparison, not a token measurement.
The ORDA skill's bulk-import mapping, relation and partial-failure details
also moved to a conditional reference, with write-safety gates retained in
the entry point. The 21 R5 beta API documentation warns that attributes not
defined in the collection are Null; the guidance now explicitly cautions
against assuming omitted properties preserve existing values. This is a
documentation review, not a runtime test or token measurement.
The ORDA auto-merge guidance also records the 21 R5 beta API's exception
for Picture, Object and Text attributes stored outside records; that
exception was not separately runtime-tested. Isolated 21.3 LTS sequential
single-process tests found an unexpected result for a newly saved entity clone,
documented below; they do not establish a contradiction of the documented
multi-process contract.
Detailed host MCP setup guidance moved from the
router into a `4dlsp` reference, with a pointer retained in the router.
Observed compiled-mode diagnostic examples and the historical headless
fallback also moved to a conditional LSP reference. The entry point retains
the compile gate, negative control, existing anchors and process-ownership
rule. Settings changes in the reference are scoped to a disposable copy;
no new compilation was run for this extraction. The LSP entry point fell
from 37,699 to 33,662 bytes, not measured tokens.

The [ledger](rule-ledger.csv) records changed rules and selected reviewed
AI Kit and 4D language rules, including safer cleanup guidance. The
`4dsettings`, `4dstartup`, `4dcomponents` and `4dmodernise` entry points
and the modernisation references have also been reviewed against the baseline.
Component staging now places explicit stop gates between its check, install
and verify commands. The modernisation example preserves the unmatched
platform case and does not equate version availability with behavior.
Selected cross-skill references now identify their owning paths, and vector
demo guidance protects existing data with isolated copies and backups. The
project skill now preserves existing tokenization settings and treats token
diffs as review candidates rather than proof of invented tokens; prior
wrong-token observations remain. Compiler settings and candidate scratch
methods receive preservation and approval checks, and existing localized
menu and folder names are not renamed automatically. These changes are static
guidance and do not validate token mappings at runtime. The project entry
point's token verification requirement is reflected in the AI Kit,
modernisation and localization consumers. The project entry
point's major rule groups are also recorded against the baseline; its
references and version assertions have not thereby been validated. Both
project and CLI guidance now avoid an unconditional claim that an older
runtime works with a newer project; no older-runtime test was run. The
XLIFF generator rejects differing existing outputs and unsafe output paths,
and reuses identical files without writing them. Form localization defaults
to a dry run and requires reviewed input digests before an explicit apply.
Existing localization IDs, sources and `tips.json` are preserved until an
approved migration and consumer review. Runtime verification now requires
private non-colliding outputs and watched shared-desktop safeguards; no new
GUI verification was performed. Detailed legacy tooltip migration guidance
moved to a conditional reference, with preservation gates retained in the
entry point (25,156 to 24,468 bytes, not measured tokens).
Method-attribute batch operations likewise moved to a conditional reference,
retaining review and approval gates (14,765 to 14,214 bytes, not measured
tokens).
Per-tool launch-check examples moved to a conditional `4dtools` reference,
retaining provenance and execution gates (24,743 to 23,484 bytes).
FileMaker fixed-width guidance no longer treats ambiguous byte patterns as
encoding detection or silently substitutes unsupported characters. It also
preserves pre-existing catalog edits when investigating 4D rewrites.
The separately released fixerupper CLI v0.1.0 is an optional migration helper:
reviewed native plans supplement rather than replace the existing Python
helpers. Its bulk Mandatory operation is restricted to cases where every
affected field was explicitly approved; it can affect existing NULL records
and non-UI saves. Its other bulk operations likewise require approval for all
affected changes. Safe release extraction and collision-free installation
are required, but no general installer implements those checks. The release's
licenses and platform signatures must be preserved.

The CSS audit clarified that JSON wins over ordinary stylesheet declarations,
while `!important` can override it according to the 4D 21 R5 beta reference.
The button and dark-mode references now use the same qualified precedence.
Theme migration now separates inspecting shared-rule effects from authorized
edits, retains the CSS-managed geometry pattern, and does not infer general
clickable-picture impossibility or sufficient contrast from isolated examples.
Platform files are an organization convention rather than a requirement for
theme media queries, observed size clamps are not universal, and list-box
meta-source discovery covers project and table forms.

Demo packaging now stages selected data companions instead of archiving the
entire data directory, rejects known excluded or symlinked content in the
staging tree, and protects independent backups. Synthetic macOS fixtures
exercise the documented `ditto` example; they are not a 4D data-integrity
test. Demo captures and language switching now protect existing outputs,
unsaved edits and unrelated windows. Theme changes require shared-rule
impact review, and warmup downloads require authorization. The launcher
example now states its equal-width assumption and limits worker ownership to
its demo windows. The comparison guide checks form bindings instead of
assuming a shared class guarantees identical behavior and scopes a measured
offset to its observed case. Presentation guidance reviews automatic sample
actions and does not assume every audience needs en/ja; no new GUI behavior
was validated. Destructive sample-data regeneration now requires an
authorized disposable target and independently verified backups of existing
data; the generator was not run.

Shareable-demo guidance now treats scheduled direct pushes as a separate
owner choice and protects legitimate close and cleanup behavior. Its
workflow template passes the default branch through an environment variable
rather than interpolating it into shell source. Compatibility values no
longer claim to prove the minimum supported 4D release; actual APIs,
dependencies and builds must also be checked. These are documentation and
template changes: both workflow examples parsed with PyYAML and their
shell snippets passed `bash -n`, but neither live GitHub Actions nor 4D
runtime behavior was validated.

Compiler-diagnostic guidance now treats the context helper as a lexical aid,
allows evidence-backed repair of malformed strings or comments, and stages
form-editor repair on a copy. The missing-picture and native plug-in
ownership entry points were also reviewed. These are static reviews, not
compiler, form-editor or native host executions.

Localization references now protect source data and page-number mappings,
match Japanese locale variants, and require validation of stored-enumeration
selection indices. The web-page example defers its translation script until
the body is parsed, excludes code and editable text, and qualifies its URL,
locale and user-content assumptions. A simulated-DOM Node fixture exercised
the translation and exclusions; no browser test was run. The glossary
workflow now stops after a commit-only
request, checks the index for unrelated work and searches terms literally.
Demo localization now distinguishes plain form data from an instance of
the expected form class and validates the agreed target languages.
The technote project wrapper now routes both documented dialog modes and
protects existing files from test-output and ignore-rule changes.
The presentation checklist now follows the chosen appearance policy rather
than requiring every form to pin a color scheme.
The HDI guide now treats its worker and branch conventions as examples and
aligns data regeneration with the sample-data owner's approval gates.
The UI polish router now preserves ambiguous or externally referenced form
objects and intentional styling, and gates data-changing interaction checks.
The CSS owner likewise calls for impact review before removing per-object
overrides and avoids unapproved shared-desktop appearance changes.
The method-visibility guide now treats syntax as a review indicator rather
than automatically overriding an entry point's existing visibility.
Figure review now protects build outputs and later indexed label mappings
when splitting OCR lines.
The technical-note release workflow runs preflight in an isolated copy and
uses separately authorized operations and explicit reviewed asset paths;
no release was published.
ORDA query guidance distinguishes parameterization from
authorization and treats vector comparison differences as an investigation,
not proof of one cause. The vector demo and data-distribution guides also
treat matching results as query-specific evidence rather than proof of index
correctness.
Embedding guidance now limits server termination to verified run-owned
processes and avoids attributing ranking differences to a single cause.
Its baseline model acceptance rules and observations remain recorded but
have not been independently established as universal.
Those changes were static guidance; the later isolated ORDA query test is
described below.

The dBase, Db2, Access, Paradox, SQLite and Clarion mapping references now
require reviewed per-field conversion choices, preserve uncertain values,
and distinguish decimal exactness from binary floating-point range. The
Access reference also corrects the Date/Time and 64-bit catalog mappings.
These are static mapping corrections, not executed imports or proof of
runtime equivalence.

The challenge validation harness now validates the full specification before
running commands and requires a fresh evidence directory; logs and reports
are created exclusively, preserving prior attempts. Three fixture regressions
cover existing outputs, colliding gate names and invalid later gates. The
challenge references retain the distinction between a prior worked example
and evidence for a new trial; no new challenge was run.

The form reference audit reconciled SVG rendering-only edits with the
documented trailing-star variable/field form, distinguished picture paths
from data-source expressions, and qualified schema and renderer claims.
The 21 R5 beta command reference was consulted; these edits were not
validated by a new 4D runtime test.
The audited shape and container references also distinguish observed static
group-box rendering from runtime evidence and scope the white-rectangle
workaround to its recorded build.
The next form-reference review preserved a documented conflict between
combo-box same-value click observations and 21 R5 beta event documentation,
and qualified unverified grid-border and popup-event claims. No new runtime
event or rendering test was run.
The dropdown example now reads the selected collection element by index,
matching the reference's warning about a potentially stale `currentValue`;
the earlier mouse-down claim is qualified against the official event
reference. Form-refactoring guidance also requires an independent backup and
approval of matched object removals. These changes have not been tested in
a new 4D runtime session.
The picture-input reference now distinguishes an SVG picture update from
an independent XML DOM update. Ruler event and tab-collapse observations
are qualified; the web-area example disables method access by default.
The hierarchical-list move example no longer deletes an item before
handling end-of-list drops and failure recovery. Input guidance preserves
edit buffers and warns that hiding focus affects keyboard accessibility.
The fake-button helper now defaults to a dry run and writes only a new
review file; ambiguous or shared geometric matches are skipped. It no
longer supports the former multi-file in-place interface. Geometry cannot
prove that removing a referenced object is safe, so manual review and
approval remain necessary.

All seven bundled compiler-message indexes match the 278 catalog IDs,
family routes, English source text and localized text or fallback after
Markdown whitespace normalization. A regression now checks this; it does
not verify translations against the original 4D compiler resources.

Selected ORDA guidance now requires per-field decisions instead of blanket
NULL mapping, preserves unsaved edits before a reload, checks the selection
of entities that failed to drop, and treats bulk imports and deletions as
authorized writes with possible partial outcomes. The original 21.2 test
observations remain documented; these corrections are not a new 4D runtime
test.

The catalog guide now treats destructive and type-changing changes as data
migrations requiring approval and an independent recoverable backup outside
disposable worktrees. Removing a table no
longer implies deleting foreign-key fields in other tables. Diagram examples
write to a fresh scratch path rather than potentially overwriting an
adjacent file; the diagram binary was not run for this documentation change.
The deterministic catalog UUID example is scoped to isolated fixtures and
does not claim global uniqueness or historical ID tracking; the reserved-name
examples are explicitly non-exhaustive.
The former line-oriented duplicate-UUID grep was replaced by a deterministic
XML parser that checks definition elements without fetching external DTDs.
It rejects internal DTD subsets and does not validate UUID format, references,
historical IDs or runtime behavior.
Catalog and form validation examples now resolve schemas from the skillset
root while invoking tools from the consumer repository. Their path wiring
was tested in a disposable consumer with mock tools; system `xmllint`
also validated the bundled sample catalog against the local DTD.
The form done-gate also requires inspecting LSP diagnostics rather than
treating a zero exit status as proof that no errors were reported.

The bug-report runner now executes reviewed reproductions on separate project
copies and fresh data paths, refuses an existing output directory, preserves
failure diagnostics locally, and checks result markers and table counts.
Packaging uses an unmodified filtered snapshot. Copies are not a security
sandbox and exclusions cannot guarantee sanitization; all artifacts require
review before sharing. Essential reproduction dependencies and authorized
entry points are documented rather than forcing a misleading standalone
claim. Report attachments use a separate archive path even
when the project folder is named `report`. Fake executables exercise these
paths; no live 4D reproduction was run for this change.

The existing integrity checker's approximate ATX heading slugs now preserve
literal underscores and account for duplicate-anchor collisions; a stale
screenshot-pattern fragment was corrected. It does not fully model GitHub
rendering, HTML anchors or other heading forms.

Project-reference review preserved dependency selection, component-release
policies, menu and hosted-CI diagnostics. Menu wrappers are removed only when
unused and separately approved; BOM preservation no longer uses a fixed
temporary filename. The layout example no longer presents disabled forced
login as a production baseline. Hosted-CI guidance preserves existing caches
and unrelated workflow permission settings; no workflow or repository setting
was changed.

The form list-box reference retains its display defaults and exception but
now proposes candidates read-only instead of rewriting every existing form
before review. Its documented snippet accepts UTF-8 BOMs and schema-valid
null pages and rejects invalid containers in isolated regression fixtures. The hierarchical
list guide retains its earlier downward-offset suggestion as unverified, not
as a production move implementation. A prior list-selection timing claim is
also retained as unverified rather than generalized. The screenshot reference scopes its reproducible-hash
observation and distinguishes visual checks from source and runtime
validation; no new renderer or live 4D run was performed.

Additional form-reference review puts preview output in fresh private
directories, protects existing form appearance and owned processes, and
marks image-density checks and indirect button probes as limited evidence.
Printing guidance now scopes measured margins and legacy-layer advice to
the affected setup; no new printing test was run.
It preserves scoped printer observations and explains that timer queues
mutate their input collection. These are documentation changes, not new
runtime tests; the PowerShell example was not executed locally.

The geometry reference retains its measured offsets and calculator formulas
as estimates rather than universal rendering guarantees. The selected-text
clipboard example remains available but now states its confidentiality and
user-intent constraints. This was a targeted partial review of the input
interaction reference, not a review of every rule in it.

The form-concepts reference now reconciles selection event guidance with
the list-box reference, distinguishes filesystem aliases from application
sandboxing, and routes CSS precedence and expression-backed values to their
owners. The recommended skeleton is not presented as a universal set of
schema requirements, and JSON reserialization is not described as
byte-identical. These are static consistency corrections, not new runtime
observations.

The form done-gate now resolves its bundled helpers from the skillset root.
The object-method and documented-rule helpers reject missing or empty inputs
instead of reporting success; the latter also checks an explicitly supplied
form directory. Synthetic consumer-root subprocess tests cover these paths
and check that missing files are not ignored during validation.
The form layout/property audit also rejects an empty form list or invalid
project path rather than returning a successful zero-form result. The layout
calculator rejects missing, negative or malformed selected pages instead of
reporting an empty overlap check. Both the calculator and property audit
accept `null` page entries, as shown in the 21 R5 beta form documentation
and allowed by the bundled schema. A separate isolated 21 R5 form-load
test verified an object on page 1 with null page 0, not GUI behavior.
Both helpers also accept UTF-8 BOM-prefixed forms without modifying them.
When `boon` is unavailable, the form skill now documents an optional
already-installed Draft 4 validator. Its example also rejects non-object
roots, which the current schema alone permits. An isolated `jsonschema`
environment checked a valid form and invalid fixtures; this is not a
`boon` or runtime check. The four form validation helpers also reject
non-object roots. The object-method audit checks events on each binding,
including when multiple objects share a method. The documented-rules helper
uses the bundled schema's separate date and time format patterns instead of
an inaccurate shared list, and checks entries on every page even if names
repeat.
Other localization, embedding, validation-harness, screenshot and button
examples now resolve helper paths from the skillset root; help invocations
were checked from a temporary consumer root. Screenshot flattening guidance
also identifies its in-place write and requires a separate review copy.

Icon and picture-button review retained the state and frame conventions and
linked the SVG guidance to the existing version-specific headless capture
limitation. Form assessment no longer treats CI tool4d capture as
categorically unavailable, and CLI guidance distinguishes the feature and
LTS release trains. No new version-comparison or image-format test was
performed.

Selected technote workflows now preserve independent source-data backups and
existing build artifacts, avoid unconditional commits or working-tree
cleanup, and distinguish temporary project copies from sandboxes. Release
instructions remain gated by explicit authorization; no release was made.
Screenshot and diagram review also protect existing generated images; the
companion-browser guidance does not treat local networks or CORS as an
authorization boundary.

The FileMaker migration guide now preserves original dumps and unresolved
rows, requires authorization for NULL mapping and derived data changes,
and treats the historical unknown-code parser patch as an experiment rather
than proof of a complete extraction. Archive and output collision gates are
explicit; a safe general extractor remains unavailable. Its container-picture
reference also marks the incomplete decompression sketch as non-executable and
requires ambiguous segments and recovery limitations to remain visible.
The project router now repeats that an extraction dump alone does not prove
completeness.

The DBF, Paradox, TPS, IXF, SQLite and Jet reader guides now route through
shared private-output safeguards and require approval before untracking.
Historical build examples are gated against overwriting installed binaries.
Live SQLite and Paradox sources require consistent snapshots rather than an
assumption that independently copying active files is safe.
The Jet guide now explicitly treats exports as potentially incomplete or
lossy, protects original dates, and warns about command-line password exposure.
All six reader guides now align with the FileMaker rule for approved synthetic
demo-date shifts in a separate derived dataset and require approved isolated
targets for rebuilding port data.
The dBase guide also calls for an owner decision about deleted records and
capacity checks before loading large tables. The Clarion guide treats
date-like numeric ranges as candidates rather than proof of a date field.
The IXF guide preserves CHAR padding by default and treats inferred float
byte order as unconfirmed until checked against source values.
The SQLite guide likewise avoids inferring date or Boolean meaning solely
from observed value ranges.

The tool-provisioning entry point links to preserved per-tool details and
historical recipes instead of embedding them. It now consistently identifies
the separately released tools, stops on unsupported Windows architectures,
and aligns source builds with explicit user authorization and the existing
installation gate. The moved recipe bodies were compared to the prior
revision. The entry point fell from 35,960 to 24,386 bytes; this is not a
token measurement. The subsequently added catalog link brings it to 24,477
bytes. PowerShell execution was unavailable locally.

The LSP guide retains the user-directed one-shot/self-managed preference and
never suggests host registration. Its self-managed protocol details now live
in a reference; stopping a server requires verified task ownership. The
documented position calculation counts UTF-16 code units for LSP's default
encoding and notes that a negotiated alternative must be respected. The
example was tested with a supplementary Unicode character, not against a
live LSP server.

The router now points to the tool owner's capability catalog rather than
embedding it, requires verified ownership before stopping a server, and
limits reference-clone cleanup to this task's own scratch paths. It no
longer states that topic ownership has already been fully established,
and its reference-reading guidance matches the form pilot's task-based
selection rather than implying a fixed file limit.

The optional token-measurement utility records hashes of recognized local
tokenizer configuration and vocabulary files without loading model weights.
It records separate operator-supplied model and tokenizer identifiers.
Those hashes are partial provenance, not proof of those identifiers or the
claimed revision, nor an exhaustive list of tokenizer inputs.
An optional explicit separator joins ordered files for a single tokenization
and configurable knowledge-budget check; mocked tokenizer tests verify the
boundary and special-token handling. This is not a full chat-prompt count.

The ledger is **not** an exhaustive ledger of original substantive rules. No existing
skill, schema or reference was removed. The historical workflow advice
replaced in the pilot is recoverable from the baseline Git revision.
Of 139 baseline Markdown files, 139 have at least one ledger source entry and
none lack one. A source entry is not proof of inspection or complete rule
coverage; non-Markdown sources are excluded from this count. The preservation
tool emits the unmentioned paths as an audit queue.
Its optional section queue compares baseline ATX headings with exact
normalized ledger heading text: 342 of 1,835 headings match and 1,493
are unmatched candidates. These are not counts of audited or missing
rules: grouped descriptions, duplicate names, preambles, Setext headings
and non-Markdown content require separate review.
Against the original baseline, the file-level preservation check reports
64 unchanged canonical files, 116 changed files, 35 added files and
no removals. This comparison checks bytes and executable bits; it does not
prove that every substantive rule has been identified or reviewed.

The inventory enumerates tracked repository entries, file sizes and hashes,
executable bits, symlinks and submodule IDs, as well as lexical links and
version/tool mentions. It excludes untracked files, submodule contents and
its own self-hash; semantic completeness and ownership are not established by
these detections. The generated [Markdown summary](INVENTORY.md) reports
per-skill and reference sizes without treating them as token counts.
The reference reachability scanner finds no unreached Markdown references
among the 114 tracked Markdown references by its literal-path rules; this
does not prove an agent will select them appropriately. It reports no
unresolved local-path candidates or possible cross-skill-owner references
under its literal-path rules. Markdown links are resolved relative to their
containing file; a matching skill-root path cannot hide a broken nested link.
This does not establish semantic ownership.
The scanner reads current tracked files by default; `--inventory` selects
a saved inventory and `--check` returns nonzero for review candidates.
`skill_links.py`
now uses the same skill-path detection as the bundle generator; the
previous narrower inventory missed paths for 15 skills. It reports explicit
link cycles rather than
claiming these are hard dependencies; its largest mutually reachable group
now has 25 skills, so conservative bundle closure can be large.
Its `--check` mode fails for missing explicit `SKILL.md` targets. The
missing-target report now uses the inventory's separate missing list rather
than a graph already filtered to existing skills.
`skill_bundle.py` packages a committed
canonical snapshot reproducibly with a manifest; profile roots now come from
the selected commit rather than the working checkout. Optional token measurement
reports unavailable implementations rather than estimating. Six derived
task profiles conservatively include their explicit-link closure and
resources; they do not prove semantic dependency completeness. Complete
dependency resolution and broader technical regression coverage are not
implemented.

## Evidence

`test_skill_routing.py` checks 16 representative router rows for expected
owners, supporting skills and unrelated skills. These static assertions do
not demonstrate actual model selection. The separate hand-authored fixture
expands to 151 cases: two positive and one negative case for each of the 49
skills, plus four multi-skill cases. The fixture's integrity and coverage
are tested; its cases have not been evaluated by a model.

| Check | Result |
|---|---|
| `python3 -m unittest discover -s .github/scripts -p 'test_*.py'` | 204 passed and one skipped under the default interpreter; the optional Draft 4 fallback regression also passed separately in the isolated validator environment |
| PR 246 helper test suites | 16 passed: 4 exporter, 6 button and 6 scrollable-area tests; fake process and isolated fixtures, not a 4D runtime validation |
| `python3 .github/scripts/validate_skills.py` | Passed: 49 skills, 165 Markdown files |
| `python3 .github/scripts/check_skill_integrity.py` | Passed: 49 skills, 165 Markdown files |
| `python3 .github/scripts/skill_links.py --check` | No missing explicit `SKILL.md` targets detected; the larger mutually reachable group still requires semantic review |
| `python3 .github/scripts/reference_reachability.py --check` | 114 Markdown references reached; no unresolved local-path or cross-owner candidates; not a semantic or non-Markdown resource audit |
| `python3 .github/scripts/knowledge_guard.py --base cecb2bb --check-ledger docs/rule-ledger.csv` | 60 unchanged, 120 changed, 36 added, none removed; all changed files have ledger entries, not necessarily every rule |
| Released fixerupper v0.1.0 on macOS | Verified archive SHA-256 and executable signature; isolated synthetic button and scrollable plans checked read-only planning, confirmation, no approvals, altered/stale rejection and selective application; synthetic Mandatory planning and bulk application also checked. No Windows/Linux or real-project runtime test. |
| JSON Schema Draft 4 validation with `jsonschema` 4.26.0 | Both tracked `DropdownExamples/form.4DForm` files passed `formsSchema.json`; this was not a `boon` or runtime check |
| `cargo test --locked` in `vendor/dbf2json`, `vendor/ixf2json`, `vendor/sqlite2json` | Passed; DBF and SQLite first needed dependencies unavailable in the offline cache |
| `cargo test --locked --offline` in `vendor/px2json`, `vendor/tps2json` | Passed: PX 23 tests; TPS 42 tests |
| Isolated `tool4d` compilation | 21.3 LTS build 100719: copied root `DropdownExamples` project compiled with `success: true` and no errors; no GUI behavior exercised |
| Sample-data resource lookup | 21 R5 build 100233 compiled the documented lookup and read an English JSON fixture in an isolated project; forcing empty and nonexistent paths exercised the fallback. Destructive regeneration was not run. |
| ORDA save-failure handling | 21 R5 build 100233: isolated synthetic data produced a returned stamp-conflict status and the example raised error 1001; a separate duplicate-primary-key attempt entered `Catch` before `save()` returned. No form interaction tested. |
| ORDA indexed and null queries | 21 R5 build 100233: fresh synthetic longint records produced two range matches and one literal-null match; binding `Null` produced zero matches. |
| ORDA selection copy | 21 R5 build 100233: adding to a query selection raised 1637; adding to its copy succeeded. No list-box interaction tested. |
| ORDA auto-merge | 21.3 LTS build 100719: a newly saved entity clone produced a successful auto-merge status with a changed longint stored as Null; a related run exited on signal 11. Loaded-entity controls preserved both changes. Sequential single-process tests; multi-process behavior, scope and cause are unresolved. |
| ORDA same-field merge conflict | 21.3 LTS build 100719: independently loaded entities changed the same synthetic longint; the second save returned `dk status automerge failed`, preserving the first value. |
| Null-page form load | tool4d 21 R5 build 100233 loaded a synthetic form with null page 0; `FORM GET OBJECTS` found its page 1 object. No GUI behavior tested. |
| Isolated 4D language and LSP tools | Release v0.1.12 macOS arm64 lookup binaries returned the expected JSON Parse and Entity.save results. LSP 0.3.0 with tool4d 21 R5 build 100233 reported zero diagnostics for the synthetic query method and a syntax error for a deliberately broken control. |
| Isolated `project_form_to_image` capture | The bundled method produced a valid 700×381 PNG of the copied root form; static template only |
| Six-model evaluation | Not run |

For the ORDA check, a disposable copy of the `4dbugreport` repro template
used a fresh data file and a temporary startup method. It saved a synthetic
`Sample` entity, cloned it, saved a change through the original, then
attempted to save the stale clone. The save returned `success: false` and
the documented `throw(1001; ...)` was found in `Last errors`. A separate
fresh-data attempt to save a duplicate ID entered `Catch` before `save()`
returned. Tool4d ran with `--create-data --headless --skip-onstartup
--startup-method=SaveFailureCheck`; expected duplicate-key and stamp errors
appeared on stderr. This does not test the form edit-buffer path or other
versions.

For the ORDA query check, a fresh data file contained four synthetic
`Sample` entities with IDs 1–4 and nullable longint `value` set to 10, 20,
30 and unset respectively. `value >= :1 and value <= :2` with 20 and 30
returned two entities (first ID 2 ordered by ID). `value = null` returned
one, while `value = :1` with `Null` returned zero. Tool4d used
`--create-data --headless --skip-onstartup --startup-method=QueryCheck` on
the disposable project. This tests that field and build only.

For the selection check, two synthetic `Sample` entities were saved in a
fresh data file. Adding the second to a query selection containing the
first raised error 1637; adding it to `.copy()` succeeded, leaving the
original length at one and the copy at two. Tool4d used
`--create-data --headless --skip-onstartup --startup-method=SelectionCheck`.
This does not test list-box rendering or relation selections.

For the null-page form check, a disposable repro-template project contained
a synthetic form with `pages` set to `[null, {"objects": ...}]`. Tool4d
21 R5 build 100233 ran with `--dataless --headless --skip-onstartup
--startup-method=NullPageCheck`; the startup method loaded the form and
recorded `Find in array($names; "ProbeLabel") = 1` from `FORM GET OBJECTS`.
The process exited zero and the fresh result file contained that value. No
GUI interaction or other build was tested.

For auto-merge, a disposable catalog had `Sample.ID` as its primary key and
two nullable longints, `value` and `other`. With fresh data on 21.3 LTS
build 100719, the following sequential single-process core sequence produced `success: true` and
`autoMerged: true`, but the final stored row was `value: 2, other: null`,
not `other: 3`:

```4d
$first:=ds.Sample.new()
$first.ID:=1
$first.value:=1
$first.other:=1
$seedStatus:=$first.save()
$stale:=$first.clone()
$first.value:=2
$firstStatus:=$first.save()
$stale.other:=3
$mergeStatus:=$stale.save(dk auto merge)
$storedAfter:=ds.Sample.all().toCollection("ID,value,other")
```

Before the merge, the stored row was `(2, 1)` and the clone was `(1, 3)`;
both initial saves succeeded. A related fresh-data test using an
`extraValue` field exited on signal 11 before its post-merge artifact. Two
controls on the same LTS build, using either two independent `get()` calls
or a clone of an entity freshly loaded with `get()`, stored both changed
values. Two 21 R5 build 100233 attempts also exited on signal 11 without a
final result. The cause and generality are unknown; this does not establish
behavior for other entity lifecycles, field types or multi-process usage.
The documented contract specifically discusses changes by another process
or user; these probes do not directly test that scenario. No user data was used.
A separate fresh-data 21.3 test loaded two entities with `get()`, changed
the same longint to 2 and 3, then auto-merged the second. It returned
`success: false` and `dk status automerge failed`; the stored value remained 2.

For the language and LSP checks, the three v0.1.12 macOS arm64 release
archives were downloaded with `SHA256SUMS` to a new private scratch
directory, checked against that manifest, inspected for safe members and
staged without overwriting existing files. `codesign --verify --strict`
passed for all three binaries; notarization was not independently checked.
The archive SHA-256 values were:

| Asset | SHA-256 |
|---|---|
| `tool4d-lsp-stdio-macos-arm64.tar.xz` | `1a85109566035ff3ec025400b9b1e8b23b9de2bd7edf58eed2930bc38ede4b33` |
| `4d-language-classic-macos-arm64.tar.xz` | `52e227897f10af069cfb53c15a8eeee7476f8d12748ada79a2149904a7f1e067` |
| `4d-language-oop-macos-arm64.tar.xz` | `9f24f92906a84f84d1842472769bfb4f9dae84fc00de03b6341d7b50dd95921b` |

The classic `query 'read a json file' --limit 3 --json` included
`JSON Parse`; `member Entity.save --json` returned a member with an Object
return type. The OOP snapshot reports compiler build 21R5.100156. For the
LSP, a disposable project contained the previously executed `QueryCheck`
and a separate method with invalid syntax. `validate --json --tool
<21R5.100233 executable> --workspace <copied Project>` returned zero
diagnostics for the former and one severity-1 syntax error for the latter;
the process exited 1. This validates the control and those two files, not
full compiled-mode checking or other projects.
With `check-syntax --json` anchored on `QueryCheck`, the same tool4d
reported seven project methods and the syntax error in the unopened
negative-control method; it exited 1. This is a project-specific negative
control, not proof of complete compiler coverage.

For the sample-data lookup, a temporary copy of `Project/` had an
`Resources/en.lproj/sampleData.json` fixture beside it. The first 4D block
from `demo-sample-data/SKILL.md` was installed as a temporary startup method,
followed by a write of `$data.probe` to a new `/PACKAGE/probe-result.txt`
and `QUIT 4D`. Tool4d ran with `--dataless --skip-onstartup` and that
startup method. Separate copies set `$path` immediately after the lookup
to `""` or a nonexistent absolute path to exercise both English fallback
cases; all three runs exited 0 and wrote the fixture's expected value.
This does not test data regeneration.

The original metrics and baseline integrity results are in
[BASELINE.md](BASELINE.md). No token counts were measured; see
[TOKEN_REPORT.md](TOKEN_REPORT.md). The benchmark was not run; see
[BENCHMARK.md](BENCHMARK.md). No inference outcome or token-efficiency gain
is claimed.

The fixerupper release's macOS executable passed `codesign --verify --strict
--all-architectures`. The release workflow reported accepted notarization, but
local `spctl --assess --type execute` rejected the standalone executable as
not an app; this is **not** an independent notarization verification.

The root bundled form was inspected by `check_object_methods.py` (one form,
no unwired object methods) and `form_audit.py` (zero findings, menu check
skipped because `menus.json` was absent). The corrected
`check_documented_rules.py` reports three input objects without an explicit
`multiline` property and one menu bar review notice; the form was not changed.
An earlier direct-form invocation did not inspect the form and is not evidence
of a clean rules check. These are static checks, not 4D runtime validation.
An isolated copy of the root `Project/DropdownExamples.4DProject` was opened
with tool4d 21.3 LTS build 100719 and compiled as described below.

The bundled bug-reproduction catalog passed `xmllint --noout --nonet
--dtdvalid` against the local DTD with the system `xmllint`; the expected
blocked-network DOCTYPE warning appeared. This was a static grammar check,
not an import or runtime test, and it did not use the provisioned tool path.

The form schema check used `jsonschema` 4.26.0 in an isolated Python
environment:

```sh
python -c 'import json; from pathlib import Path; from jsonschema import Draft4Validator; s=json.loads(Path("4d-skills/schemas/4dform/formsSchema.json").read_text()); Draft4Validator.check_schema(s); v=Draft4Validator(s); [v.validate(json.loads(Path(p).read_text())) for p in ("Project/Sources/Forms/DropdownExamples/form.4DForm", "4d-skills/Project/Sources/Forms/DropdownExamples/form.4DForm")]'
```

For the runtime check, an isolated copy of the root `Project/` was given
a disposable startup method using `Compile project` with targets
`arm64_macOS_lib` and `x86_64_generic`, writing its result under `/PACKAGE`
and then calling `QUIT 4D`. Tool4d ran with `--dataless`,
`--skip-onstartup`, and that startup method. It returned exit code 0 and
`{"success": true, "errors": []}`. The source project was not modified.
This does not demonstrate GUI behavior, event dispatch, or complete
form-method coverage.

The temporary method was:

```4d
MESSAGES OFF
var $r : Object:=Compile project({targets: ["arm64_macOS_lib"; "x86_64_generic"]})
File("/PACKAGE/compile.json").setText(JSON Stringify($r; *))
QUIT 4D
```

To reproduce, copy `Project/` to a new disposable directory, add that
method as `Project/Sources/Methods/copilot_compile_check.4dm`, and set
`SCRATCH` to that directory and `TOOL4D` to the compatible executable:

```sh
"$TOOL4D" --project="$SCRATCH/Project/DropdownExamples.4DProject" \
  --dataless --skip-onstartup --startup-method=copilot_compile_check
cat "$SCRATCH/compile.json"
```

For the capture check, the bundled `project_form_to_image.4dm` was copied
into the disposable project's methods, then tool4d was invoked with
`--startup-method=project_form_to_image` and
`--user-param="DropdownExamples:1:$SCRATCH/form.png"`, plus the same
project, dataless and skip-on-startup flags. The output path was new. The
run exited 0; `file` and `sips` confirmed the PNG and its 700×381
dimensions, and visual inspection showed the dropdown form layout. This
is a static template, not an `On Load` or event-dispatch test.

## Static workflow walkthroughs

These are route and prerequisite checks, not completed development tasks:

| Workflow | Route and remaining uncertainty |
|---|---|
| 4dproject | The root form example has a `.4DProject` with compatibility version 2130; the separate `4d-skills/Project` example has no project anchor. |
| 4dcatalog | The repro template passed the local DTD check above; runtime acceptance remains unknown. |
| 4dform | Both bundled examples passed the Draft 4 schema; the copied root form produced a static 4D screenshot. Runtime wiring and event behavior remain unverified. |
| 4dlang | The isolated release lookup tests above returned expected classic and OOP results; they do not prove every lookup or target version. |
| 4dlsp | The isolated release validation and negative control above exercised the pinned 21 R5 tool4d; compiled-mode and other-project coverage remain separate. |
| 4dcli | The copied root example compiled headlessly as described above; task-specific behavior and GUI execution remain untested. |
| 4dorda | Synthetic tests exercised save conflicts, duplicate keys, indexed and null queries, and query-selection copies. The form edit-buffer path and list-box behavior remain untested. |
| create-new-application-from-brief | A real run requires an explicit challenge, isolated project, durable evidence and external deadline controller; none was started. |

## Remaining work

Audit every original skill and substantive rule, resolve any verified
contradictions without losing knowledge, validate the pilot, and perform
systematic refinement. Implement complete dependency and reference checks,
execute and independently assess the routing
cases, and expand technical regressions and functional dry runs. Complete the controlled
benchmark only with the required local models, tokenizers and consistent
runtime available. Update this report with actual outcomes before claiming
the mission complete.

The generic historical `4dtools` download examples lack checksum,
archive-path and collision protections. They are explicitly gated from
execution; a safe general-purpose installer has not been implemented.
The SQLite reader's summary now distinguishes read-only database contents
from separately written exports and the optional `--in-place` shared-memory
sidecar, consistent with its detailed guidance. Its usage examples no longer
promise row order or representative samples: the engine's query has no
`ORDER BY`. The raw WAL parser and in-place SQLite engine are distinguished
when describing use of the shared-memory index; the guidance also notes that
in-place reads can update it and delay checkpoint progress. The SQLite skill
entry point was compared against the baseline by rule group; this is not a
runtime test of every reader option. Its mapping reference now requires
reviewed money conversion, key capacity, uniqueness across write paths and
approval before cache regeneration. Timezone preservation and search and
spatial semantic checks are explicit; these are migration safeguards, not
validated target behavior.
The dBase reader guidance now treats encodings as file-specific, distinguishes
blank and overflow-derived nulls, and compares counts against the selected
record population. Its mapping reference retains datetime, OLE, compound-key,
referential-integrity and record-pointer knowledge while requiring explicit
review and preservation of source semantics. No new dBase runtime check
was performed for this review.
The `fourdform` installer now refuses differing companion files during a
fresh install and reuses identical files. `--replace` remains an explicit
replacement path and the skill requires the user's approval for it.

PR #246's conversion references, exporter helper and two focused migration
skills were integrated with review-first and isolated-copy safeguards. The
user resolved its Mandatory conflict by retaining explicit per-field approval:
the uniform `set_mandatory` macro is opt-in only after approval of every
affected field, with existing NULL records and non-UI saves assessed. The
helpers' fake-process and fixture tests do not establish GUI equivalence.

AI Kit streaming guidance distinguishes wire `choices[].delta.content`
from the wrapped `OpenAIMessage` computed `.text` accessor. It preserves
the earlier 21.2 / AI Kit 21R4.2 observation without claiming a version
split; a 21.2 local invocation timed out and is not a pass. The reference's
HTML examples insert user and model content through
`innerHTML`; a warning prohibits using them as written with untrusted input.

The inspected `4d/4D-AIKit` source includes the accessor in tag `21.2`
(`fe3e95b162bae77bc2e5a0f10f0704c0e7227f4b`); the three streaming classes
are identical between tags `21R4.2` (`3423c208a2ee8f8e1da16ec99a3519b92d0c4130`)
and `21R5.2` (`20f74c9ed6485aed88c7e647458252b3985c6a8a`).
Another research session ran the repository's `test_openai_stream_sse`
startup method with tool4d 21 R5 build 100233 on temporary data and obtained
exit code 0. Its intentional malformed-JSON fixtures produced stderr;
this startup invocation was not the suite result harness and does not
independently prove all assertions passed. The 21.2 build 100711 invocation
produced no output and timed out after 90 seconds.

The reported 21 R5 invocation used this argument shape, with the AI Kit
project and a new temporary data file:

```sh
"$TOOL4D" --project="$AIKIT_COPY/Project/4D AIKit.4DProject" \
  --data="$TEMP_DATA/stream-test.4DD" --create-data --headless \
  --startup-method=test_openai_stream_sse
```
The host MCP eligibility contradiction was resolved by user direction:
prefer one-shot or self-managed LSP and never suggest host registration.
Setup details remain available only when the user independently requests it.

The pinned `4d-language-oop` implementation (`5debdb0`) selects a
fixture-verified primary example when available and retains unverified
documentation examples as alternates; the skill now distinguishes these
and tells users to check the metadata of the installed release. This is
source review, not a local execution of that lookup binary.

The form pilot now treats byte-identical JSON round-tripping as an observed
case rather than a universal guarantee, reconciles evidence-backed schema
corrections with the prohibition on weakening schemas, and corrects its
reference-metadata and validation-gate descriptions.

The optional `miyako/4dref` v1.0.0 tool is integrated under the shared
`tools/4dref/` location. Its pinned manifest and provisioner verify the exact
upstream release, checksum asset, archive contents, package metadata,
platform signatures and executable health before installation; release
license and evidence files are preserved with local provenance. The Form,
Catalog and language skills route to its supplemental capabilities without
replacing canonical validation or language corpora. The embedded
2026-12-25 schema/DTD snapshot is versioned data, not a runtime acceptance
claim, and compatibility remains **UNKNOWN** without authoritative records.
Nine offline installer tests and a task-bundle regression test were added.
The macOS universal binary's signature and CLI health checks passed locally;
the Windows Authenticode path is mocked in offline tests and still requires
native Windows execution. No Linux release is available. Neither the release
binary nor other binaries are included in task bundles.
