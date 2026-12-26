---
name: 4dsettings
description: >
  Inspect and carefully edit 4D settings files (.4DSettings), including
  read-only queries against a user-supplied default.4DSettings reference.
---

# 4D Settings

## Scope

This skill covers 4D settings files (`*.4DSettings`), including read-only
lookup of observed values and explanatory comments in a caller-supplied
`default.4DSettings` file.

It does not cover `4DPreferences.xsd` or `default.4DPreferences`; the latter
belongs to the user settings feature. Neither file is a source of settings
rules for this skill.

## Read-only lookup

`4dref` 1.1.0 and later can query a `default.4DSettings` XML file supplied by
the caller. Use the optional shared CLI provisioned by
[`4dtools`](../4dtools/SKILL.md) and its
[pinned installation instructions](../4dtools/references/tool-provisioning.md#4dref).
The CLI is available for macOS universal, Windows x64, and Linux x64/arm64.

```sh
4dref settings search path/to/default.4DSettings cache --format json
4dref settings get path/to/default.4DSettings \
  --at /preferences/com.4d/database/cache/@size_fixed --format json
```

Search is useful when the exact XML path is unknown; `get` queries an exact
slash-separated element path, with `/@attribute` for a specific attribute.
These commands inspect the supplied file only. The filename and SHA-256
identify the source, and the product version is reported as unknown when the
file does not declare one.

## Interpret cautiously

`default.4DSettings` is a practical reference, **not the authority** for
available settings or their defaults. 4D's declarations can drift from this
file: a new setting may be absent, and a recorded default may be stale.
Treat returned values as observations from this specific file, not verified
effective defaults or declarations.

* A missing entry is unknown; it does not mean the setting is unsupported.
* Compatibility comments may describe factory defaults for new structures,
  not the effective default for an existing structure.
* Do not infer support, validity, or runtime behavior from this lookup.

No `.4DSettings` schema or settings-specific validator is included. Generic
XML well-formedness checks do not validate 4D settings.

## Editing

Treat `.4DSettings` as a 4D-specific artifact, not merely generic XML.
Preserve existing structure and unknown elements/attributes, make the
smallest necessary changes, and do not invent schema rules or semantics.
Do not modify the schema collection to make a file pass validation.

Do not generate or auto-populate settings files from the reference, and do
not bundle `default.4DSettings` or other example settings content with this
skillset. Query the user's own file when available; otherwise leave settings
unknown.
