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
5. Dispatch missing-picture and Mandatory errors to their focused sub-skills.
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

## Version routing and revisits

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
  `-10509`; no exporter result existed and the cause remains unestablished.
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
