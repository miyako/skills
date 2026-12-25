---
name: 4dlocalise
description: >
  Localise a 4D project with XLIFF: Resources/<lang>.lproj/*.xlf files,
  :xliff: references in menus.json and .4DForm JSON, Localized string in
  .4dm code (Get localized string before 20 R7), ID-based vs object-name
  <group> rules, 4D's built-in Common* IDs, placeholders for counts and word
  order, line breaks, entity attributes that follow the UI language
  (computed get/orderBy), stored enumerations (key in data, label in UI),
  an in-app language switch, styled text in XLIFF, moving UI text out of
  the data file, pages served by the 4D web server, Japanese UI text
  conventions, and scripts that generate paired XLIFF files, convert form
  literals and cross-check IDs. Use when adding a language or replacing
  hardcoded user-visible strings.
---

# 4D Localisation (XLIFF)

## Scope

* where XLIFF files live and how they are named
* referencing strings from JSON (`:xliff:ID`) and code (`Localized string`)
* XLIFF structure rules that make or break resolution
* what to localise in menus, forms and methods -- `references/what-to-localise.md`
* data that follows the UI language (`nameEN` / `nameJA` → computed
  `name`) -- `references/language-attributes.md`
* enumerations stored as keys and shown as labels (status, category) --
  `references/stored-enumerations.md`
* UI text stored in the data file (styled-text rows, help pages) moved to
  XLIFF -- `references/data-text-migration.md`
* HTML pages served by the project's web server -- `references/web-pages.md`
* Japanese UI text: spacing, punctuation, what stays Latin --
  `references/japanese.md`
* generating paired XLIFF files, converting form literals and
  cross-checking IDs with scripts (`scripts/`)

### Not in this skill

| Topic | Skill |
|---|---|
| Version detection (`Localized string` needs 20 R7+), token suffixes, `.gitignore` | `4dproject` |
| `menus.json` structure and standard actions | [`4dproject` menus](../4dproject/references/menus.md) |
| Form JSON, list box headers, tab controls | `4dform` |
| Startup window that shows a localised title | `4dstartup` |
| Checking changed `.4dm` | `4dlsp` |

## Route Table

| Task involves | Open |
|---|---|
| Finding the strings to replace in `menus.json`, forms, `.4dm` | `references/what-to-localise.md` |
| Names/labels stored per language in the data | `references/language-attributes.md` |
| Status/category values stored as text and shown in lists, drop-downs, searches | `references/stored-enumerations.md` |
| UI text (descriptions, help, styled text) read from a table instead of the project | `references/data-text-migration.md` |
| Migrating legacy `tips.json` tooltip references | `references/tips-migration.md` |
| An HTML page served by the project (`WEB FOLDER`, `/RESOURCES/`) that the demo opens in a browser | `references/web-pages.md` |
| Writing or reviewing Japanese strings | `references/japanese.md` |
| XLIFF files, IDs, groups, Common IDs, line breaks, runtime language switch, generating XLIFF | this file |

References:
- `:xliff:` references in form object titles: https://developer.4d.com/docs/FormObjects/propertiesObject#title
- `Localized string`: https://developer.4d.com/docs/commands/localized-string
- Menu properties: https://developer.4d.com/docs/Menus/properties

## Survey first

Before changing anything, list the forms and their visible strings, the
user-facing strings in methods and classes (including stray literals in
another language), per-language fields in the catalog, and the startup
flow. Then agree with the user on: scope (UI labels only, or data and
messages too), the languages (source + targets, keep existing ones?), any
new per-language attributes, and whether displayed names should follow the
UI language.

**UI language and data language are separate decisions.** Sample data
and inputs may stay in their own language under every UI language; ask
early instead of translating them by default (demos:
`demo-presentation`, "Language Decisions").

### Following the OS language

For an application whose approved choices are Japanese and English, this
example selects Japanese for a Japanese OS and English otherwise. Do not
replace an existing startup method or discard other supported languages;
adapt the fallback to the application's requirements.

```4d
var $language:=Get database localization(User system localization)
SET DATABASE LOCALIZATION(($language="ja@") ? "ja" : "en")
```

## Files

```
<database folder>/
  Project/
  Resources/
    en.lproj/  menuEN.xlf  messagesEN.xlf  {FormName}EN.xlf
    ja.lproj/  menuJA.xlf  messagesJA.xlf  {FormName}JA.xlf
```

* `Resources/` is the **database-folder-level** folder, a sibling of
  `Project/` -- not `Project/Resources/`. XLIFF placed under
  `Project/Resources/` is silently ignored: `Localized string` returns
  `""`, `:xliff:` references render as raw tokens, and
  `SET DATABASE LOCALIZATION` fails silently.
* One `Resources/{lang}.lproj/` folder per language, **including the source
  language**. A language without its `.lproj` folder cannot be selected
  with `SET DATABASE LOCALIZATION` -- the call fails silently.
* File names carry a capitalised language suffix: `{name}{LANG}.xlf`
  (`menuEN.xlf`, never `menu.xlf`). Use the `.xlf` extension (files named
  `.xliff` were observed to be ignored).
* Group strings by purpose rather than in one monolithic file. A split
  that scales: `menu`, `messages` (alerts, window titles, formats),
  `fields` (labels shared by project forms, table input/output forms and
  print forms), `toolbar` (tooltips), plus one file per form only for
  form-only strings. One file per form duplicated ~30 shared field labels
  across 12 forms in one demo.
* Per-language documents other than XLIFF (sample-data JSON, help files)
  can sit in the same `.lproj` folders. `Localized document path("x.json")`
  returns the platform path of the file for the current language (verified
  en/ja); open it with `File($path; fk platform path)`. The command is not
  `Get localized document path` (look commands up with `4dlang`).

This XLIFF 1.2 example uses English as the source and Japanese as the
target (with `<target>` identical to `<source>` in its English file).
Preserve the actual source language of an existing project:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<xliff xmlns="urn:oasis:names:tc:xliff:document:1.2" version="1.2">
  <file datatype="plaintext" original="messages" source-language="en" target-language="ja">
    <body>
      <trans-unit id="Welcome_Title" resname="Welcome_Title">
        <source>Welcome</source>
        <target>ようこそ</target>
      </trans-unit>
    </body>
  </file>
</xliff>
```

4D resolves the displayed string from the **`<target>` of the current
language's file** — verified by putting a Japanese `<target>` in the
English file: every language then displayed Japanese, and
`SET DATABASE LOCALIZATION("en")` reported `OK` 1 while still showing
the Japanese text. In that English-source example, keeping `<target>`
identical to `<source>` in the English file prevents a translated target
from silently overriding the English strings.

## Referencing Strings

| Where | Syntax |
|---|---|
| JSON (`menus.json` titles, form `text`, `windowTitle`, tab `labels`, list box header `text`) | `":xliff:Welcome_Title"` |
| `.4dm` code, 20 R7+ | `Localized string("Welcome_Title")` |
| `.4dm` code, before 20 R7 | `Get localized string("Welcome_Title")` |

Decide by `compatibilityVersion` ("4D Version Detection" in
`skills/4dproject/SKILL.md`). In a 20 R7+ project, replace
`Get localized string` with `Localized string` (same command, simplified
name). Write either without a token suffix; if considering an existing token,
follow `skills/4dproject/SKILL.md` for project settings and mapping
verification. An existing occurrence alone is not proof it is correct.

**Counts and word order** -- never concatenate translated fragments; use a
template with a placeholder:

```4d
$text:=Replace string(Localized string("Welcome_SiteCount"); "{n}"; String($count))
```

with `{n} sites` in English and `観光名所 {n} 件` in Japanese.

**Several values.** Use numbered placeholders and one invisible helper so
each language can reorder them (`{1} of {2} projects` /
`プロジェクト {2} 件中 {1} 件`). It also works in list box footer and
column expressions:

```4d
//%attributes = {"invisible":true}
// LocalizedFormat
#DECLARE($id : Text; $values : Collection) : Text
var $text:=Localized string($id)
If ($text="")
	$text:=$id  // a missing entry stays visible instead of blank
End if 
var $i : Integer
For ($i; 1; ($values=Null) ? 0 : $values.length)
	$text:=Replace string($text; "{"+String($i)+"}"; String($values[$i-1]))
End for 
return $text
```

**Window titles set in code** (`Open form window`, `SET WINDOW TITLE`) are
user-visible strings too. A "find my window by title" reuse loop
(`4dstartup`) must compare with the *localised* title.

**Where `:xliff:` resolves.** Only in static JSON properties. A value
built in code -- a drop-down or tab `values` collection, a label set with
`OBJECT SET TITLE` -- must use `Localized string`. An input `placeholder`
accepts `":xliff:ID"` only as its whole value, never mixed with static
text. `Localized string` returns `""` and sets `OK` to 0 when the ID is
missing; fall back to a default rather than displaying an empty label.

**Lists built in code.** Keep a short list in **one** trans-unit, `|`
separated, so the translator sees the whole list and its order in
context, and split it in `On Load`:

```4d
Form.tripType:={values: Split string(Localized string("NewTrip_TripTypes"); "|"); index: 0}
```

When an approved conversion changes the data source to such an object,
review the existing `choiceList` / `saveAs` behavior and references before
removing those properties; test selection and stored-value semantics on a
copy. The same pattern works for parallel lists (a decimals list `2|2|0`
next to a currency list). Values that are **stored** need a key, not the
label (`references/stored-enumerations.md`).

## Switching Language at Runtime

* `SET DATABASE LOCALIZATION("ja")` affects only what is displayed **after**
  the call. Forms and subforms already loaded keep their labels: reopen
  them, or re-apply titles with
  `OBJECT SET TITLE(*; "lblName"; Localized string("Name_Label"))`
  (labels and buttons take `OBJECT SET TITLE`, not `OBJECT SET VALUE`).
* Collections built with `Localized string` for drop-downs and tabs must be
  rebuilt after the switch; keep the selected `index` and restore it.
* Language codes use a dash (`"fr-ca"`), `.lproj` folders an underscore
  (`fr_ca.lproj`).
* **Do not gate on `OK`.** Verified on 4D 21 R5 (build 100189): a switch
  that demonstrably changed subsequent `Localized string` resolution
  still set `OK` to 0 (`"ja"` on an en-current database), while a no-op
  switch to the current language set `OK` to 1.
* **Scope.** Without `*` the call applies to the host project **and every
  component**, in all processes; with `*` only to the project that called
  it. Passing no `*` makes components follow the UI; choose the scope
  deliberately after assessing effects on other processes and components.
* Built-in `Common*` IDs do **not** follow the switch (see "XLIFF Rules").
  4D's own design-mode windows do (the Explorer title turned Japanese);
  only `Common*` lookups from project code stay in the app language.
* **In-app language switch (verified, 4D 21 R5).** In one demo, a language
  drop-down on the start screen called an invisible `SwitchLanguage($code)`.
  This closes the current dialog: preserve unsaved edits and confirm that
  reopening is appropriate before adapting the pattern:

  ```4d
  If ($code=Get database localization(Current localization))
  	return 
  End if 
  SET DATABASE LOCALIZATION($code)
  CANCEL  // closes the current DIALOG(...; *)
  CALL WORKER(1; "<start method>"; {})  // 4dstartup: reopens it
  ```

  The start method's `SET MENU BAR(1)` re-localises `:xliff:` menu titles.
  Name the languages in their own language ("English", "日本語") and do
  not localise those names. Child windows already open keep their
  language until reopened. Stored data is not touched
  (`references/stored-enumerations.md`).
* Dates and numbers in list boxes and inputs follow the **OS** format
  ("Nov 25, 2026" on an English OS), not the database localisation. List
  it as a known gap rather than calling the UI fully localised.


## XLIFF Rules

* **ID-based vs object-name-based -- never mix them in one `<group>`.**
  * ID-based entries (referenced by `:xliff:ID` or `Localized string`) are
    standalone `<trans-unit>`s directly under `<body>`.
  * Object-name-based entries (automatic form localisation) are nested in
    `<group resname="[ProjectForm]">` → `<group resname="{FormName}">`, and
    each `resname` matches a form object name.
  * An ID-based entry placed inside a form group does not resolve through
    `:xliff:`, because 4D treats entries in form groups as object-name
    matches.
  Prefer explicit `:xliff:` IDs; they are clearer than object-name matching.
* **Built-in `Common*` IDs.** 4D ships its own XLIFF (`commonEN.xlf`, ...)
  with IDs such as `CommonMenuFile`, `CommonMenuEdit`, `CommonMenuItemQuit`,
  `CommonMenuItemCopy`, `CommonOK`, `CommonCancel`, `CommonYes`,
  `CommonNo`, `CommonClose`, `CommonTrue`, `CommonFalse`, and **never
  redefine them** in project files. They resolve in the 4D application's
  language and ignore `SET DATABASE LOCALIZATION`: in the 4D 21 R5 GUI,
  `:xliff:CommonCancel` stayed "Cancel" after switching to `ja` (OS en-GB,
  4D app UI Japanese). Use them only when the UI language always equals
  the app's language. When the language is chosen at runtime, define
  project IDs instead (`Button_Cancel`: Cancel / キャンセル), and copy the
  wording from 4D's own files
  (`4D.app/Contents/Resources/<lang>.lproj/Common<LANG>.xlf`) so it matches
  the system. A project ID that happens to share a `Common*` name looks
  translated in English and fails silently in Japanese: check the `ja`
  capture.
* **Line breaks.** 4D strings use CR (`\r`, `Char(13)`) as the line break.
  Inspect the original bytes (e.g. `xxd`) of a multi-line string before
  moving it to XLIFF. A literal CR inside XML is normalised to LF by the
  parser, so write `&#13;` where a CR is required. Keep a multi-line string
  out of **window titles**: `SET WINDOW TITLE` renders the break as nothing
  ("First lineSecond line"), so a title needs its own single-line ID
  (or join the lines before `SET WINDOW TITLE`) while the form body keeps
  the two-line original.
* **Escaping.** Escape `&`, `<` and `>` in XML text.
* **Source text changes.** If the meaning of the data or UI changed, update
  the English `<source>` too and tell the user.
* **Line endings of 4D files.** 4D source files mix CRLF and LF. Preserve
  each file's line endings; never convert them in bulk.

## ID Naming

Descriptive PascalCase IDs that show purpose and scope:

| Pattern | Example | Use |
|---|---|---|
| `MenuItem{Name}` | `MenuItemDemo` | menu item titles |
| `{Form}_{ObjectHint}` | `Main_HeaderValue` | form object text |
| `{Form}_Tab{Name}` | `Main_TabDescription` | tab labels |
| `Alert{Description}` | `AlertFileNotFound` | alert / confirm messages |
| `AlertButton{Name}` | `AlertButtonQuit` | alert / confirm buttons |
| `{Feature}_{Property}` | `Welcome_Title` | strings assigned in code |

For new IDs, use `^[A-Za-z][A-Za-z0-9_]*$` (for example,
`Model_Ready` rather than `model.ready`). Lint `id`/`resname` and
`:xliff:`/`Localized string` references against the project's convention.
Do not silently rename existing IDs: review all static and possible dynamic
references and obtain approval for a coordinated migration.

## Generating XLIFF

Keep one table of strings and generate the paired files instead of
editing languages × files XML by hand. In one demo, 12 files stayed in
sync through five rounds of string changes. From the consumer repository
root, set `SKILLSET` to the actual skillset root and choose a new output
directory:

```sh
SKILLSET=".agents"
python3 "$SKILLSET/skills/4dlocalise/scripts/xliff_pair.py" strings.json Resources-staged/
```

`strings.json` holds `"_languages": ["en", "ja"]` (first = source) and one
key per file name, each a list of `[id, text per language...]` rows. The
script fails on duplicate IDs, wrong column counts and redefined `Common*`
IDs, writes ID-based units directly under `<body>`, and writes line breaks
as `&#13;`. It reuses identical outputs and refuses differing existing files
or output symlinks. Generate changes in a new directory, compare them, and
apply approved replacements with backups; the script does not replace them.
For a new generated workflow, keep the table outside `Project/` (commit it
under a `tools/` subfolder the repository owns, or not at all). Do not
replace an existing localization source of truth without an approved
migration that preserves its strings, translations and consumers.

**Styled text.** A multistyle string is stored as `<span style=...>`
markup, which must be XML-escaped **once** inside `<source>`/`<target>`.
Write the markup raw in `strings.json`; `xliff_pair.py` escapes it on
write. When many paragraphs share fragments (bold terms, coloured API
names), generate the table with small helpers (`b(t)`, `api(t)` returning
`<span style="font-weight:bold">t</span>`, ...) instead of typing spans:
hand-escaped `&lt;span ...&gt;` in XLIFF was the error-prone step in one
demo. Do not put `color:#000000` in spans: it stays black in dark mode
([`4dcss` dark mode](../4dcss/references/dark-mode.md)). Show it in an input with
`"styledText": true`.

**Byte order mark.** 4D writes some JSON files (`menus.json`, `tips.json`,
some forms) with a UTF-8 BOM ([`4dproject` menus](../4dproject/references/menus.md)). Read
with `utf-8-sig`, or strip and restore it: `localise_form_json.py` keeps
it and `xliff_check.py` reads through it.

**Converting form literals.** In one demo, all 15 4D-written `.4DForm`
files round-tripped byte-exactly through Python and had no trailing newline.
That observation is not a guarantee for other files. Prove it per file
before a scripted edit (`4dform`, "Modification"):

```sh
SKILLSET=".agents"
python3 "$SKILLSET/skills/4dlocalise/scripts/localise_form_json.py" mapping.json Project/Sources/Forms/*/form.4DForm --dry-run
```

`mapping.json` maps exact literals to IDs. The script skips any file that
does not round-trip, replaces whole-value `text`, `windowTitle`,
`tooltip`, `placeholder` and `labels` items with `:xliff:` IDs, and lists
the literals it did not map. A skipped form makes the command fail without
writing any forms. Dry run is the default. Review the matches and unmatched
values, obtain approval, and preserve verified independent backups outside
disposable worktrees. Retain the printed SHA-256 values and, for one form,
set `MAPPING_SHA256` and `FORM_SHA256` to the approved values and apply
the reviewed inputs with:

```sh
SKILLSET=".agents"
python3 "$SKILLSET/skills/4dlocalise/scripts/localise_form_json.py" mapping.json path/to/form.4DForm \
  --apply --expect-mapping-sha256 "$MAPPING_SHA256" --expect-sha256 "$FORM_SHA256"
```

For multiple forms, repeat `--expect-sha256` in the same order as the form
paths. A changed mapping or form requires a new dry run and review. Use
isolated copies and avoid concurrent edits: byte checks are not a lock.
Atomic replacement preserves ordinary permission bits but may change
ownership or omit special mode bits, ACLs or extended attributes; do not use
it when those must be retained.
If an apply fails after writing some files, the command lists them; compare
and recover from backups as needed. Table forms (`Project/Sources/TableForms/`)
take the same path. Validate the result with `4dform`.

**Converting `tips.json` tooltips.** If conversion is requested, audit all
consumers and preserve the existing file until its removal is approved and
the migration verified. Load `references/tips-migration.md` for the
reference shape and safe conversion checks.

## Verification

* Check that referenced IDs exist in the required languages and investigate
  apparently unused IDs, including dynamically constructed references:

  ```sh
  SKILLSET=".agents"
  python3 "$SKILLSET/skills/4dlocalise/scripts/xliff_check.py" .
  ```

  It reports `MISSING` and `PARTIAL` IDs (exit 1) and `UNUSED` ones.
  Missing `Project/Sources` or invalid UTF-8 is an error, not a clean check.
  `Localized string("Step_Tab"+String($i))` is detected as a dynamic
  prefix; pass `--dynamic PREFIX` for IDs built in other ways.
* Each `.xlf` is well-formed XML (e.g. `python3 -c "import
  xml.dom.minidom,sys; xml.dom.minidom.parse(sys.argv[1])" file.xlf`).
* Changed `.4dm` files pass `4dlsp`.
* When 4D or tool4d is available (`4dcli`), run a test method that calls
  `SET DATABASE LOCALIZATION("ja")` then `Localized string` for several IDs,
  and again for the source language. On a temporary copy of the project, a
  throw-away startup method can loop over the languages, call the real
  init code and write the results with
  `File($path; fk posix path).setText(JSON Stringify($results; *))`.
  First inspect the init code and startup path for writes, external calls
  and other side effects; do not run them unless those effects and the
  target are authorized. Use authorized synthetic data, check method-name
  collisions, and choose a new private output path: `setText` overwrites an
  existing file. Inspect the output before sharing. The JSON demonstrates
  resolution for the tested IDs and languages without a GUI. Built-in
  `Common*` IDs were observed
  to stay English in tool4d (`CommonMenuItemQuit` → "Quit" under `ja`)
  and in the 4D GUI after a runtime switch (above). On a Japanese OS they
  have not been checked.
* `xliff_check.py` cannot see the `Common*` problem above: treat every
  `:xliff:Common*` as a warning when the project has more than one
  `.lproj`.
* **JA property taxonomy must match 4D's own localisation, not memory.**
  Property names that surface in demo UI (section titles, ruler labels,
  README prose) must use the terms 4D itself shows in the Japanese
  property list. The authoritative source is the installed application's
  resource bundle -- the JA docs site paths 404, so do not rely on it:

  ```sh
  grep -B1 -A1 'resname="PL_alignment"\|resname="PL_verticalAlignment"' \
    "/Applications/4D 21 R5 (100189)/4D.app/Contents/Resources/ja.lproj/PropertiesListJA.xlf"
  # PL_alignment = Horizontal Alignment -> 横揃え; PL_verticalAlignment -> 縦揃え
  ```

  Verified on 21 R5: Vertical Alignment = `縦揃え` (not `垂直揃え`),
  Horizontal Alignment = `横揃え` (not `水平揃え`), Justify =
  `両端揃え`, and the padding sides are `上/下/左/右パディング`. One
  demo said `垂直揃え`/`水平揃え` everywhere -- strings, XLIFF, README
  and committed screenshots -- and shipped the wrong term end to end;
  grepping the app's own XLIFF caught it in one step. `blog.4d.com` JA
  posts are a usable second opinion for feature nouns (`テキストエリア`,
  `入力オブジェクト`, `パディング`).
* `fourdform <form> --language ja` (`4dform`) resolves `:xliff:` from
  `Resources/ja.lproj`: a quick way to spot a literal left in a form.
* **Per-language runtime captures** can check visual fit with full 4D
  (tool4d cannot show forms). When a live capture is authorized, use
  `4dcli`'s `dialog_screenshot_with_data`, which sets the UI language
  before opening the form, or the real-window capture in its
  [shared-desktop reference](../4dcli/references/shared-desktop.md) for
  review images. Follow its watched shared-desktop safeguards and use
  private, non-colliding outputs. Capture relevant forms and languages:
  Japanese can be wider at the same font size, and two
  truncations in one demo (a tile subtitle, list box names) showed only in
  `ja` runtime captures. Static previews do not show strings built in
  code. Without 4D, ask the user to check label fit.

## Checklist

- [ ] `compatibilityVersion` checked; correct command name used
- [ ] `menus.json`, every `form.4DForm` and every `.4dm` scanned (`references/what-to-localise.md`)
- [ ] `Resources/{lang}.lproj/` exists for every language, source included
- [ ] `{name}{LANG}.xlf` files exist for every language
- [ ] ID-based entries directly under `<body>`, not in form groups
- [ ] No `Common*` ID redefined; none used where the language is switched at runtime
- [ ] Multi-line strings keep CR line breaks (`&#13;`)
- [ ] New IDs follow the project's naming convention; existing IDs are not renamed without an approved migration
- [ ] `xliff_check.py` reports no `MISSING` / `PARTIAL`; `UNUSED` reviewed
- [ ] Reviewed application UI text stored in data files and served HTML; preserved intended user data and documented any remaining localization gaps (`references/data-text-migration.md`, `references/web-pages.md`)
- [ ] Stored enumerations displayed through labels, never the stored key
- [ ] Every form captured at runtime in every language; no truncation
- [ ] Property-name terms match the installed 4D app's `Resources/<lang>.lproj/PropertiesList*.xlf` (JA: `縦揃え`/`横揃え`, not `垂直揃え`/`水平揃え`)
- [ ] `<source>` is English; `<target>` translated (identical in the English file)
