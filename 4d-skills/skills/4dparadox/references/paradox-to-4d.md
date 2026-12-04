# Paradox to 4D: types and artifacts

Reference for `4dparadox`: how px2json's view of a Paradox / Delphi BDE
application maps onto 4D constructs when porting. Catalog type codes are
those of `4dcatalog` (see "Field Types" in `skills/4dcatalog/SKILL.md`).

## Field types

`px2json schema` reports the type symbol of Database Desktop's
Restructure dialog (`type`), a readable `typeName`, the `size` as Paradox
shows it and, for BCD, the `scale`. Suggested 4D mappings:

| Symbol | typeName | Exported as | Suggested 4D type |
|---|---|---|---|
| `A` | Alpha | string | Alpha (`type="10"`, `limiting_length` = size) -- size is in bytes, see the notes |
| `N` | Number | number (shortest round-trip decimal) | Real (`6`) |
| `$` | Money | number | Real (`6`) -- see the precision note |
| `#` | BCD | number with its stored scale | Real (`6`) when the magnitudes allow it; otherwise Text decimal or integer minor units |
| `S` | Short | integer | Integer (`3`) |
| `I` | Long Integer | integer | Longint (`4`) |
| `+` | Autoincrement | integer | Longint (`4`), `autosequence="true"`; set the 4D sequence above `info.autoIncrement` after seeding |
| `D` | Date | `YYYY-MM-DD` | Date (`8`) |
| `T` | Time | `HH:MM:SS[.mmm]` | Time (`9`) -- milliseconds are dropped |
| `@` | Timestamp | `YYYY-MM-DDTHH:MM:SS[.mmm]` | Date (`8`) + Time (`9`) pair, or one field if only one half is used -- check the data |
| `L` | Logical | boolean | Boolean (`1`) |
| `M` | Memo | string | Text (`14`) |
| `F` | Formatted Memo | bytes (Paradox rich text) | Text (`14`) after extracting the text by hand, or BLOB (`18`); record the decision |
| `G` | Graphic | bytes (usually BMP) | Picture (`12`) after checking the format is one 4D reads; convert BMPs if needed |
| `B` | Binary | bytes | BLOB (`18`) |
| `O` | OLE | bytes (OLE object) | BLOB (`18`) or omit; record the decision |
| `Y` | Bytes | bytes | BLOB (`18`) |

Notes:

* **Precision.** 4D Real is a binary double, like Paradox Number and
  Money, so those survive a round trip exactly. BCD holds up to 32
  decimal digits exactly; values with more than 15 significant digits, or
  money that must add up to the cent, do not survive Real. Check the
  actual magnitudes in the export; otherwise store integer minor units
  (Integer 64-bit / Longint) or a Text decimal and convert in code.
* **Widths are bytes.** An `A20` field holds 20 bytes: with cp932 at most
  10 double-byte characters. 4D's `limiting_length` counts characters, so
  the same size is always enough; check the longest exported value before
  shrinking it.
* **Blank vs. zero.** Paradox distinguishes blank from 0, `false` and an
  empty date; 4D fields default to 0 / empty. Seed blanks as 0 / empty
  unless the port gives blank a meaning (then use a nullable field or a
  separate flag).
* **Dates.** 4D Date covers years 100 to 32,767; Paradox can store earlier
  years. px2json flags dates before 0001-01-01; inspect any date before
  year 100 by hand.
* **Field names** may contain spaces, punctuation and non-ASCII letters
  (`Length (cm)`, `Währung`, `顧客名`). 4D field names must be valid
  identifiers for ORDA: rename deliberately (`Length_cm`) and record the
  mapping.
* **Case.** Paradox keyed tables order and match keys by the table's sort
  order (`info.sortOrder`): `ascii` compares bytes, so it is
  case-sensitive; the international orders (`intl...`, `ANSIINTL`, ...)
  are dictionary orders. 4D string comparison is case-insensitive by
  default, so keys that differ only in case can collide in 4D -- check
  before declaring a unique index.

## Keys, indexes and relations

* **Primary key.** A keyed table's first `primaryKey.length` fields.
  Single-field integer keys map directly to a 4D primary key. For compound
  or text keys, add a Longint auto-sequence primary key to the 4D table
  and keep the original key fields with a composite unique index.
* **Secondary indexes** (`info.files.indexes`, `.Xnn`/`.XGn` headers)
  show which fields the application searches and sorts on: index the
  same fields in 4D. A `.YGn`/`.Ynn` file is the companion of an
  `.XGn`/`.Xnn` file, not a separate index.
* **Referential integrity** and **table lookups** are stored in the
  `.VAL` file, which px2json does not decode. Read them in Database
  Desktop (Restructure, *Referential Integrity* and *Table Lookup*) or
  infer them: matching key fields, Delphi master/detail datasets
  (`TTable.MasterSource` + `MasterFields`), lookup fields (`FieldKind =
  fkLookup`, `LookupDataSet`, `LookupKeyFields`, `KeyFields`) and SQL
  joins in `TQuery.SQL`. Confirm every inferred relation against the
  data (each child value exists in the parent) before modelling it as a
  Many-to-one relation in the `.4DCatalog`; port cascade/restrict rules
  as relation properties or trigger logic.

## Application artifacts -> 4D

| Artifact | How to read it | 4D target |
|---|---|---|
| `.DB` table (+ `.MB`) | `schema`, `export`, `dump` | `.4DCatalog` table + seeded data |
| `.PX`, `.Xnn`/`.Ynn`, `.XGn`/`.YGn` indexes | `info.files.indexes` | primary key, `.4DCatalog` indexes |
| `.VAL` validity checks, defaults, lookups, RI | Database Desktop, or infer from code | field properties, 4D triggers / ORDA entity class code, relations |
| Delphi forms (`.dfm`, text form) and data modules | plain text (Windows code page) | `.4DForm` + form methods; rebuild, do not convert mechanically |
| Delphi units (`.pas`), C++Builder (`.cpp`/`.h`) | plain text | `.4dm` methods / classes; dataset navigation -> ORDA |
| `TQuery` / Local SQL | SQL in `.dfm` or code | ORDA `query()` / `orderBy()`, or 4D SQL |
| Paradox forms/reports/scripts (`.FSL`, `.RSL`, `.SSL`, ObjectPAL) | Paradox itself; binary | rebuild from screenshots and the data model |
| QBE queries (`.QBE`) | plain text | ORDA queries |

Porting notes:

* BDE code works on datasets and a cursor (`First`, `Next`, `Eof`,
  `Edit`/`Post`, `FindKey`, `SetRange`, `Filter`). Port the intent with
  ORDA entity selections and entities; do not emulate the cursor.
* Calculated and lookup fields defined in `.dfm` files are not stored in
  the tables; they become computed attributes or form expressions.
* BDE aliases (`DatabaseName`) point to directories; find the
  application's alias configuration (`IDAPI.CFG` / `IDAPI32.CFG`, or a
  path set in code) to locate every table it uses, including private
  directories and temporary tables.
