---
name: 4dconversion
description: >
  Interpret 4D binary database (.4DB) to project conversion logs, including
  errors, automatic form changes and compatibility warnings. Use when
  diagnosing conversion messages or planning and verifying a safe migration.
---

# 4D Binary-to-Project Conversion

Use for a conversion log, not general compiler diagnostics. The 4D v18
[conversion guide](https://library.4d-japan.com/doc/4Dv18/4D/18/Converting-databases-to-projects.300-4606146.en.html)
describes a JSON log with `message` and `severity`; use **Reveal log** or
find the conversion log in `Logs`. Preserve every entry's exact text, severity,
object/form/method context, and source and target 4D versions. Do not assume
all entries have the same contextual fields or that this catalogue is complete.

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
3. Group exact messages by severity and affected item, then resolve errors
   and interrupted exports first. `error` requires investigation, not proof
   that an entire object was dropped; `warning` records an automatic change
   with potential behavioral impact; `info` records an automatic action.
   Actual severity and wording can differ by version.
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

The supplied message inventory is not exhaustive and some message triggers
and conversion outcomes are not publicly documented. Unknown messages,
including form-helper diagnostics, require investigation against the actual
log, target-version documentation and the converted artifacts; do not infer
success or delete anything to suppress them.
