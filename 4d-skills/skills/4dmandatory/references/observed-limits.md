# Observed limits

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
