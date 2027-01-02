---
name: 4dfmp12
description: >
  Read FileMaker Pro source files (.fmp12, and legacy .fp3/.fp5/.fp7) with
  the fmptools CLI: dump tables, columns and records as JSON or SQLite to
  inspect schema and sample data and identify candidate foreign-key columns.
  Relationships are not extracted. Use when porting a FileMaker project to
  4D, surveying an inherited project that ships a FileMaker source file, or
  verifying that a port's schema and seeded data match the original.
---

# FileMaker Source Files (fmptools)

## Scope

This skill covers FileMaker Pro database files found in or beside a 4D
project:

* `*.fmp12` (FileMaker Pro 12 and later)
* `*.fp3`, `*.fp5`, `*.fp7` (legacy formats, partial support)

It does **not** cover 4D artifacts; use the owning skill for those
(`4dcatalog`, `4dform`, ...). FileMaker layouts, scripts, value lists and
relationships are **not** extracted -- only tables, columns and records.

## Why

When an authorized FileMaker source file is available, use it as the source
of truth rather than reconstructing schema or data from screenshots or
guesswork. An extraction can also be partial or misinterpreted: preserve
the source, inspect errors and omissions, and verify any port against
available source evidence.

## Tool

`fmptools` (https://github.com/evanmiller/fmptools, MIT) provides:

* `fmp2json` -- dumps tables as JSON
* `fmp2sqlite` -- dumps tables into a SQLite database
* `fmp2excel` -- dumps tables into an Excel workbook

This skillset provisions `fmp2json` and `fmp2sqlite` (the formats agents
consume); `fmp2excel` is not built. Provision both through `4dtools`
(destination `tools/4dfmp12/`; Windows builds are x64-only). The upstream
releases do not ship a binary for every platform -- if `4dtools` reports no
artifact for this machine, a source build may be considered only when the
user explicitly authorizes it; fmptools is an
autotools (C/Gettext) project, not Rust, so there is no `cargo` step. The
historical commands below do **not** prevent directory or binary collisions;
do not execute them as written. Obtain trusted source, use a fresh isolated
build directory, check dependencies, and install only after the checksum,
path, license and collision gates in [4dtools](../4dtools/SKILL.md) are met.
Do not modify the user's global PATH or overwrite an existing binary.

```sh
git clone https://github.com/evanmiller/fmptools && cd fmptools
# a fresh clone has no ./configure; generate it first (gettext from brew:
# export PATH="$(brew --prefix gettext)/bin:$PATH")
autoreconf -i -f
./configure && make
# the fmp2json / fmp2sqlite binaries land in the repository root
cp fmp2json fmp2sqlite ../<project>/tools/4dfmp12/
```

Note that fmptools extracts
tables only: pictures stored in container fields are not exported (their
blocks can be reassembled from the file's fragments, but there is no
supported CLI for it -- see
[references/container-pictures.md](references/container-pictures.md) for a
worked reassembly recipe).

The surveyed `.fmp12` usually belongs to the upstream author or the client.
Before publishing it, establish permission; a `.gitignore` does not untrack
already committed files. Inspect tracked paths and obtain explicit approval
before untracking anything. Attribute the original author in the port's
README or About screen where appropriate without implying endorsement.

Dumped text values can carry trailing **FileMaker Private Use Area
characters** (U+E000–U+F8FF), e.g. a value that displays as `01` dumps as
`"01\ue000"` -- FileMaker uses the PUA to mark formatting/value-list state,
and it survives into the JSON and SQLite dumps. In one app0138
(簡易プロジェクト管理) extraction with 21.2-era fmptools, these markers
affected comparisons to screen literals. Preserve the original dump:
private-use characters can also carry meaningful data. Investigate their
use in the source and, only with approval, produce a separately identified
normalized copy with the transformation and affected values recorded.

When a download is a **zip archive** (check with `file`), member-name
encoding varies by sample: some zips are **UTF-8 flagged** (app0125 製品管理
was), others store **Shift-JIS names**. macOS BSD `unzip` failed on both
observed non-ASCII cases (`Illegal byte sequence`). Python's `zipfile`
decodes UTF-8-flagged names automatically; a cp437→shift-jis re-decode may
be appropriate only when the decoded names are wrong and the encoding is
verified.

Before any extraction, inspect the archive and decoded destination names:
reject escaping or absolute paths, links, special entries, duplicates,
platform-colliding names and unsafe Windows paths. Use a new isolated
directory, never overwrite existing files, and stop if those checks cannot
be performed. Do not blindly call `extract` on untrusted members.

Do **not** re-decode every name unconditionally with
`errors='replace'`: on a UTF-8-flagged zip that corrupts the Japanese
names instead of fixing them (measured with app0125).

The Claris sample applications this skillset ports live under
`https://content.claris.com/jpapps/<NNNN>` (e.g. app0126 at
`https://content.claris.com/jpapps/0126`); a download can deliver the source
as `app<NNNN>.bin`. When it is not an archive, identify its format before
assuming it is `.fmp12`; if a renamed copy is needed, create it in a new
scratch location without overwriting existing files.

## Files saved by FileMaker Pro 21.0.1 (chunk code 0x25)

Both tools can abort on a `.fmp12` saved by FileMaker Pro 21.0.1 with

```
**** UNRECOGNIZED CODE 0x25 @ [783] *****
ERROR processing block, reporting partial results...
Error code: 11
```

exit status 1 and **no output at all** (observed on the app0123 sample
現場写真管理 App, fmptools v0.2.3 / fd32a6c). The 0x25 code is new in
21.0.1 saves; in every observed occurrence (7 blocks) it sits at payload
offset [783], exactly where the POP (0x40) that ends a truncated
column-metadata block would be expected, so it behaves as a
block-continuation/end marker.

Diagnosis: build `fmpdump` from the same source and read the 16 bytes
around the failing offset (patch `src/block.c`'s unknown-code branch to
`fprintf` the context to stderr) -- this confirms the position pattern
before changing anything.

An experimental patch skipped the byte (`p++; continue;`) in that sample;
an unchanged timestamp also required touching `src/block.c` to force a
rebuild. Row counts, timestamps and foreign keys were compared with the
available sample evidence. This does **not** establish completeness or that
skipping arbitrary unknown codes is safe; treating 0x25 as POP is likewise
an unverified interpretation outside that observation. Do not apply a
general unknown-code skip. Preserve the error, source and partial output,
and use a supported parser or investigate a separately reviewed, isolated
fix with source-specific validation. If completeness cannot be established,
report the extraction as incomplete.

## Usage

Use a new private scratch directory as `OUTPUT_DIR` and confirm both output
paths are absent before running; preserve independently verified source and
any previous dumps. These tools write data files and are not a preview.
Use only authorized data and keep dumps private. Stop on extraction failure;
`sqlite3` can create an empty database when its input is missing, so do not
run the inspection commands until extraction succeeds and the output exists.

```sh
# JSON: a list of tables, each {name, columns: [{name}, ...], values: [...]}
# where each row of `values` is a keyed object {column: value} -- iterate
# the object's keys, never assume positional arrays aligned with `columns`.
tools/4dfmp12/fmp2json "$SOURCE_FMP12" "$OUTPUT_DIR/fmp.json"

# SQLite: queryable with the sqlite3 CLI
tools/4dfmp12/fmp2sqlite "$SOURCE_FMP12" "$OUTPUT_DIR/fmp.sqlite"
# Inspect only after successful extraction and confirming the file exists.
sqlite3 "$OUTPUT_DIR/fmp.sqlite" ".tables"
sqlite3 "$OUTPUT_DIR/fmp.sqlite" "SELECT * FROM mHACCP;"

# "-" writes JSON to stdout
tools/4dfmp12/fmp2json "$SOURCE_FMP12" -
```

File names may contain spaces and non-ASCII characters; quote them.

## Interpreting the output

* Table and column names are the FileMaker names, verbatim -- they may be
  Japanese (`製造商品`, `モニタリング結果`) or follow FileMaker conventions.
* `_kp_ID` columns are primary keys; `_kf_*ID` columns are foreign keys.
  The suffix (`_kf_製品ID`) names the related table's occurrence.
* FileMaker stores record-creation/modification timestamps and account
  names as ordinary columns (e.g. `作成情報タイムスタンプ`); a port may
  simplify these -- decide explicitly and record the decision.
* Values are already decoded to UTF-8 (the tool handles FileMaker's SCSU
  text encoding); no further transcoding is needed.
* Empty repetitions, container fields and unstored calculations may come
  through as `null` or be absent; do not infer UI behaviour from their
  absence. Unstored calculations are dropped **per record**, not per
  schema: the column still appears in `columns`, but the key is missing
  from every row of `values` (observed for invoice totals in the 0140
  bike-shop sample). A port must recompute such values from the fields
  they summarize.

## Verification workflow

When porting a FileMaker solution to 4D:

1. Extract with `fmp2json` (or `fmp2sqlite` for ad-hoc queries).
2. Map each FileMaker table to its 4D table; record the mapping, including
   field renames, in the port's documentation.
3. Count records per table and compare against the port's seeded data --
   both schema (types, free text vs. fixed value sets) and content.
4. Rebuild the port's sample data from the dump, preserving the original
   text verbatim (including typos) unless there is a reason not to.
   When the seed file is JSON, remember that `JSON Parse` returns a
   **Date** for a plain `"yyyy-MM-dd"` string (`""` and full ISO
   timestamps stay Text): a seed helper typed `($iso : Text)` fails at
   run time with `[54] Argument types are incompatible`, which tool4d
   reports as a bare `[48] Syntax error` on the calling line and which
   aborts the method despite `ON ERR CALL` (unlike the error-15 case in
   `skills/4dlang/references/pitfalls.md`, where the method resumes after the
   failing statement); the LSP sees nothing. Type the
   parameter `Variant` and branch on `Value type` — return `Is date` as-is,
   convert date-bearing `Is text` explicitly (`Date` needs `/` separators or
   numeric components; see `skills/4dlang/references/pitfalls.md`), and pass
   `Is null` through as `Null` instead of calling `Date(Null)` (21.2 LTS
   100695).
   In one 21.2 LTS test a blank seeded text field read back as Null; guard
   nullable values and verify the actual round trip. Do not add `never_null`
   to every generated field: mapping changes NULL semantics. Follow
   [4dorda](../4dorda/SKILL.md) and obtain explicit approval for each
   separately justified field policy.
5. Check the dump's dates against the port's "today-relative" screens. A
   sample authored years earlier seeds today-based screens (a day-detail
   view that opens on the current date, a month calendar) empty and makes
   overdue lists either empty or all-inclusive. If the owner explicitly
   approves synthetic demo-date shifting, create a separate derived dataset
   using one offset — `Current date - SeedAnchorDate()`, the anchor being a
   meaningful source date — record the transformation, preserve the original
   dates and assert the shifted counterpart in the seed test. Do not shift
   real source records as a default.
6. When the source stores **Web Viewer content in a field**, the field
   value is usually the *whole* `data:` URL, prefix included
   (`data:text/html,…<!DOCTYPE html>…`), not the page source. Keep the
   value verbatim in the port's data, but strip everything up to the first
   comma before re-encoding the page as the 4D web area's data URL --
   re-encoding the prefix verbatim leaks it into the page as visible text
   (browsers render text preceding `<!DOCTYPE html>`). Detect it with
   `Position("data:"; $html)=1` and cut with
   `Substring($html; Position(","; $html)+1)` -- note `*` is not a 4D
   wildcard, so a shell-style `"data:*"` comparison never matches.
7. **Verify join-row foreign keys programmatically before seeding.**
   Distributed samples accumulate *orphaned join rows* — rows whose
   `_kf_*ID` no longer matches any `_kp_ID` (app0125 製品管理: 2 of 6
   製品»»部品 rows and 2 of 4 部品»»仕入先 rows pointed at deleted parents).
   Resolve every join row against the parent maps built from the dump and
   preserve and report all unresolved rows. Excluding or repairing a row is
   a substantive data decision: obtain explicit approval and record the
   disposition and count before producing a derived seed. The 4D side
   should re-assert resolution at seed time instead of trusting the seed file.
 8. **Turn every defect found in review into an automated gate, in the
    same commit as the fix.** A documented pitfall without a gate recurs —
    on app0125 the dead-button bug (async `DIALOG` without a window,
    `skills/4dstartup/SKILL.md`) was documented and then followed by a
    second dialog defect of the same family, because nothing failed the
    build. Gates are cheap and mechanical: a grep over `Project/Sources`
    (e.g. `DIALOG(` may appear only in the window-helper methods), a
    Python pass over the `.4DForm` JSON (label/input overlap, clipped
    labels, list-box columns wider than the box), an LSP/compile pass, a
    headless acceptance suite — all wired into one `dev/run-tests.sh`
    that ends in a greppable `RESULT: PASS`. When the port's forms come
    from a generator, patch the generator and regenerate — never hand-edit
    generated `.4DForm`/object-method files (a generator template kept an
    old broken statement and resurrected it on the next regeneration) —
    and let `git diff` after regenerating be part of the gate.
 9. **Verify at the layer the user experiences, with the mechanism that
    can actually observe that layer.** Each verification tool has a blind
    spot the layer above it hides: exit codes prove nothing (grep log
    markers), LSP/compile pass code that fails at run time, `FORM
    SCREENSHOT` captures the form canvas and cannot show a hosting window
    clipping it (`skills/4dform/SKILL.md`), synthetic clicks never reach
    forms in a background application. Before declaring a port defect
    fixed, reproduce the user's original path end to end — real window
    opens measured with `GET WINDOW RECT` logged from the form method,
    the button's exact statement executed in the form context — and
    confirm the *symptom* (not just a proxy) is gone.
10. **Re-check repo hygiene before committing: 4D runs rewrite structure
    files behind your back.** A GUI or tool4d run against the project
    silently rewrote `Project/Sources/catalog.4DCatalog`: the header
    comment block was stripped and `collation_locale` `ja-jp` was
    normalised to `ja` (app0125, 21.2 LTS 100695; the rewritten file was
    caught in `git diff` and restored). Run against an isolated copy where
    possible. Record and back up pre-existing changes before execution, then
    review the resulting structure diff; do not blindly restore from git
    and discard user work.

## Legacy fixed-width text exports (Zengin, JIS)

A FileMaker sample that exports Japanese bank/Zengin fixed-length text targets
**Windows-31J (CP932)**, where half-width katakana is one byte. In that case,
`File.setText()` with its default UTF-8 charset turned a 120-character record
into ~150 bytes and the bank rejected it even though the character count
looked correct. Earlier guidance reported a 1,332-byte file for a header,
8 data rows, trailer, end and blank line, without enough byte-level detail to
reconcile that total. Verify encoded record sizes and the exported **file
size** against the actual format and terminators, not just `Length($text)`.

Use the string API with the ICU charset name; no Blob conversion is needed.
Write only to an authorized new output path after checking for collisions:
`setText` overwrites existing files.

```4d
$file.setText($text; "Windows-31J"; 0)
$text:=$file.getText("Windows-31J"; 0)
```

The third argument is the break mode: `0` (`Document unchanged`) writes the
line breaks exactly as they are in the text. A 120-byte record followed by
CRLF occupies 122 bytes including the terminator. `1` (`Document with native
format`, the default) converts line endings to the platform's own -- LF on
macOS, which shrinks each CRLF pair to one byte; `2`, `3` and `4` force CRLF,
CR and LF. Windows-31J has no BOM, and `setText` adds no trailing NUL.

- 4D prefers the name **`Windows-31J`**, not `Shift_JIS`: it selects the
  Microsoft CP932 repertoire that the bank actually uses.
- A prior example replaced full-width spaces with ASCII spaces and other
  unsupported characters with `?`. This loses information: reject and report
  unsupported characters by default, or apply a documented substitution only
  when the recipient's specification and owner explicitly approve it. Verify
  each encoded record's byte length.
- Do not infer the encoding solely from line length or particular byte
  ranges: ASCII is valid in both UTF-8 and Windows-31J, and neither a
  120-byte record nor bytes `0xE0-0xEF` uniquely identifies an encoding.
  Obtain the encoding from the source specification or verify it against
  known source values; report ambiguity. Count the record separately from
  its line terminator (CRLF adds two bytes).
- `File.setText` with no charset uses UTF-8 even when the text looks like
  half-width katakana; the bug is invisible until the file is measured.
- `Character code` takes one argument; use
  `Character code(Substring($text; $i; 1))`.
- If a Blob path is unavoidable, `TEXT TO BLOB($text; $blob; Windows text format)`
  appends a NUL that must be removed, and `BLOB to text($blob; 3)` avoids the
  `[59]` error from the named constant. Treat this as a fallback; the string
  API is shorter and preserves line breaks explicitly.

## Limitations

* Layouts, scripts, value lists, custom functions, privileges and
  relationships (beyond FK column naming) are not extracted. Reconstruct
  UI behaviour from screenshots or a running FileMaker Pro install.
  Screenshot text can be recovered without a vision model: macOS Vision's
  `VNRecognizeTextRequest` reads Japanese UI reliably (request
  `ja-JP`+`en-US`, upscale small captures with `sips -z` first, sort the
  `y x w h\ttext` output by the second column to read top-down). tesseract
  is often absent; a ~30-line Swift script is enough -- see the
  a small Swift OCR helper when needed.
* Encrypted or password-protected files cannot be read.
* Legacy fp3/fp5/fp7 support is partial; verify the output against the
  file's known row counts before relying on it.
* Container data (pictures, files) is not extracted: the dump holds the
  column's internal reference token (e.g. `0A`, `08`), not the content.
  Port such columns as empty picture/blob fields and record that in the
  port notes -- or recover the bytes from the raw file first
  ([references/container-pictures.md](references/container-pictures.md);
  the recovered streams can then be seeded into the port's picture
  fields). Observed on app0130 (購入.写真) and app0123 (撮影写真.写真).
* A table can store a whole **Web Viewer payload** (an HTML/JS bundle) in a
  single field; the dump contains it verbatim. Decide explicitly whether
  the port keeps a 4D web area or rebuilds the UI natively, and record the
  decision in the port notes.
* FK/reference columns may not store the related primary key verbatim. In
  the app0130 sample, 購入.顧客外部キー holds the related customer's UUID
  with every hex letter `[A-F]` and the dashes stripped (digits only):
  `CBF9579B-CB11-43BD-813A-CE65A5238713` → `95791143813655238713`. Verify
  the mapping programmatically across all rows before porting (re-derive
  the rule from the parent rows and assert every child row resolves), and
  keep the original token in a provenance column.
