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

1. Make and verify independent backups of the interpreted `.4DB`, data,
   its required journal, resources, settings, web files, existing project,
   and log before any conversion, repair, or test. Work on an isolated copy
   with a separate copy of the data and resources. A 4D version upgrade may itself modify
   structure or data; distinguish it from export to project.
2. The documented export creates/replaces `Project` next to the binary
   database and may use shared Resources, Logs, Web and data. A retry can
   overwrite prior project work or affect shared files: inspect paths and
   preserve them first. Never delete or empty a target or Resources folder
   wholesale. Investigate collisions and locks on a copy.
3. **Export the isolated binary.** Confirm a compatible 4D version and
   interpreted local source, copied data and a safe destination. Opening or
   upgrading the binary is a separate step, not project export. Use 4D's
   **File > Export > Structure to project** or the documented
   [Export structure file](https://developer.4d.com/docs/21/commands/export-structure-file)
   command with `makeProject:true` and `withLog:"always"`; pass a system
   path. Omit `filter` for a full export: supplying it defaults unspecified
   categories to false. Route execution and dependency preflight through
   [4dcli](../4dcli/SKILL.md) and [4dcomponents](../4dcomponents/SKILL.md).
   Capture the process output, complete structured result, log, destination
   and version; require the result and expected artifacts, not just exit 0.
   A headless invocation that works in one version or application is not
   proof that another supports the same path. Preserve the output before
   testing or retrying. Follow the version-routing and retry guidance below
   if the binary cannot be opened or the exporter returns no usable result.
4. Check `success`, then group and count exact message texts by severity to
   size the work. Filter warnings or a repeated message as needed, but retain
   and inspect every occurrence and its optional table/form/object context.
   Missing or malformed log fields are an investigation issue, not a clean
   result. Investigate errors and interrupted exports first. `error` requires
   investigation, not proof that an entire object was dropped; `warning`
   records an automatic change with potential behavioral impact; `info`
   records an automatic action. Actual severity and wording can differ by
   version.
5. Dispatch missing-picture and Mandatory errors to their focused sub-skills.
   Each returns an itemized decision, evidence, changes and outstanding
   tests; process all other errors and warnings too. A specific diagnostic
   can be accepted for a stated use on evidence and owner decision, but
   never rewrite the export result or silently promote a failed export.
6. Compare the affected binary and project items. Make a targeted correction
   in the working binary copy when a re-export is needed, or in the project
   when appropriate. Keep a record of changes: re-export replaces prior
   project edits. Never run MSC repair as a reflex; verify first, retain
   backups, and repair a copy only when evidence and the repair procedure
   justify it.
7. Re-export safely if necessary, inspect the new log and compare affected
   output, then run syntax/compile and focused runtime tests with representative
   copied data. Test forms, print, server/remote, file and web integrations
   where applicable. A clean log or successful startup is not proof of
   equivalent behavior. Report actual export status, generated artifacts,
   per-diagnostic disposition, owner assessments, intentional differences,
   unresolved entries and tests not run as separate facts.

The message inventory is not exhaustive and some triggers and conversion
outcomes remain unverified. For unknown messages, including form-helper
diagnostics, inspect the actual log and compare the affected binary and
converted artifacts; report uncertainty rather than guessing, inferring
success or deleting anything to suppress a message.

## Version routing and revisits

- Record the source provenance, exact 4D version/build, launch arguments,
  copied data and journal, and whether data was newly created. A newly
  created empty data file permits a structural probe, not validation of
  the original records. Investigate missing or mismatched journals using
  [4dcatalog](../4dcatalog/SKILL.md#journaling-and-disposable-probes);
  do not delete journals or disable production journaling to make a run open.
- An explicit `-10537` / “not using object notation” opening error calls
  for a compatible older 4D version and an appropriate staged upgrade on
  fresh copies, followed by verification in the intended target version.
  An intercepted dialog, timeout, crash, or “invalid structure” message
  alone does **not** establish that cause. Inspect full output and the source
  format, version compatibility and dependencies before selecting a route.
  Enabling object notation can change language interpretation: inspect
  upgrade warnings, compile and test affected identifiers and methods.
  Use documented version-specific opening and conversion options; suppressing
  a prompt is not itself proof that an upgrade or export succeeded.
- Keep each attempt's exit status, timeout, stdout/stderr, structured result,
  logs and generated files separately. If no valid exporter result is
  available, classify export as **unknown**, even if the process exits zero.
  A timeout does not establish whether export began or completed; inspect
  startup dialogs, journal/data errors, method execution and artifacts.
  Revisit with a fresh isolated copy, a justified compatible engine and
  bounded run; preserve the prior attempt. A crash or failed opening before
  export is an opening/upgrade failure, not an export failure. Do not retry
  indefinitely or touch an unrelated 4D process.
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
