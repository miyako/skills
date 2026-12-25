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
per-field behavior decision and documents the user-designated project catalog
fix; it does not claim that the edit recreates the legacy UI rule.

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

Do not change NULL options, strip attributes, or rewrite data merely to silence
the diagnostic. Use an isolated copy and verify the resulting policy against
the application's required behavior and data paths.

## Designated project-mode catalog fix

The user's designated `fixerupper` migration sets `not_null="true"` and
`never_null="false"` on every field whose `field_extra` has
`mandatory="true"`. It preserves the existing `mandatory` attribute and other
catalog metadata; it does not edit the binary structure, delete the legacy
attribute, or itself establish a successful export. The macro is a practical,
uniform catalog transformation, not proof that NULL rejection is behaviorally
equivalent to the old entry rule. It also changes any field whose prior NULL
mapping was enabled.

Use this as the designated mechanical baseline when that migration is
requested, but apply it only to a backed-up project copy and verify the
affected fields, existing NULL and blank values, and every relevant write
path. Report separately whether it changed catalog policy, whether the
conversion error remains, and whether behavior was tested. The
[fixerupper macro](https://github.com/miyako/fixerupper/blob/main/FixerUpper/Project/Sources/Methods/set_mandatory.4dm)
is MIT-licensed.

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

## Observed limits

In an isolated Structure-info sample on macOS, 4D 21.3 LTS build 100715
exported partial project files with `success:false` and four Mandatory
errors. All four fields already had NULL mapping; two were unique and one
of those was invisible. A separate direct export of the original-derived
sample in 4D 19.8 build 19.292264 reported `success:true` and retained all
four `mandatory="true"` attributes; limited opening checks did not establish
their entry behavior or full application parity. The exports used different
version and preparation paths; success in the older version does not prove
the newer error or behavioral issue is resolved.

A separate campaign reported Mandatory errors for `ID` in `DICO` or
`(DICO)` in four distinct structures, each also reporting a missing picture.
No field-level remediation was validated for those cases. Apply the
decision and validation steps to each actual field and handle the picture
diagnostic independently; neither the field name nor another sample's
result establishes a safe automatic change.

On separate copied data, classic programmatic saves
accepted blank text, a blank hidden unique field, zero and nonzero integers,
and a NULL assignment on a mapped text field. The binary and partial project
retaining the metadata both reported Mandatory as true for the tested text
and integer fields; a project copy with those attributes removed reported
false while those specific saves still succeeded. Mapping caused
`Is field value Null` to return false before the save. This is a narrow
programmatic observation, not proof of physical NULL storage, interactive
entry equivalence, a clean conversion, or a safe general edit. The test did
not exercise UI, ORDA saves, REST, SQL or other field types.

A subsequent 21.3 probe ran the sample's actual `getTablesAndFields` method
on independent copies of those three cases. Its output contained
`mandatory:"true"` for all four fields in the binary and retained-attribute
project but omitted the property after removal; the sample's `displayField`
source treats absence as false. `EXPORT STRUCTURE` and
`GET FIELD ENTRY PROPERTIES` showed the same metadata loss. The GUI itself
was not exercised, and the copied data had already been modified by the
earlier probe. No remediation preserving both metadata and legacy entry
behavior was validated; for this sample, removing the attributes to silence
the error is a demonstrated regression, not a solution.

A separate 4D 21.3 build 100715 experiment added a synthetic indexed table
and text field with no default to an isolated project and copied data.
With NULL mapping off and Reject NULL enabled, both ORDA and classic new
records with unassigned or explicitly NULL values failed to save; empty
and filled text saved. A record created with NULL before enabling rejection
remained readable as NULL but an update to another field failed; an existing
empty value could be updated. This tests that specific field and version,
not every type, input path, pre-existing data set or legacy form. It does
not restore the original Mandatory metadata and does not prove equivalence.

Another 21.3 build 100715 test applied the policy to independent project
copies of all four affected Structure-info fields, starting from the 19.8
export. Classic saves rejected unassigned or explicit NULL, but accepted
empty text or zero and populated values; accepted values were verified
after reopening. With seeded NULL records, unrelated-field updates failed
for all four fields. The supplied sample data had no rows in those tables.
Removing the Mandatory attributes changed the sample's metadata reporting.
These were targeted project edits, not a clean 21.3 re-export or an
interactive form, ORDA, SQL, REST or compatibility test.

Sources: [field properties and NULL semantics](https://doc.4d.com/4Dv21/4D/21/Field-properties.300-7676763.en.html),
[GET FIELD ENTRY PROPERTIES](https://developer.4d.com/docs/21/commands/get-field-entry-properties),
[Is field value Null](https://developer.4d.com/docs/21/commands/is-field-value-null).
