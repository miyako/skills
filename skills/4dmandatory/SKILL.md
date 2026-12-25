---
name: 4dmandatory
description: >
  Diagnose unsupported legacy Mandatory field attributes during 4DB-to-project
  conversion and plan, implement, and validate project-mode remediation
  without silently changing data-entry or NULL behavior.
---

# Mandatory Fields in Project Migration

This is a focused sub-skill of [4dconversion](../4dconversion/SKILL.md).
Use for a conversion error saying a field's `mandatory` attribute is no
longer supported in a project. Start with [4dconversion](../4dconversion/SKILL.md)
for the complete log and conversion lifecycle. This skill owns the
per-field behavior decision; it does not prescribe a universal automatic fix.

## What the error means

The legacy structure-level **Mandatory** attribute is a data-entry control.
**Reject NULL value input** is an engine-level constraint: it rejects NULL,
not necessarily empty strings or other blank/default values. **Map NULL
values to blank values** changes how NULL is treated by 4D processing; it is
not a requirement that a value be entered. These are different policies.
4D's conversion message and [knowledge-base article](https://kb.4d.com/assetid=79642)
suggest NULL options, but neither establishes that either reproduces the
legacy rule. Mapping is not recommended by 4D for ORDA developments.
The ORDA caveat in the cited field-properties documentation concerns
**mapping**, not a blanket recommendation against **Reject NULL**.

Do not set or clear either NULL option, strip all mandatory attributes, or
rewrite data just to silence the diagnostic. In particular, retain existing
`not_null` and `never_null` settings unless a separately justified policy
change is explicitly approved. The catalog DTD's acceptance of an attribute,
or a project opening with it, does not establish supported project behavior.

## Decision and implementation

1. **Preserve and inventory.** Follow the backup and isolated-copy workflow
   in [4dconversion](../4dconversion/SKILL.md). Preserve the complete
   export result, log, binary, data, resources and settings with verified,
   independent backups outside disposable worktrees. Never run two 4D
   processes against the same writable data or structure. Record source and
   target versions, each affected table and field including UUID and type,
   and original Mandatory, NULL, unique, index, auto-generation, visibility,
   entry, choice-list and form settings.
2. **Observe before deciding.** On a separate binary copy, test the actual
   forms and entry paths, including programmatic saves, imports, SQL, ORDA,
   REST and server/remote paths when used. Inspect code calling
   `GET FIELD ENTRY PROPERTIES`, `EXPORT STRUCTURE` or otherwise relying on
   the metadata, including downstream displays and default values.
   Record observed behavior separately from the owner's intended policy and
   from untested hypotheses. A setting's name alone is not proof of its
   runtime coverage.
3. **Choose per field and path.** For a needed entry rule, define exactly
   which values are acceptable, which UI and save paths enforce it, the
   validation timing, message/focus, cancellation and treatment of existing
   records. Implement an explicit form/save-path validation using supported
   project mechanisms and existing application patterns, then test it.
   Validation only in a form does not cover API or direct writes. A
   centralized save rule can change those paths; use it only if intended.
   Test generated IDs, defaults, required lists and non-enterable or hidden
   objects; do not make a field impossible to satisfy.
4. **Consider the NULL-preserving engine policy.** When the desired new
   contract is that a field must have a non-NULL value, including an
   explicitly assigned empty value, the recommended candidate is to turn
   **off Map NULL values to blank values** and turn **on Reject NULL value
   input** for that field. In the catalog these correspond respectively to
   `never_null="false"` (or omitted) and `not_null="true"`; use the supported
   Structure editor where possible and validate any catalog edit with
   [4dcatalog](../4dcatalog/SKILL.md). This is a deliberately different
   engine-level contract and the closest candidate for a non-NULL
   interpretation of Mandatory, not a reconstruction of the old UI rule.
   Defaults, automatic values, assignment and access path may mean an
   unassigned field is not NULL; test rather than assuming it will be
   rejected. It allows explicitly assigned empty text and may reject saves
   from non-UI paths that the legacy rule allowed.

   Applying this candidate to a field already using mapping is an intentional
   change: first inventory and assess pre-existing NULL and blank values,
   unique indexes, imports, SQL, ORDA, queries and integrations on copied
   data. Plan and approve any data remediation separately; never silently
   replace NULL with blank or another value. Test reading and updating old
   NULL records. A mapped field can make `Is field value Null` return false,
   so do not use that command alone as proof of physical stored values.
   Where a different per-field policy is intended, preserve the existing
   settings until the owner explicitly chooses and validates the change.

   The MIT-licensed [fixerupper `set_mandatory` macro](https://github.com/miyako/fixerupper/blob/main/FixerUpper/Project/Sources/Methods/set_mandatory.4dm)
   is an **opt-in** way to apply this policy to every catalog field marked
   `mandatory="true"`: the documented macro sets `not_null="true"` and
   `never_null="false"`, retains `mandatory`, exports the catalog and restarts
   4D. Inspect the exact version before use. Run it only on an isolated
   project copy after **explicit approval for every affected field**; if any
   field is unapproved or needs a different policy, do not run the uniform
   macro. Preserve a backup and inspect the resulting diff. It can affect
   existing NULL records and non-UI saves, does not repair the binary or
   establish behavioral equivalence, and cannot change the exporter result.
   The optional [fixerupper CLI](../4dconversion/references/fixerupper-cli.md)
   also has a `mandatory` operation. Its `--apply` applies all supported
   candidates, not a per-field selection; the same explicit approval for
   every affected field and the same NULL and non-UI cautions apply.
5. **Resolve the unsupported metadata deliberately.** Prefer changing the
   field in a supported binary Structure editor on a working copy and
   re-exporting when a clean export is needed; preserve the first export
   and project edits before retrying. If only a partial project is available,
   first establish it is complete enough for the intended use; on another
   copy, a targeted removal of the affected `field_extra`'s `mandatory`
   attribute may be evaluated only after recording the policy change and
   covering the lost behavior and metadata consumers. A replacement manifest
   or display adapter does not by itself restore what `EXPORT STRUCTURE` or
   `GET FIELD ENTRY PROPERTIES` reports. Do not remove sibling
   attributes or infer that editing the project retroactively makes an
   exporter result successful. Validate the catalog with
   [4dcatalog](../4dcatalog/SKILL.md), reopen in the target 4D version,
   compare the actual change and test; DTD validity alone is insufficient.
   If equivalence or completeness cannot be established, leave the migration
   blocked and report the gap rather than presenting it as fixed.

## Validation gate

On independent copies compare binary and project using the real input forms
and save paths. Record expected and actual results separately for each field:

| Case | Check |
|---|---|
| Empty text, whitespace, populated text | Acceptance, feedback, focus and persistence; define whether whitespace counts. |
| NULL, empty/default and populated value | Separate storage, query and display behavior; account for mapping. |
| Zero, false, empty date/time, valid non-default | Observe type-specific behavior; do not assume zero or false is invalid. |
| Existing blank/NULL records and edits | Opening, editing unrelated fields, save, query and migration effects. |
| Unique, choice list, hidden, non-enterable, generated/default fields | Distinguish each constraint and automatic value from Mandatory. |
| Cancel, repeat save, concurrent/remote and non-UI writes | No accidental save or partial update; preserve the intended enforcement scope. |

Use [4dform](../4dform/SKILL.md), [4dlang](../4dlang/SKILL.md),
[4dlsp](../4dlsp/SKILL.md) and [4dcli](../4dcli/SKILL.md) for form wiring,
language APIs, syntax and runtime tests. Check export status, all errors and
warnings, compilation, and the affected workflows. A clean export or startup
alone is not behavioral parity. Report untested paths and any approved
intentional differences.

## Evidence and limits

The [version-scoped observations](references/observed-limits.md) document
sample exports, metadata loss and NULL-policy experiments. They do not prove
legacy behavioral equivalence or justify an automatic general fix.
