---
name: 4dmissingpicture
description: >
  Investigate and, when supported by case-specific evidence, dismiss a
  missing-picture error from 4D binary-to-project conversion. Recover real
  missing images or retain an explicit unresolved diagnostic instead of
  silently treating failed exports as successful.
---

# Missing Picture Conversion Errors

This is a focused sub-skill of [4dconversion](../4dconversion/SKILL.md).
Use for a conversion log naming a missing library picture, including
`Can't locate picture ?2052.` or `Library picture is missing.` Match the
actual text and context; neither a particular ID nor a menu name proves
that a reference is harmless.

## Investigate on copies

1. Preserve and independently back up the source, data, resources, complete
   export, log and result before opening or changing anything. Use the
   [main conversion workflow](../4dconversion/SKILL.md#safe-workflow) and
   work on isolated copies, including separate copied data.
2. Record the exact 4D version, export result and every diagnostic with its
   severity, picture identifier, menu, form, object and other available
   context. If there are multiple errors, classify each independently.
   The command's process exit code and an openable project are not proof
   that export succeeded or that all assets were converted.
3. Determine whether the cited item is a real application dependency.
   Inspect the binary picture library, source menu/form definitions and
   code references, resources, backups and generated project bindings.
   Use [4dlang](../4dlang/SKILL.md) for documented commands such as
   `PICTURE LIBRARY LIST` and `GET MENU ITEM ICON`; use
   [4dcli](../4dcli/SKILL.md) for isolated runtime probes. `PICTURE LIBRARY LIST`
   is binary-only and fills an integer reference array and a text name array;
   it cannot be called in a converted project. Commands may return resolved
   runtime values rather than the stored design-time reference; a blank
   runtime icon or an empty library alone does not identify the cause or
   establish that a reported menu picture is absent or harmless. Check
   dynamically selected icons, menus and assets, localized variants,
   case-sensitive paths and all relevant use sites.
4. If an intended picture or binding is missing, recover the verified
   original asset and mapping where possible, or make a separately approved
   replacement. Correct only the affected item on a copy, safely re-export
   if needed, and compare the affected menu/form and resources in the
   target version. Do not invent an image, remove a reference, or delete
   files merely to silence the error.

## Decision and handoff

Dismiss a **specific diagnostic as accepted for a stated use** only when
the evidence and the owner's decision support it. Record the inspected
scope, what is known and unknown, which expected pictures and bindings
were checked, the owner decision, and the affected tests. If the owner
identifies an error as a false negative, preserve that as the owner's
assessment separately from 4D's result and the independently observed
facts. Never change the original log or report `success:true` when 4D
returned `success:false`. Acceptance of one diagnostic does not settle
other errors, missing output, or behavioral equivalence.

Where evidence is insufficient, continue with a clearly labeled candidate
project only for investigation and report the missing evidence or asset as
unresolved; do not silently promote it as a complete conversion. When a
case-specific acceptance is justified, still check output completeness,
compile where feasible, and compare affected menus, icons, rendering,
interaction, localization and other relevant workflows with the binary.
State what was not tested. If the error is genuinely corrected, retain the
new export result and all remaining diagnostics separately from the original.

## Evidence and limits

In the ORDA Statistics sample, 4D 21.3 build 100715 returned
`success:false` with `Can't locate picture ?2052.` in
`:xliff:CommonMenuEdit` yet generated an openable project. The owner
considered that specific diagnostic a false negative and the conversion
complete. An independent binary-copy probe found an empty picture library;
runtime inspection of the instantiated menu bar returned empty or zero
icons. A targeted ORDA statistics comparison matched, but UI and full
application parity were not established. A stale stored reference was a
plausible hypothesis, not a proven cause. Seventeen primary samples in
total, including Statistics, reported the same diagnostic; the Statistics
assessment does not establish completeness for the others or make their
errors automatically dismissible.

A separate campaign recorded `?2052` alongside Mandatory errors in four
distinct structures, and `?10056` in a different menu in another structure.
Those cases were not resolved by the campaign. Triage each picture and
other diagnostic independently; fixing or accepting one does not resolve
the others.

In the 2026-12-25 holdout, four HDI structures each returned
`success:false` with `?2052` in `:xliff:CommonMenuEdit`; their generated
`menus.json` contained no icon property or `2052` reference. A binary probe
on each upgraded copy returned an empty picture library, but the same
probe also found an empty library in a successful structure that exported
seven pictures referenced by forms. These observations do not establish the
source of the missing menu picture, and the four cases remain unresolved.

References: [4D project conversion and picture export](https://blog.4d.com/convert-an-existing-database-into-a-project/),
[PICTURE LIBRARY LIST](https://developer.4d.com/docs/21/commands/picture-library-list),
[GET MENU ITEM ICON](https://developer.4d.com/docs/21/commands/get-menu-item-icon).
