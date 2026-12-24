# Conversion messages

Match exact text and named context first. The spellings below include reported
variants, not a guarantee of official message templates or severity in every
release. User-supplied notes are leads, not verified converter source.
In every case compare the affected source and generated item and test it.

## Export, resources and missing items

| Message | Meaning and safe action |
|---|---|
| `ERROR! Failed to export resources (possibly result of a previous attempt to export project).` | Resource export failed; a previous attempt is only a possible cause. Inspect the exact path, permissions, free space, locks and collisions. Preserve existing files and use an isolated copy before retrying. Compare exported resources and references to the original. |
| `ERROR! Library picture is missing.` | A referenced picture may be unavailable; identify its ID/name and all uses in the binary picture library and forms. Recover from a verified backup or source asset where possible, re-export, and check rendering. Do not invent a replacement. Project conversion exports library pictures to Resources; see [picture library](https://library.4d-japan.com/doc/4Dv20/4D/20.1/Overview.300-6602304.en.html) and the [conversion guide](https://library.4d-japan.com/doc/4Dv18/4D/18/Converting-databases-to-projects.300-4606146.en.html). |
| `ERROR! Method resource is missing (possibly a duplicate form object).` | Missing method resource; duplicate object is only a possible cause. Compare object names and methods with the binary and backups; recover or recreate confirmed missing behavior, check bindings and execute the event. If corruption is suspected, use MSC verification; [repair](https://library.4d-japan.com/doc/4Dv19/4D/19/Repair-page.300-5416845.en.html) is not automatic and should be considered only on a backed-up copy. |
| `Failed to write method file '<path>'.` / `Failed to locate method target file.` | A destination or write failed; determine the actual method and path, error details, permissions, space and naming constraints. Re-export on an isolated copy, locate the correct method kind and compare its content and binding; not every method lives in `Sources/Methods`. |
| `Failed to write settings file '<path>'.` / `Failed to locate target file for settings.` | Settings output could be missing or partial; inspect logs, target path and access, then compare actual settings with the binary and retry safely. Do not assume all settings became defaults. |
| `Failed to write folders definition file '<path>'.` | Explorer organization output may be incomplete. Check the named path and permissions, re-export and compare folder organization and the actual items. |
| `Failed to delete contents of '<path>'.` | Cleanup failed; contents and cause are unknown. Stop, preserve the named path and inspect collisions, locks and permissions. Retry with an isolated copy only after identifying the cause; never blanket-delete the folder. |
| `An error occurred while converting '<item>'.` | Generic failure: retain the item and surrounding log/error stack; compare the source and converted item, diagnose the specific cause, and re-export/test. Do not assume a whole item was dropped. |
| `Conversion has been interrupted by user.` | Export may be incomplete. Preserve its log and output; retry on an isolated copy and verify completion and all affected artifacts. |
| `Exporting picture id:<n>, name:<name>, types:<types> to <path>.` | Info/progress for picture export, not proof the entire resource set is complete. Confirm named output and references when investigating pictures. |

## Forms and fields

| Message | Meaning, remediation and verification |
|---|---|
| `Display of subrecords in list type subforms are no longer supported.` | Legacy display is unsupported. Inspect the specific subform and data model; redesign with a supported list/subform and appropriate data source. Compare rows, selection, editing and saving with the binary; do not assume automatic migration. |
| `Highlight buttons are no longer supported.` / `Highlight buttons are unsupported and converted as invisible buttons. You may consider using 3D buttons instead.` | The v18 conversion table describes automatic conversion to invisible buttons, while its general error example calls for manual replacement. Treat behavior and severity as version-dependent: inspect the converted object, hit area, event, help tip and rollover. Replace with a supported button if needed, then test clicks and appearance. |
| `ERROR! Picture Radio buttons are unsupported. Please convert them to 3D buttons.` | Replace the affected object with supported radio buttons, preserving bindings and group semantics; compare selected state and mutual exclusion. |
| `ERROR! Dial objects are unsupported. Please convert them to progress indicators.` | Replace with a supported progress indicator where it fits; compare data binding, range and update behavior. |
| `ERROR! Invalid form object type (possibly a graph area).` / `Unsupported form object type.` | Determine the actual object type and inspect the converted result; graph is only a possibility. If it is a graph area, the [v18 reference](https://library.4d-japan.com/doc/4Dv18/4D/18/o-C-GRAPH.301-4506032.en.html) says graph variables are obsolete and points to picture variables. Rebuild the specific feature and test output; do not assume all invalid objects are graphs or all were dropped. |
| `Form porperty "platform appearance (system, printing, etc)" is no longer supported.` / `Platform 'Printing' is not supported for this object kind. The appearance may differ.` | Compare both screen and printed output. The v18 conversion guide documents flat conversion for certain printing-style controls; do not generalize it to every object. Set a supported appearance and test relevant platforms. |
| `ERROR! Button style "background offset" i no longer supported.` | The legacy [background-offset style](https://library.4d-japan.com/doc/4Dv19/4D/19/3D-Buttons-3D-Check-Boxes-and-3D-Radio-Buttons.300-5416747.en.html) offsets the picture on click. Choose a supported button style and preserve action and feedback; compare clicked/disabled states. |
| `ERROR! Listbox property "scrollable area" is no longer supported.` / `ERROR! Connected listboxes are no longer supported.` | Use supported [list box features](https://library.4d-japan.com/doc/4Dv19/4D/19/List-box-specific-properties.300-5416751.en.html) instead; redesign the specific scrolling or synchronization logic. Test row alignment, scrolling, selection and editing. The v18 guide reports scrollable-area severity as warning/error. |
| `Choice list associated with field has been moved from structure definition to form object property.` | Inspect each affected form object's choice-list assignment, not just the field. Compare displayed choices and input/validation rules; a [choice list](https://developer.4d.com/docs/FormObjects/propertiesDataSource#choice-list) is not necessarily a required list. |
| `ERROR! Field propery "display only" is no longer supported. Corresponding form objects have been assigned non-enterable status.` | The message reports an automatic form-level change, not loss of the field. Verify every relevant object is non-enterable and test editing paths; [Enterable](https://developer.4d.com/docs/FormObjects/propertiesEntry#enterable) is a form-object property, not an authorization boundary. |
| `ERROR! Field propery "mandatory" is no longer supported. Consider rejecting null values.` | Inspect original mandatory behavior and existing data. The conversion guide suggests `Reject NULL value input`; verify NULL versus blank, all data entry paths and existing records before applying a constraint on a copy. Do not assume NULL rejection is identical to all old mandatory validation. |
| `Duplicate object names have been detected and fixed.` | An automatic rename is reported; compare source and converted names and object methods, then search name-based references and test affected events. The [version-conversion guide](https://library.4d-japan.com/doc/4Dv18/4D/18/Principles-for-conversion.200-4688869.en.html) warns that name-based programming needs attention; it discusses MSC repair, not proof of this export's exact rename algorithm. |
| `Associate menu bar has been assigned active menu bar status.` / `Associated menubar becomes active.` | The active-menu behavior changed. Compare available commands, enabled states and form closing behavior. |
| `Associated menu bar not found.` / `Associated menu bar has no name for id <n>.` | Inspect the binary menu bar and the project's actual association; restore or relink the correct named menu when needed. Test both current and form menus. |
| `Form properties "Window size with constraints" and "Form size dynamic adjustment" are no longer supported.` / `Form property "Form size dynamic adjustment" is no longer supported.` / `Compatibility settings 'Window size with constraints' and 'Form size dynamic adjustment' switched on.` | Legacy compatibility options are binary-only according to [form properties](https://library.4d-japan.com/doc/4Dv20/4D/20.1/Form-properties.300-6602104.en.html). Compare initial sizing, resize constraints, object movement and dynamic changes; adjust supported form and object sizing as needed. Do not infer the original form was non-resizable from the warning. |
| `Form size based on Group object is not supported. Form size has been based on object: <name>.` | Inspect the named replacement size basis and compare form bounds, margins and resizing; choose a supported sizing strategy if different. |
| `Form property 'help topic index' is not supported. You may use instead a help button calling OPEN URL.` | Replace only the needed help navigation with a supported help button/URL; test the actual destination and action. |
| `Group object with border style is not supported.` | Inspect the group and resulting border. Recreate needed visual separation with supported form objects and test layout and interaction. |

## Source notes

The reference behavior and severities above are supported where stated by the
4D v18 conversion guide, v20.1 compatibility/form pages, v19 object and
repair pages, and current 4D form documentation. They do not prove every
reported message's exact trigger or post-conversion state. The supplied
[4D KB article](https://kb.4d.com/assetid=79414) was unavailable during
research; do not attribute claims to it until it can be checked.
