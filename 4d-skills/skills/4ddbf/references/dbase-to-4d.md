# dBase / FoxPro to 4D: types and artifacts

Reference for `4ddbf`: how dbf2json's view of an xBase application maps
onto 4D constructs when porting. Catalog type codes are those of
`4dcatalog` (see "Field Types" in `skills/4dcatalog/SKILL.md`).
These are candidates for an approved migration, not automatic changes:
preserve source data, review each field and constraint, and verify imports
and affected save paths on isolated copies.

## Column types

`dbf2json schema` reports the type letter (`type`), a readable
`typeName`, `length` and `decimals`. Suggested 4D mappings:

| Letter | typeName | Exported as | Suggested 4D type |
|---|---|---|---|
| `C` | Character | string, trailing blanks trimmed | Alpha (`type="10"`, `limiting_length` = length) up to 255; Text (`14`) above (Clipper allows longer) |
| `V` | Varchar | string | Alpha / Text as for `C` |
| `M` | Memo | string | Text (`14`) |
| `N` | Numeric | number, stored digits kept | Longint (`4`) when the integer range fits; otherwise assess Integer 64-bit (`5`), Real (`6`), or Text for exactness and supported operations |
| `F` | Float | number | Real (`6`) |
| `I` | Integer | number | Longint (`4`); with `autoIncrement` -> `autosequence="true"` primary key |
| `Y` | Currency | number, 4 decimals | assess integer minor units or Text for exactness; Real (`6`) only after precision review |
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

* **Precision.** 4D Real is a binary double and cannot represent many
  decimal fractions exactly, even with fewer than 15 significant digits.
  Assess exactness, scale, range and arithmetic; use suitable integer minor
  units or Text decimals when necessary. Integer 64-bit values converted
  into the 4D language can themselves lose precision.
* **Widths are not constraints.** A `C(30)` field always holds 30 bytes
  in the file, but the trimmed values are what matters; check the longest
  exported value before shrinking or growing a 4D `limiting_length`.
  Multi-byte code pages (cp932 ...) count *bytes*: a `C(10)` Japanese
  field holds at most 5 double-byte characters.
* **Blank vs. NULL.** Outside Visual FoxPro nullable fields there is no
  SQL NULL: a blank Numeric/Date exports as `null` but meant "empty" to
  the old application. Inspect how each field is used before choosing
  NULL, `0`, `!00-00-00!` or a separate flag; obtain approval for each
  lossy conversion. Overflow and invalid values need separate review.
* **Logical `?`** (never set) exports as `null`; verify application
  semantics before mapping it to false.
* **Leading spaces** in Character keys are significant (`SEEK` matched
  `"  0042"`, not `"0042"`). Decide whether the port keeps the padded
  form or normalises keys -- and normalise both sides of every relation
  the same way.
* **Case.** xBase comparisons depend on `SET EXACT` and on index
  expressions such as `UPPER(NAME)`. Compare source and target collation,
  uniqueness and lookup results before choosing an index; a regular 4D
  index is not automatically equivalent.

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
* Where a new primary key is needed, assess an auto-sequence and its range
  and preserve the original keys and mappings; xBase record numbers are
  not stable identifiers. Schema changes require approval.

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
