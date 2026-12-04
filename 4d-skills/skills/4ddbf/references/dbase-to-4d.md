# dBase / FoxPro to 4D: types and artifacts

Reference for `4ddbf`: how dbf2json's view of an xBase application maps
onto 4D constructs when porting. Catalog type codes are those of
`4dcatalog` (see "Field Types" in `skills/4dcatalog/SKILL.md`).

## Column types

`dbf2json schema` reports the type letter (`type`), a readable
`typeName`, `length` and `decimals`. Suggested 4D mappings:

| Letter | typeName | Exported as | Suggested 4D type |
|---|---|---|---|
| `C` | Character | string, trailing blanks trimmed | Alpha (`type="10"`, `limiting_length` = length) up to 255; Text (`14`) above (Clipper allows longer) |
| `V` | Varchar | string | Alpha / Text as for `C` |
| `M` | Memo | string | Text (`14`) |
| `N` | Numeric | number, stored digits kept | `decimals = 0` and length ≤ 9: Longint (`4`); length 10–18: Real (`6`), or Integer 64-bit (`5`) if used only through SQL; `decimals > 0`: Real (`6`) -- see the precision note |
| `F` | Float | number | Real (`6`) |
| `I` | Integer | number | Longint (`4`); with `autoIncrement` -> `autosequence="true"` primary key |
| `Y` | Currency | number, 4 decimals | Real (`6`) -- see the precision note |
| `B` | Double (Visual FoxPro) | number | Real (`6`) |
| `B` | Binary memo (dBase IV/V) | blob | BLOB (`18`) |
| `D` | Date | `YYYY-MM-DD` | Date (`8`) |
| `T` | DateTime | `YYYY-MM-DDTHH:MM:SS` | Date (`8`) + Time (`9`) pair, or one field if only one half is used -- check the data |
| `L` | Logical | boolean | Boolean (`1`) |
| `G` | General (OLE) | blob | BLOB (`18`) or omit; record the decision |
| `P` | Picture | blob | Picture (`12`) after checking the bytes are a supported image format |
| `W` | Blob | blob | BLOB (`18`) |
| `Q` | Varbinary | blob | BLOB (`18`) |
| `@`, `O`, `+` | dBase 7 Timestamp / Double / Autoincrement | raw bytes / number / number | Date+Time / Real / Longint auto-sequence |

Notes:

* **Precision.** 4D Real is a binary double. `N(18,4)`-style money and
  `Currency` values with more than 15 significant digits, or values the
  port must add up to the cent, do not survive a round trip through Real.
  Keep them as Real only after checking the actual magnitudes in the
  export; otherwise store integer cents (Integer 64-bit / Longint) or a
  Text decimal and convert in code.
* **Widths are not constraints.** A `C(30)` field always holds 30 bytes
  in the file, but the trimmed values are what matters; check the longest
  exported value before shrinking or growing a 4D `limiting_length`.
  Multi-byte code pages (cp932 ...) count *bytes*: a `C(10)` Japanese
  field holds at most 5 double-byte characters.
* **Blank vs. NULL.** Outside Visual FoxPro nullable fields there is no
  NULL: a blank Numeric/Date exports as `null` but meant "empty" to the
  old application (and `0`/empty date in its arithmetic). Seed 4D with
  `0` / `!00-00-00!` unless the port gives empty a different meaning.
* **Logical `?`** (never set) exports as `null`; xBase treated it as
  false.
* **Leading spaces** in Character keys are significant (`SEEK` matched
  `"  0042"`, not `"0042"`). Decide whether the port keeps the padded
  form or normalises keys -- and normalise both sides of every relation
  the same way.
* **Case.** xBase comparisons depend on `SET EXACT` and on index
  expressions such as `UPPER(NAME)`. 4D string comparison is
  case-insensitive by default; an index on `UPPER(...)` needs no 4D
  counterpart beyond a regular index.

## Keys and relations

xBase tables have no declared primary or foreign keys unless they belong
to a Visual FoxPro database:

* **Visual FoxPro DBC** -- `dbc` gives each table's `primaryKey` tag and
  the `relations` (child table/tag -> parent table/tag). Resolve tags to
  columns with `index` on the table's `.cdx` (the tag's `key`
  expression). Model each relation in the `.4DCatalog` (Many-to-one from
  child to parent) and port the `riinfo` rule: `R`estrict delete -> check
  in the delete path; `C`ascade delete -> 4D relation "delete related
  records" or code; `I`gnore -> nothing.
* **Free tables** -- infer keys from the index expressions (`unique`
  tags, tags named like the table, single-field keys) and from the code:
  `SET RELATION TO <expr> INTO <alias>` names the child key expression
  and the parent's controlling index; `SEEK`/`LOOKUP()` calls show
  lookups. Confirm every inferred relation against the data (every
  child key value exists in the parent) before modelling it.
* **Compound keys** such as `CUSTNO+DTOS(ORDDATE)` have no direct 4D
  equivalent: add a single-field key (auto-sequence ID) and keep the
  original columns as indexed fields.
* Add a Longint auto-sequence primary key to every 4D table that lacks
  an integer key; xBase record numbers are not stable identifiers.

## Application artifacts -> 4D

| xBase artifact | How to read it | 4D target |
|---|---|---|
| `.dbf` table | `schema`, `export`, `dump` | `.4DCatalog` table + seeded data |
| `.cdx`/`.idx`/`.ndx`/`.ntx` index | `index`, `info.indexes` | `.4DCatalog` indexes on the fields used for lookups and sorting; unique ones as unique indexes |
| `.dbc` database | `dbc` | table/field names (long names, captions), relations, primary keys |
| DBC stored procedures | `dbc` -> `storedProcedures` | `.4dm` project methods; triggers/rules called from them -> 4D triggers or ORDA entity class code |
| Field rules / defaults (DBC properties) | `dbc` -> `objects[].properties` | 4D triggers, ORDA entity class code, or form logic |
| `.prg` programs | plain text (code page!) | `.4dm` methods; work-area code -> ORDA |
| `.scx`/`.vcx` forms and classes (Visual FoxPro) | `export` (tables of objects) | `.4DForm` + form methods / classes -- rebuild, do not convert mechanically |
| `.fmt` / `@ SAY ... GET` screens (dBase/Clipper) | plain text | `.4DForm`; GET order -> entry order |
| `.frx` / `.frm` reports | `export` (`.frx`) / binary (`.frm`) | 4D print form or method-generated output |
| `.mnx` / `.mpr` menus | `export` / plain text | `menus.json` (see `4dproject`) |

Porting notes:

* xBase code works on *work areas* and a record pointer (`USE`,
  `SELECT`, `GO TOP`, `SKIP`, `REPLACE`, `SCATTER`/`GATHER`). Port the
  intent with ORDA entity selections and entities; do not emulate the
  record pointer.
* `SET FILTER`, `SET ORDER TO`, `INDEX ON ... FOR` define what a screen
  shows and in which order -- they become `query()`/`orderBy()` calls.
* Date literals `{^2024-03-15}` (VFP) / `CTOD("03/15/24")` (dBase,
  depending on `SET DATE` and `SET CENTURY`) must be translated with the
  application's date settings in mind; check them in the startup code.
* Macro substitution (`&cVar`) and `EVALUATE()` build code at run time;
  find what values they take before porting.
