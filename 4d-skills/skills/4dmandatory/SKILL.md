---
name: 4dmandatory
description: >
  Address unsupported legacy Mandatory field attributes during 4DB-to-project
  conversion using the designated catalog baseline and verify behavior.
---

# Mandatory Fields in Project Migration

Use this [4dconversion](../4dconversion/SKILL.md) sub-skill when the
conversion log reports that a field's `mandatory` attribute is unsupported.
Preserve the exporter result: a project edit does not make a failed binary
export successful.

## Standard project-catalog baseline

The designated [fixerupper `set_mandatory` macro](https://github.com/miyako/fixerupper/blob/main/FixerUpper/Project/Sources/Methods/set_mandatory.4dm)
(MIT) finds each `field_extra` with `mandatory="true"`, sets the parent
field's `not_null="true"` and `never_null="false"`, exports the catalog and
restarts 4D. It leaves `mandatory` and unrelated metadata in place. Apply
this uniform transformation to an isolated project copy, not the original
binary or data, and retain a catalog diff and backup. It does not repair the
binary or prove that a new export will succeed.

This baseline changes the NULL policy, including fields previously using
NULL-to-blank mapping. Rejecting NULL is an engine-level constraint; it
does not necessarily reject empty strings, zero or other defaults. The legacy
Mandatory attribute is a data-entry control, so the two are **not guaranteed
behaviorally equivalent**. Do not silently delete `mandatory`, rewrite data,
or claim that this transformation reproduces the legacy UI rule.

## Review and validate

1. Inventory affected table and field identifiers, types, settings, and
   existing NULL and blank values on copied data. Include unique indexes,
   defaults, generated values, hidden fields and choice lists. Record prior
   `not_null` and `never_null` values and identify every affected write path.
2. Apply the baseline on the isolated project. Validate the catalog with
   [4dcatalog](../4dcatalog/SKILL.md), reopen it in the target 4D version,
   and inspect the diff. The macro uses the project catalog, not the `.4DB`.
   Preserve the binary and earlier exports if a clean re-export is required.
3. Compare the original and migrated behavior for empty, whitespace, NULL,
   default and populated values, including existing records and updates to
   other fields. Exercise relevant forms, classic and ORDA saves, imports,
   SQL, REST and remote paths. Define type-specific expectations and check
   validation timing, feedback, focus and cancellation. A form-only rule
   cannot cover non-UI writes. `Is field value Null` on a mapped field alone
   does not establish physical stored values.
4. Where the intended behavior differs from the baseline, implement and test
   an explicit per-field policy and any required entry validation. Assess
   existing data and integrations before changing NULL handling; do not
   silently alter data to make a save succeed. Mapping is not recommended by
   4D for ORDA developments.
5. Report catalog changes, binary-export status, affected paths tested,
   intentional differences and unresolved behavior separately. If a
   different unsupported-metadata strategy is considered, assess consumers
   such as `GET FIELD ENTRY PROPERTIES` and `EXPORT STRUCTURE` first: removing
   `mandatory` changes what those consumers observe.

On a 4D 21.3 sample, NULL rejection blocked updates to existing NULL records,
and removing `mandatory` changed metadata reporting; neither observation
establishes behavior for every field or application. A catalog that opens or
compiles is not proof of interactive or API equivalence.

Sources: [field properties and NULL semantics](https://doc.4d.com/4Dv21/4D/21/Field-properties.300-7676763.en.html),
[GET FIELD ENTRY PROPERTIES](https://developer.4d.com/docs/21/commands/get-field-entry-properties),
[Is field value Null](https://developer.4d.com/docs/21/commands/is-field-value-null).
