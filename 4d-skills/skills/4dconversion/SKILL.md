---
name: 4dconversion
description: >
  Interpret 4D binary database (.4DB) to project conversion logs, including
  errors, automatic form changes and compatibility warnings. Use when
  diagnosing conversion messages or planning and verifying a safe migration.
---

# 4D Binary-to-Project Conversion

Use for a conversion log, not general compiler diagnostics. In 4D v20 a
conversion produces a JSON log even if the conversion fails. Use **Reveal log**
or find `Conversion YYYY-MM-DDTHH-mm-ss.json` in the database's `Logs`
folder; the timestamp identifies when it was generated.

The v20 log has a top-level `messages` array and Boolean `success`. Each
message has `message` and `severity`; optional context can include `table`,
`tableName`, `form` and `object`. `success: true` means a project database was
generated, not that behavior is equivalent or every warning has been resolved.
`success: false` means no project database was generated; do not assume there
are no partial files. Preserve every entry's exact text, severity and available
context, as well as source and target 4D versions. Do not assume all entries
have the same contextual fields or that this catalogue is complete.

| Message concerns | Read |
|---|---|
| Compatibility settings, web, dates, text, queries, nulls | [Compatibility messages](references/compatibility.md) |
| Resources, forms, fields, missing methods, export failures | [Conversion messages](references/messages.md) |

## Safe workflow

1. Make and verify independent backups of the interpreted `.4DB`, data,
   resources, settings, web files, existing project, and log before any
   conversion, repair, or test. Work on an isolated copy with a separate
   copy of the data and resources. A 4D version upgrade may itself modify
   structure or data; distinguish it from export to project.
2. The documented export creates/replaces `Project` next to the binary
   database and may use shared Resources, Logs, Web and data. A retry can
   overwrite prior project work or affect shared files: inspect paths and
   preserve them first. Never delete or empty a target or Resources folder
   wholesale. Investigate collisions and locks on a copy.
3. Check `success`, then group and count exact message texts by severity to
   size the work. Filter warnings or a repeated message as needed, but retain
   and inspect every occurrence and its optional table/form/object context.
   Missing or malformed log fields are an investigation issue, not a clean
   result. Resolve errors and interrupted exports first. `error` requires
   investigation, not proof that an entire object was dropped; `warning`
   records an automatic change with potential behavioral impact; `info`
   records an automatic action. Actual severity and wording can differ by
   version.
4. Compare the affected binary and project items. Make a targeted correction
   in the working binary copy when a re-export is needed, or in the project
   when appropriate. Keep a record of changes: re-export replaces prior
   project edits. Never run MSC repair as a reflex; verify first, retain
   backups, and repair a copy only when evidence and the repair procedure
   justify it.
5. Re-export safely if necessary, inspect the new log and compare affected
   output, then run syntax/compile and focused runtime tests with representative
   copied data. Test forms, print, server/remote, file and web integrations
   where applicable. A clean log or successful startup is not proof of
   equivalent behavior; report unresolved entries and tests not run.

The message inventory is not exhaustive and some triggers and conversion
outcomes remain unverified. For unknown messages, including form-helper
diagnostics, inspect the actual log and compare the affected binary and
converted artifacts; report uncertainty rather than guessing, inferring
success or deleting anything to suppress a message.
