---
name: 4dconversion
description: >
  Convert an interpreted 4D binary database (.4DB) to a project, interpret
  conversion logs and coordinate focused remediation and verification.
  Use for safe migration, conversion errors and compatibility warnings.
---

# 4D Binary-to-Project Conversion

Use for the full binary-to-project migration and its conversion log, not
general compiler diagnostics. The focused sub-skills below return their
findings to this workflow; neither changes the recorded exporter result.
In 4D v20 a conversion produces a JSON log even if the conversion fails. Use **Reveal log**
or find `Conversion YYYY-MM-DDTHH-mm-ss.json` in the database's `Logs`
folder; the timestamp identifies when it was generated.

## Binary conversion and 4D Write

For a binary database that contains legacy 4D Write plugin calls, convert the
database structure to a project **before replacing** the old plugin. Preserve
the original and review the export diagnostics before migrating plugin calls.

4D Write commands and constants can appear as numeric tokens after legacy
plugin parsing, for example:

```text
'12000;109'($Zone; 'k12003;22'; 2)
```

Do not manually guess command names from these tokens alone.
Export first, then replace the plugin with a compatible release
and compare the exported methods and forms against the original binary
behavior. The replacement repository must be named explicitly and its version
and manifest provenance retained. `miyako/4d-plugin-4D-Write` is the
compatibility replacement for 4D 21 or later; it also ships `WriteKit.4dbase`
for optional class support. Its migration guide states that old Write documents
cannot be opened directly and need separate conversion; preserve the old data
and check converted documents and templates for fidelity.

After installing the replacement, check **all** calls and constants, including
zero-argument functions, not just tokens or calls followed by parentheses.
Match legacy identifiers and localized names against the original plugin's
resources, and verify constant values against the replacement's manifest and
constant catalog. Keep a per-occurrence mapping. Check exported executable text
for NULs and damaged characters: a compiler may accept an unrecognized name
as a variable, so zero errors does not prove that the correct command or
constant was resolved. Check argument lists against the replacement's command
reference; do not add arguments merely to silence warnings when they are
documented as optional. Exercise representative calls and document storage
on copies, including existing BLOBs and templates.

When a GUI opening reaches startup code or a modal application screen before
Design mode, use the supported full-4D `--skip-onstartup` launch flag on a fresh
working copy. This suppresses the `On Startup` database method. Suppressing
startup is an opening aid, not evidence that export succeeded; for a bounded
unattended route, see the temporary component procedure below.

For a tested binary database configured to start in Application mode, setting
`open_in_custom_mode="false"` in a local `.4DLink` did not override that
startup environment. Do not treat it as a way to force Design mode. Likewise,
`--opening-mode` selects interpreted or compiled execution, not Design or
Application mode. The 4DLink `structure_opening_mode="1"` selects interpreted
execution; `skip_onstartup_method="true"` suppresses the startup method, not
the configured startup environment. Supply the actual path in `structure_file`.

To return from Application to Design, use the default menu's **Design mode**
item or an application menu item linked to the **Return to Design mode**
standard action, if available and permitted by the configured Design access
group. Once in Design, change **Database Settings > General > At startup** to
Design when appropriate. These are general recovery steps provided by the
user; they were not verified on the tested database. If the menu action or
access rights are unavailable, resolve the configuration rather than
repeatedly relaunching.

In full 4D, another user-suggested route is `INVOKE ACTION("designMode")`;
check `Action info("designMode").enabled` first and verify the actual switch.
This route was not tested on the database above. It is not a Design-mode
capability of tool4d.

4D documents Option-context-click followed by **Go to Design Mode** on macOS
([knowledge base](https://kb.4d.com/assetid=79609)); this requires an
accessible application window and was not verified for the tested database.
Verify that Design mode is actually available before exporting.

Preselect a matching working-copy data file with `data_opening_mode="2"` and
`data_file="..."`, or create a new data file for the isolated structure using
4D. Never assume a valid-looking 4DD belongs to the structure: a mismatch
dialog can indicate that their UUIDs differ. Preserve original data and never
alter it merely to run structure export. A missing or mismatched data file must
not be confused with an export result, and an opened 4D window in Application
mode is not evidence that Design-mode export controls are available.

## QuickDraw PICT assets

When a converted project or binary package contains classic QuickDraw PICT
assets, use the latest stable
[`miyako/quickdraw-cli`](https://github.com/miyako/quickdraw-cli/releases)
rather than an undocumented rename or blind format conversion. Select the
asset for the host platform from that release, verify its SHA-256 sidecar and
manifest before use, and confirm the installed `--version`; retain the
release files. The v0.1.2 macOS archive is universal arm64/x86_64 and signed;
the Windows release is x64. Do not substitute an unverified build for a
missing platform asset.

Inspect each input first. Convert to PNG, SVG or PDF according to the intended
use, and retain the CLI fidelity diagnostics:

```sh
quickdraw inspect --input drawing.pict
quickdraw list-pictures --input archive.bin
quickdraw convert --input drawing.pict --output drawing.png
```

Start with strict fidelity. Use `--fidelity approximate` only when its
documented behavior is acceptable and preserve the resulting approximation
diagnostics. The v0.1.2 release notes describe added handling for legacy
PixMap metadata and an opt-in QuickTime still-image mode; each actual output
still requires PNG validation and a separate fidelity assessment.

For a missing font binding, inspect the picture and provide a schema-1
`--font-map` with the exact recorded ID, size and face. Follow the
[font-map documentation](https://github.com/miyako/quickdraw-cli/blob/main/docs/cli.md#explicit-bitmap-fonts)
and record font provenance; the tool does not discover a matching font.
An explicitly chosen substitute or portable outline can make an approximate
render possible without establishing original typography or fidelity. Review
the whole output for artifacts, including fallback text over embedded images,
before changing references.

QuickDraw PICT support is deliberately bounded; unsupported operations must
fail instead of silently disappearing. Updating a filename or reference is
only complete after confirming the target asset exists and every relevant
form, method, resource or menu reference resolves to it. For an archive or
resource fork, preserve a real PICT resource ID and do not substitute an
ordinal. Absence in the CLI inventory is evidence of no detected PICT container
for the tested inputs, not proof that a binary format contains no PICT data
under another container or resource representation.

Keep conversion diagnostics with each image. A successful render with an
`unverified_fidelity` warning is a candidate, not a fidelity-verified
replacement; compare with a trusted rendering before treating it as complete.
Keep unsupported PICTs and their references intact until a faithful conversion
is available, and distinguish an existing referenced file from a format the
target runtime can actually render.

The v20 log has a top-level `messages` array and Boolean `success`. Each
message has `message` and `severity`; optional context can include `table`,
`tableName`, `form`, `object` and `menu`. `success: true` means a project
database was generated, not that behavior is equivalent or every warning
has been resolved.
`success: false` means export did not succeed; partial project files may
exist and even open, but are not evidence of a complete conversion. Preserve
every entry's exact text, severity and available context, as well as source
and target 4D versions. Do not assume all entries
have the same contextual fields or that this catalogue is complete.

| Message concerns | Read |
|---|---|
| Compatibility settings, web, dates, text, queries, nulls | [Compatibility messages](references/compatibility.md) |
| Resources, forms, fields, missing methods, export failures | [Conversion messages](references/messages.md) |
| Missing library picture or menu picture | [4dmissingpicture](../4dmissingpicture/SKILL.md) |
| Unsupported legacy Mandatory field attribute | [4dmandatory](../4dmandatory/SKILL.md) |
| Obsolete enable/disable button calls, including runtime error 33 on them | [4denablebutton](../4denablebutton/SKILL.md) |
| Unsupported scrollable-area/list-box grouping | [4dscrollablearea](../4dscrollablearea/SKILL.md) |

The reviewed in-tree helpers remain the available routes until an actual
[`fixerupper-cli`](https://github.com/miyako/fixerupper-cli) release,
platform assets, integrity checks and command contracts are independently
verified. Do not infer support for Mandatory, radio groups, dark mode,
highlighting or color migration from a planned CLI interface.

## Safe workflow

1. Inventory the complete source package and make and verify independent
   backups of the interpreted `.4DB`, resources, settings, web files,
   existing project and logs. Preserve any companion data and required journal
   without changing them. Work on isolated copies, respecting the requested
   scope even on copies. A 4D version upgrade may itself modify structure or
   data; distinguish it from export to project. For structure-only work,
   `.4DB` conversion is the target: do not create or alter data, require
   `.4DD` integrity comparisons, or expand to data conversion without separate
   authorization.
2. The documented export creates/replaces `Project` next to the binary
   database and may use shared Resources, Logs, Web and data. A retry can
   overwrite prior project work or affect shared files: inspect paths and
   preserve them first. Never delete or empty a target or Resources folder
   wholesale. Investigate collisions and locks on a copy.
3. **Export the isolated binary.** Confirm a compatible 4D version,
   interpreted local source and safe destination, and any dependencies
   permitted by the assignment. Opening or upgrading the binary is a separate
   step, not project export. Use 4D's
   **File > Export > Structure to project** or the documented
   [Export structure file](https://developer.4d.com/docs/21/commands/export-structure-file)
   command with `makeProject:true` and `withLog:"always"`; pass a system
   path. Omit `filter` for a full export: supplying it defaults unspecified
   categories to false. Route execution and dependency preflight through
   [4dcli](../4dcli/SKILL.md) and [4dcomponents](../4dcomponents/SKILL.md).
   Capture the process output, complete structured result, log, destination
   and version. Track four separate gates: process exit/termination; actual
   source opening; exporter invocation and result; and verification of the
   generated project. Require evidence for each; exit 0 alone proves none of
   the others. If opening fails before invocation, report **blocked before
   export**, not exporter failure or success. If invocation or its result
   cannot be established, say so; no result is not an empty or clean log.
   A headless invocation that works in one version or application is not
   proof that another supports the same path. Preserve the output before
   testing or retrying. Follow the version-routing and retry guidance below
   if the binary cannot be opened or the exporter returns no usable result.
4. Read the **entire** conversion log and result, including when
   `success:true`; also inspect stdout, stderr and captured dialogs. Inventory
   every warning and error occurrence, including unexpected severity values,
   and distinguish exporter messages from opening/upgrade errors,
   runtime/environment warnings and runner outcomes. Preserve exact text,
   reported severity (or explicitly note none), context, engine/build,
   attempt and evidence location. Group and count repeated messages for
   analysis, but never discard an occurrence or its context. Record missing
   or malformed logs, uncaptured dialogs and other evidence gaps explicitly.
   Investigate errors and interrupted exports first. An `error` does not prove
   an entire object was dropped; a `warning` can describe an automatic change
   with behavioral impact; `info` can record an automatic action. Actual
   severity and wording can differ by version.
5. Dispatch missing-picture, Mandatory, scrollable-area and obsolete-button
   issues to their focused sub-skills.
   Each returns an itemized decision, evidence, changes and outstanding
   tests; investigate every other warning and error too, including runtime
   warnings, without assuming they caused the export or opening failure.
   Give each occurrence an explicit disposition: **resolved**, with evidence
   including a rerun on a disposable structure copy where applicable;
   **understood but unresolved**, with reason and outstanding verification;
   or **requires a compatible route or owner decision**, with the blocker
   and evidence needed. Attempt a targeted, scope-compliant resolution on a
   disposable structure copy and rerun when justified; otherwise document
   why it remains unresolved or needs a decision. A specific diagnostic can
   be accepted for a stated use on evidence and owner decision, but never
   rewrite the export result or silently promote a failed export.
6. Compare the affected binary and project items. Make a targeted correction
   in the working binary copy when a re-export is needed, or in the project
   when appropriate. Keep a record of changes: re-export replaces prior
   project edits. Never run MSC repair as a reflex; verify first, retain
   backups, and repair a copy only when evidence and the repair procedure
   justify it.
7. Re-export safely if necessary, inspect the entire new log and compare
   affected output. Verify the generated project separately, including
   syntax/compile and scope-appropriate focused tests where possible. Test
   forms, print, server/remote, file and web integrations where applicable;
   use representative copied data only if separately authorized. Report
   actual export status, project verification, per-occurrence disposition,
   owner assessments, intentional differences, unresolved entries and tests
   not run as separate facts. Opening, export, a clean log or compilation
   does not establish behavioral equivalence.

The message inventory is not exhaustive and some triggers and conversion
outcomes remain unverified. For unknown messages, including form-helper
diagnostics, inspect the actual log and compare the affected binary and
converted artifacts; report uncertainty rather than guessing, inferring
success or deleting anything to suppress a message.

## Unattended export with a temporary component

When opening the binary succeeds but GUI automation is unavailable, an isolated
full 4D 21.3 LTS run invoked the exporter through a shared component method.
This avoids interacting with the Design interface; it does not bypass
conversion errors or prove that tool4d supports this route. One tested
database produced a project and log with `success:false`, so inspect the
result rather than treating component execution as a successful conversion.

1. Make a separate complete working copy and put a compatible copied `.4DD`
   inside its `.4dbase`. Verify no other process has that structure or data
   open. Choose fresh destination and result paths **outside** the package;
   their parent directories must already exist.
2. With Python 3.9 or later, run the bundled helper. Set `SKILL_DIR` to this
   skill's directory and substitute the absolute paths:

   ```sh
   python3 "$SKILL_DIR/scripts/export_component.py" \
     --full-4d "$FULL_4D" \
     --working-structure "$WORKING_DB" \
     --copied-data "$COPIED_DATA" \
     --destination "$EXPORT_DESTINATION" \
     --result "$EXPORT_RESULT_JSON" \
     --confirm-isolated-copy > "$RUN_RECORD_JSON"
   ```

   The helper creates `Components/ConversionExport.4dbase` in the working
   copy, including its project, catalog, settings, shared-method metadata and
   startup method. It refuses to overwrite an existing component, destination
   or result. It invokes only the specified full 4D process and leaves the
   component in place for inspection. `--confirm-isolated-copy` confirms the
   operator's preflight; it does not detect locks or prove the data matches.
   The default timeout is 180 seconds; `--timeout` overrides it. On timeout
   the helper terminates only the process it started. Paths containing quotes,
   backslashes or line breaks are rejected.
3. Keep the run record, exporter result, complete log and generated files.
   Exit 0 requires process exit 0, `success:true` and a generated project;
   exit 1 includes timeouts, missing results and reported export failures.
   Inspect the result and all diagnostics even on exit 0 and apply the same
   behavioral-verification gates as an interactive export. A missing result
   means invocation or completion was not established. Do not repeatedly retry
   a deterministic exporter error.

## Version routing and revisits

- **Primary-key opening errors:** distinguish intercepted
  `PRIMARY_KEYS_ERRORS` and `-10509` engine opening errors from exporter
  diagnostics. Preserve the full dialog, affected table names, stdout/stderr,
  engine build, termination reason and result; an empty intercepted payload
  does not identify a table or establish the cause. Index-progress messages
  alone do not identify invalid keys. A crash or generic open error alone
  does not prove a primary-key problem.
- Starting with v14, journaled tables need valid primary keys; see the
  [v14 conversion documentation](https://library.4d-japan.com/REFERENCE/v14/4D%20v14%20html%20doc/4D/14.3/Converting-databases-from-previous-versions.300-1705617.en.html)
  and [migration guidance](https://kb.4d-japan.com/blog/preparing-for-v14.html).
  Key validation occurs on data opening; do not seek a setting to bypass
  the check or try unrelated engines instead of addressing the listed tables.
  For confirmed journaled tables without keys, prefer adding a **new
  auto-generated UUID primary-key field per table** over repurposing an
  existing unique field. The latter must be checked for NULLs and duplicates.
  The migration guidance describes existing records initially having NULL for
  a newly added automatic key in v13 and receiving values on first v14 data
  opening. This changes data: key preparation and population are schema/data
  migration, **not** project export. Obtain explicit authorization and use
  verified isolated complete-package copies; do not make changes during a
  structure-only task. Sequence counters can be reset and are not guaranteed
  unique; [4D recommends UUIDs](https://developer.4d.com/docs/21-R4/Develop/records).
  The [v14 key manager](https://library.4d-japan.com/REFERENCE/v14/4D%20v14%20html%20doc/4D/14.3/Primary-key-manager.300-1705581.en.html)
  also documents a v13 component; [4D 13.4 SQL](https://library.4d-japan.com/doc/4Dv13/4D/13.4/ALTER-TABLE.300-1225629.en.html)
  documents adding a key and enabling UUID generation. Assess the licensed
  full application's Design-mode key assistant before assuming an older engine
  is required. If a primary-key opening block cannot be resolved with available
  safe unattended interaction, stop and require **a human with Design access**
  to use the Primary Key Assistant on a fresh complete-package copy. The human
  must confirm the listed tables and add the UUID keys; then verify population
  on the disposable data copy, export, and disposition every diagnostic. This
  human requirement applies to this blocked route, not every 4DB conversion.
  Preserve exact commands,
  original and copied structure/data, resulting hashes, dialogs and outputs.
  Verify on the specific sample before claiming a successful route.
  **The UUID-key route is not yet verified on Info Report v12 holdout sample
  6**: 19.8, 21.2 and 21.3 headless opens failed. Safe unattended GUI
  interaction was unavailable, so the assistant action, repair and subsequent
  export were not performed; skill verification remains blocked until
  human-assisted repair and subsequent verification.
- Disabling the default use-log setting affects newly created data files, not
  necessarily an existing journaled file; do not equate this with stopping an
  existing log. Per-table exclusion in a project requires a project catalog
  edit and removes those tables from recovery logging. A compatible historical
  binary engine may instead expose its own per-table option. These are owner
  decisions, not silent fixes; consult [4dcatalog](../4dcatalog/SKILL.md#journaling-and-disposable-probes)
  and the [4D log documentation](https://developer.4d.com/docs/21-R4/Backup/log).
- Record source provenance, source and output hashes, exact 4D version/build,
  launch arguments, termination reason and any data and journal used. When
  an exported catalog exists, record its `<base uuid>` from
  `Sources/catalog.4DCatalog`; otherwise use a documented `.4DB` extraction
  method, such as [miyako/4d-ql](https://github.com/miyako/4d-ql), and
  record the method and evidence. Preserve every source occurrence. Matching
  UUIDs are a grouping clue, not proof of identical structures or cause:
  four holdout cases shared UUID `2D4F6103DC084198BFC0283C03D0A0B2`
  and their catalog UUIDs preserved it, while their structure hashes differed.
  A newly created empty data file, only when separately authorized, is not
  validation of original records. Investigate missing or mismatched journals using
  [4dcatalog](../4dcatalog/SKILL.md#journaling-and-disposable-probes);
  do not delete journals or disable production journaling to make a run open.
- An explicit `-10537` / “not using object notation” opening error calls
  for investigating a documented compatible version and staged route on
  fresh copies, followed by verification in the intended target version.
  An intercepted dialog, timeout, crash, or “invalid structure” message
  alone does **not** establish that cause. Inspect full output and the source
  format, version compatibility and dependencies before selecting a route.
  Enabling object notation can change language interpretation: inspect
  upgrade warnings, compile and test affected identifiers and methods.
  Use documented version-specific opening and conversion options; do not
  automatically suppress dialogs or patch binary bytes to force progress.
  A prompt disappearing is not proof that opening or export succeeded.
- Keep each attempt's exit status, timeout, stdout/stderr, structured result,
  logs and generated files separately. If no valid exporter result is
  available, classify its result as **unavailable**, even if the process exits zero.
  A timeout does not establish whether export began or completed; inspect
  startup dialogs, journal/data errors, method execution and artifacts.
  Revisit with a fresh isolated copy, a justified compatible engine and
  bounded run; preserve the prior attempt. A crash or failed opening before
  export is an opening/upgrade failure, not an export failure. Do not retry
  indefinitely or touch an unrelated 4D process.
- A `PRIMARY_KEYS_ERRORS` dialog with an empty payload does not identify a
  key, cause or repair. Preserve the payload and associated opening errors,
  crashes and timeouts separately. In the sample 6 revisit these included
  `-10509` and no exporter result existed. Later user-provided guidance
  identified two journaled tables without primary keys; the retained empty
  dialog payload does not independently confirm their identities, and the
  proposed repair and subsequent export remain unverified.
  In sample 8, `-10537` and separate dataless `-10523` errors blocked opening;
  19.8 exited 0 despite `-10523`. Its earlier 19.8 `success:true` export
  had unresolved object-notation and date-type compatibility warnings.
  Neither case established a supported structure-only route; do not prescribe
  an experimental plugin, fabricated data or a guessed repair as a general fix.
- For batches, retain each source occurrence and its archive path, hashes,
  companion resources/data, attempt and outcome. Identical structure hashes
  may share a structural test, but do not prove that different packaged
  resources, data or settings will behave identically; record which
  occurrences were actually tested and revisit differing companions.
  Track unresolved and unknown cases explicitly rather than counting them as
  successful or discarding duplicates.

In one campaign, 4D 21.3 build 100719 opening failures included explicit
object-notation errors, intercepted dialogs and process crashes. A separate
4D 19.8 build 19.292264 experiment used an unpublished startup plugin: 145
unique runs timed out after an intercepted “invalid structure” dialog, and
two 21.3 runs exited zero without an exporter result while reporting data
or journal errors. These observations do not prove a common cause or a
safe universal fallback. The campaign's successful exports were reopened
and table names recorded, but record contents and behavior were not checked.
Different 4D versions can report different results for the same legacy
feature; an older successful export may retain attributes that a newer
export rejects. Inspect the output and validate the actual target version.
