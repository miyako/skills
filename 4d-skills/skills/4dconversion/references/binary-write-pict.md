# Binary conversion, Write and PICT

For a binary database that contains legacy 4D Write plugin calls, convert the
database structure to a project **before replacing** the old plugin. Preserve
the original and review the export diagnostics before migrating plugin calls.

4D Write commands and constants can appear as numeric tokens after legacy
plugin parsing, for example:

```text
'12000;109'($Zone; 'k12003;22'; 2)
```

Do not manually guess command names from these tokens alone.
Export first, then replace the plugin with a compatible release
and compare the exported methods and forms against the original binary
behavior. The replacement repository must be named explicitly and its version
and manifest provenance retained. `miyako/4d-plugin-4D-Write` is the
compatibility replacement for 4D 21 or later; it also ships `WriteKit.4dbase`
for optional class support. Its migration guide states that old Write documents
cannot be opened directly and need separate conversion; preserve the old data
and check converted documents and templates for fidelity.

After installing the replacement, check **all** calls and constants, including
zero-argument functions, not just tokens or calls followed by parentheses.
Match legacy identifiers and localized names against the original plugin's
resources, and verify constant values against the replacement's manifest and
constant catalog. Keep a per-occurrence mapping. Check exported executable text
for NULs and damaged characters: a compiler may accept an unrecognized name
as a variable, so zero errors does not prove that the correct command or
constant was resolved. Check argument lists against the replacement's command
reference; do not add arguments merely to silence warnings when they are
documented as optional. Exercise representative calls and document storage
on copies, including existing BLOBs and templates.

When a GUI opening reaches startup code or a modal application screen before
Design mode, use the supported full-4D `--skip-onstartup` launch flag on a fresh
working copy. This suppresses the `On Startup` database method. Suppressing
startup is an opening aid, not evidence that export succeeded; for a bounded
unattended route, see the [temporary component procedure](unattended-export.md).

For a tested binary database configured to start in Application mode, setting
`open_in_custom_mode="false"` in a local `.4DLink` did not override that
startup environment. Do not treat it as a way to force Design mode. Likewise,
`--opening-mode` selects interpreted or compiled execution, not Design or
Application mode. The 4DLink `structure_opening_mode="1"` selects interpreted
execution; `skip_onstartup_method="true"` suppresses the startup method, not
the configured startup environment. Supply the actual path in `structure_file`.

To return from Application to Design, use the default menu's **Design mode**
item or an application menu item linked to the **Return to Design mode**
standard action, if available and permitted by the configured Design access
group. Once in Design, change **Database Settings > General > At startup** to
Design when appropriate. These are general recovery steps provided by the
user; they were not verified on the tested database. If the menu action or
access rights are unavailable, resolve the configuration rather than
repeatedly relaunching.

In full 4D, another user-suggested route is `INVOKE ACTION("designMode")`;
check `Action info("designMode").enabled` first and verify the actual switch.
This route was not tested on the database above. It is not a Design-mode
capability of tool4d.

4D documents Option-context-click followed by **Go to Design Mode** on macOS
([knowledge base](https://kb.4d.com/assetid=79609)); this requires an
accessible application window and was not verified for the tested database.
Verify that Design mode is actually available before exporting.

Only when data use or creation is separately authorized, preselect a matching
working-copy data file with `data_opening_mode="2"` and `data_file="..."`,
or create a new data file for the isolated structure using 4D. Never assume a
valid-looking 4DD belongs to the structure: a mismatch
dialog can indicate that their UUIDs differ. Preserve original data and never
alter it merely to run structure export. A missing or mismatched data file must
not be confused with an export result, and an opened 4D window in Application
mode is not evidence that Design-mode export controls are available.

## QuickDraw PICT assets

When a converted project or binary package contains classic QuickDraw PICT
assets, use the latest stable
[`miyako/quickdraw-cli`](https://github.com/miyako/quickdraw-cli/releases)
rather than an undocumented rename or blind format conversion. Select the
asset for the host platform from that release, verify its SHA-256 sidecar and
manifest before use, and confirm the installed `--version`; retain the
release files. The v0.1.2 macOS archive is universal arm64/x86_64 and signed;
the Windows release is x64. Do not substitute an unverified build for a
missing platform asset.

Inspect each input first. Choose a fresh output path; do not overwrite an
existing asset. Convert to PNG, SVG or PDF according to the intended use, and
retain the CLI fidelity diagnostics:

```sh
quickdraw inspect --input drawing.pict
quickdraw list-pictures --input archive.bin
quickdraw convert --input drawing.pict --output drawing.png
```

Start with strict fidelity. Use `--fidelity approximate` only when its
documented behavior is acceptable and preserve the resulting approximation
diagnostics. The v0.1.2 release notes describe added handling for legacy
PixMap metadata and an opt-in QuickTime still-image mode; each actual output
still requires PNG validation and a separate fidelity assessment.

For a missing font binding, inspect the picture and provide a schema-1
`--font-map` with the exact recorded ID, size and face. Follow the
[font-map documentation](https://github.com/miyako/quickdraw-cli/blob/main/docs/cli.md#explicit-bitmap-fonts)
and record font provenance; the tool does not discover a matching font.
An explicitly chosen substitute or portable outline can make an approximate
render possible without establishing original typography or fidelity. Review
the whole output for artifacts, including fallback text over embedded images,
before changing references.

QuickDraw PICT support is deliberately bounded; unsupported operations must
fail instead of silently disappearing. Updating a filename or reference is
only complete after confirming the target asset exists and every relevant
form, method, resource or menu reference resolves to it. For an archive or
resource fork, preserve a real PICT resource ID and do not substitute an
ordinal. Absence in the CLI inventory is evidence of no detected PICT container
for the tested inputs, not proof that a binary format contains no PICT data
under another container or resource representation.

Keep conversion diagnostics with each image. A successful render with an
`unverified_fidelity` warning is a candidate, not a fidelity-verified
replacement; compare with a trusted rendering before treating it as complete.
Keep unsupported PICTs and their references intact until a faithful conversion
is available, and distinguish an existing referenced file from a format the
target runtime can actually render.
