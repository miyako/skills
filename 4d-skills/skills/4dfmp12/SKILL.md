---
name: 4dfmp12
description: >
  Read FileMaker Pro source files (.fmp12, and legacy .fp3/.fp5/.fp7) with
  the fmptools CLI: dump every table's columns and records as JSON or SQLite
  to recover the real schema, sample data and foreign keys of a FileMaker
  solution. Use when porting a FileMaker project to 4D, surveying an
  inherited project that ships a FileMaker source file, or verifying that a
  port's schema and seeded data match the original.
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

When a FileMaker source file is available, it is authoritative. Do not
reconstruct its schema or sample data from screenshots, string dumps or
guesswork: extract it, then verify any port against the extraction. A
reconstruction can silently diverge (missing rows, invented field types,
misread free-text vs. fixed-value fields); a dump cannot.

## Tool

`fmptools` (https://github.com/evanmiller/fmptools, MIT) provides:

* `fmp2json` -- dumps tables as JSON
* `fmp2sqlite` -- dumps tables into a SQLite database
* `fmp2excel` -- dumps tables into an Excel workbook

This skillset provisions `fmp2json` and `fmp2sqlite` (the formats agents
consume); `fmp2excel` is not built. Provision both through `4dtools`
(destination `tools/4dfmp12/`; Windows builds are x64-only). The upstream
releases do not ship a binary for every platform -- if `4dtools` reports no
artifact for this machine, build from source; fmptools is an autotools
(C/Gettext) project, not Rust, so there is no `cargo` step:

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
Keep it out of the published repository -- add its directory to the
consumer's `.gitignore` and `git rm --cached` it if it was committed -- and
attribute the original author in the port's README or About screen without
implying endorsement. Committing the source file itself redistributes work
you do not own.

Dumped text values can carry trailing **FileMaker Private Use Area
characters** (U+E000–U+F8FF), e.g. a value that displays as `01` dumps as
`"01\ue000"` -- FileMaker uses the PUA to mark formatting/value-list state,
and it survives into the JSON and SQLite dumps. When porting the data,
strip the range (keep only code points outside U+E000–U+F8FF) or seeded
records will not string-compare equal to the literals you see on screen.
Observed with app0138 (簡易プロジェクト管理) on 21.2-era fmptools.

When a download is a **zip archive** (check with `file`), its member names
may be **Shift-JIS encoded**; `unzip` then fails with `Illegal byte
sequence` on macOS. Extract with Python's `zipfile` and re-decode the stored
names:

```python
import zipfile
with zipfile.ZipFile("download.zip") as z:
    for info in z.infolist():
        name = info.filename.encode("cp437").decode("shift-jis")
        z.extract(info, "extracted")  # write under your own ASCII-safe name
```

The Claris sample applications this skillset ports live under
`https://content.claris.com/jpapps/<NNNN>` (e.g. app0126 at
`https://content.claris.com/jpapps/0126`); the download delivers the source
as `app<NNNN>.bin`; when `file` does not report it as a zip archive, it is
the `.fmp12` itself under a generic name -- copy it to a `.fmp12` name
before dumping.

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

Workaround: patch the unknown-code branch in `src/block.c` to skip the
single byte and continue (`p++; continue;`) instead of erroring out, then
rebuild (`touch src/block.c` first -- an unchanged timestamp makes
`make` report "Nothing to be done" and the old binary stays in place).
The dump that results is complete and valid: verify by checking FK
integrity, per-table row counts and timestamps against the app's
published screenshots, and by confirming no PUA characters survive (see
above). fmptools' pops on an empty path are guarded no-ops, so treating
0x25 as a POP is equally safe.

## Usage

```sh
# JSON: a list of tables, each {name, columns: [{name}, ...], values: [...]}
# where each row of `values` is a keyed object {column: value} -- iterate
# the object's keys, never assume positional arrays aligned with `columns`.
tools/4dfmp12/fmp2json "Source/HACCP管理.fmp12" /tmp/fmp.json

# SQLite: queryable with the sqlite3 CLI
tools/4dfmp12/fmp2sqlite "Source/HACCP管理.fmp12" /tmp/fmp.sqlite
sqlite3 /tmp/fmp.sqlite ".tables"
sqlite3 /tmp/fmp.sqlite "SELECT * FROM mHACCP;"

# "-" writes JSON to stdout
tools/4dfmp12/fmp2json "Source/HACCP管理.fmp12" -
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
5. Check the dump's dates against the port's "today-relative" screens. A
   sample authored years earlier seeds today-based screens (a day-detail
   view that opens on the current date, a month calendar) empty and makes
   overdue lists either empty or all-inclusive. Shift every seeded date by
   one offset — `Current date - SeedAnchorDate()`, the anchor being a
   meaningful source date — so the demo is live on first launch, and assert
   the shifted counterpart in the port's seed test.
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

## Limitations

* Layouts, scripts, value lists, custom functions, privileges and
  relationships (beyond FK column naming) are not extracted. Reconstruct
  UI behaviour from screenshots or a running FileMaker Pro install.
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
* FK/reference columns may not store the related primary key verbatim. In
  the app0130 sample, 購入.顧客外部キー holds the related customer's UUID
  with every hex letter `[A-F]` and the dashes stripped (digits only):
  `CBF9579B-CB11-43BD-813A-CE65A5238713` → `95791143813655238713`. Verify
  the mapping programmatically across all rows before porting (re-derive
  the rule from the parent rows and assert every child row resolves), and
  keep the original token in a provenance column.
