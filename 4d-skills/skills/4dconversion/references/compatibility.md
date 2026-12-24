# Compatibility messages

Match either the quoted setting name in `Compatibility setting '…' switched
on/off` or the older `"…" setting has been activated/deactivated` wording.
`Compatibility setting for Remote '…'` and `setting for remote` apply to the
remote web server; examine and test it separately from server/local settings.
These are logged changes, not proof that the same switch remains available in
the target project. The [v20.1 compatibility reference](https://library.4d-japan.com/doc/4Dv20/4D/20.1/Compatibility-page.300-6602324.en.html)
explains legacy options; the [current page](https://developer.4d.com/docs/settings/compatibility)
states availability depends on version and history. Inspect the actual
target version and settings; do not promise a switch can be restored.

## Reported wording

The following are literal reported variants; use the corresponding setting
row below for interpretation, including for Remote. A message's prefix or
severity may vary:

```text
"Save methods as Unicode" setting has been activated.
"Web automatic variable assignment" setting for remote has been deactivated.
"Use date type instead of ISO date format in objects" setting has been activated.
"Radio buttons grouped by name" setting has been deactivated.
"Prevent drop of data not coming from 4D" setting has been deactivated.
"Reload form for each record during PRINT SELECTION" setting has been deactivated.
"Use new architecture for application deployments" setting has been activated.
"Allow Nested Transactions" setting has been activated.
"Web automatic variable assignment" setting has been deactivated.
"Execute QUERY BY FORMULA On Server" setting has been activated.
"Execute ORDER BY FORMULA On Server" setting has been activated.
"QUERY BY FORMULA Uses SQL Joins" setting has been activated.
"Map null value to blank value" will be disabled by default for newly created fields.
Compatibility setting 'Fields are enterable in dialog boxes' switched on.
Compatibility setting 'Use object notation to access object properties' switched on.
Compatibility setting for Remote 'Web remove / on unknown URLs' switched off.
Compatibility setting for Remote 'Do not use new context referencing mode' switched off.
Compatibility setting 'Web remove / on unknown URLs' switched off.
Compatibility setting 'Use period and comma as placeholders in numeric formats' switched on.
"Do not use new context referencing mode" setting has been deactivated.
```

## Settings

| Setting or exact message fragment | Meaning, action and verification |
|---|---|
| `Unicode mode` switched on | Projects require modern Unicode behavior. Audit byte/character assumptions, encodings, text/BLOB, plugins and file/network exchanges; round-trip accented and non-Latin samples. Do not assume the former non-Unicode mode is restorable. |
| `Save methods as Unicode` / `"Save methods as Unicode" setting has been activated.` | Method storage uses Unicode; v20.1 says the option is ignored. Compare representative method text, especially non-ASCII characters, rather than changing the setting. |
| `Fields are enterable in dialog boxes` switched on | Test previously display-only fields in dialogs; set the affected form objects non-enterable if required. |
| `Radio buttons grouped by name` switched off | Legacy grouping by variable-name initial is replaced by grouping in the form editor. Compare mutual exclusion and initial states for each group. |
| `Prevent drop of data not coming from 4D` switched off | External drops may be accepted where supported; automatic-drop exceptions existed even before. Test accepted/rejected external data and validation. |
| `Reload form for each record during PRINT SELECTION` switched off | The form is not reloaded per record; object settings previously reinitialized can persist. Compare multi-record printouts and explicitly reset per-record state in the appropriate print event. |
| `Use period and comma as placeholders in numeric formats` switched on | Separators follow regional settings. Compare custom display/print formats under each supported locale. |
| `Use new architecture for application deployments` switched on | Deployment data-file and client-connection behavior may change; compare built application startup, data selection and remote connection on test installations. |
| `Use object notation to access object properties` switched on | `.`, `[` and `]` now have object-notation significance. Use MSC verification on a copy and compile; review legacy identifiers and callers. |
| `Use date type instead of ISO date format in objects` switched on | Newly saved object dates can be date values rather than ISO text; old stored strings remain unchanged. Test mixed old/new values, type checks, persistence and JSON/API contracts. The historical per-process `Dates inside objects` parameter is version dependent; verify before relying on it. |
| `Allow Nested Transactions` switched on | Nested 4D transactions become possible. Test inner/outer commit and cancellation and resulting data; SQL transaction behavior is separate. |
| `Do not use new context referencing mode` switched off, including Remote | The newer web context URL referencing applies; compare generated URLs and multi-request state in affected flows. Do not assume a switch to scalable sessions is required. |
| `Web automatic variable assignment` switched off, including Remote | Previously HTTP form/GET values could be assigned to process variables automatically. Identify dependent handlers and explicitly retrieve and validate input using the target version's `WEB GET VARIABLES` or appropriate body API; test submissions and authentication. |
| `Web remove / on unknown URLs` switched off, including Remote | Affects handling of the **leading** slash of unknown URLs passed to web database methods, not a trailing slash. The v20.1 page's wording about option polarity is inconsistent; test actual `$1` in each version and adjust route matching based on observed behavior. |
| `Execute QUERY BY FORMULA On Server`; `Execute ORDER BY FORMULA On Server` switched on | Relevant formula commands execute server-side. Directly referenced variables use client values per v20.1 docs, but variables read inside methods use server values. Inventory calls and methods, compare selections/order and behavior on client/server; don't replace every variable blindly. |
| `QUERY BY FORMULA Uses SQL Joins` switched on | Join interpretation can change, subject to documented exceptions. Compare related-field queries including missing relations against the binary baseline; inspect the target-version settings. |
| `CPU priority` restored to factory settings / `"CPU priority" setting has been reset.` | Custom priorities were reset. This setting is obsolete in v19 documentation and may not be configurable in a project. Record the old values and benchmark representative workloads; do not assume they can or should be restored. |
| `Use LF for end of line on macOS` switched on / `End of line on Mac has been changed to LF.` | Default macOS text output changes; compare bytes and downstream imports. Set an explicit supported break mode where required. |
| `Don't add a BOM when writing a unicode text file by default` switched on / `Unicode byte order mark will no longer be added to text files by default.` | Default Unicode output changes; inspect bytes and test consumers. For `TEXT TO DOCUMENT` / `File.setText()`, use an explicit supported charset and break mode as needed; [4D explains BOM choices](https://blog.4d.com/en/invisible-characters-on-stage/). |
| `Use DirectWrite for text rendering in forms` switched on | Windows text rendering can change; compare clipping, wrapping and layout at supported DPI. |
| `Prefer null values than blank values` switched on / `"Map null value to blank value" will be disabled by default for newly created fields.` | This concerns the **default mapping property of newly created fields**, not a blanket conversion of existing values or fields to NULL. Inspect existing and newly created field properties; test NULL versus empty/zero and ORDA counts, queries and saves. Mapping remains a per-field choice where supported. |

## Version and evidence limits

The [text-file announcement](https://blog.4d.com/en/invisible-characters-on-stage/)
dates default LF/no BOM for text to 19 R2; the compatibility reference dates
XML behavior to 19 R3. Explicit parameters can override command defaults.
DirectWrite for new forms is documented from 19 R3 and the new-field NULL
mapping default from 19 R4. These are behavior/version facts, **not verified
rules for when a particular converter emits a line**. The supplied research
notes suggest compatibility-version thresholds for LF, DirectWrite and NULL,
and assume one for BOM; those emission conditions were not independently
verified. Never infer the prior setting solely from a threshold-triggered
message. Consult source/target settings and test the actual build.
