# Clarion TopSpeed to 4D: types and artifacts

Reference for `4dtps`: how tps2json's view of a Clarion application maps
onto 4D constructs when porting. Catalog type codes are those of
`4dcatalog` (see "Field Types" in `skills/4dcatalog/SKILL.md`).
These mappings are candidates for an approved migration, not automatic
changes: preserve the source, review each field and constraint, and verify
imports and save paths on isolated copies.

## Field types

`tps2json schema` reports the Clarion type (`type`), the stored
`typeCode`, `length`, `dim`, and for DECIMAL `digits`/`places`, for
strings `stringLength`/`picture`. Suggested 4D mappings:

| Clarion type | Exported as | Suggested 4D type |
|---|---|---|
| `BYTE` | integer 0–255 | Integer (`3`); Boolean (`1`) when the dictionary/code uses it as a flag (values 0/1 only -- check) |
| `SHORT` / `USHORT` | integer | Integer (`3`) for SHORT; Longint (`4`) for USHORT (exceeds 32,767) |
| `LONG` | integer | Longint (`4`); Date (`8`) / Time (`9`) when it holds Clarion standard dates/times (`--clarion-date`/`--clarion-time`) |
| `ULONG` | integer | Longint (`4`) if the values stay below 2^31, else Real (`6`) or Integer 64-bit (`5`) |
| `SREAL` / `REAL` | number | Real (`6`) |
| `BFLOAT4` / `BFLOAT8` | number (unverified layout) | preserve source and verify decoding before mapping to Real |
| `DECIMAL(d,p)` / `PDECIMAL(d,p)` | number with exact digits | assess exactness and range; use Text decimal or suitable integer minor units when needed |
| `STRING(n)` | string, trailing spaces trimmed | Alpha (`type="10"`, `limiting_length` = n) up to 255; Text (`14`) above |
| `CSTRING(n)` | string | Alpha, `limiting_length` = n - 1 (the NUL); Text above 255 |
| `PSTRING(n)` | string | Alpha, `limiting_length` = n - 1 (the length byte) |
| `PICTURE` | string (unverified layout) | Alpha / Text |
| `DATE` | `YYYY-MM-DD` | Date (`8`) |
| `TIME` | `HH:MM:SS.cc` | Time (`9`); hundredths are lost (4D stores seconds) |
| `GROUP` | members as columns | no field: its members become fields; keep the group label as a name prefix if members collide |
| `DIM(n)` field | JSON array | separate fields (`TAG1`..`TAGn`) when small and fixed, a child table when the elements are rows of their own, or Object (`21`) holding a collection |
| `MEMO` | string | Text (`14`) |
| `BLOB` (and `MEMO,BINARY`) | bytes / file | BLOB (`18`), or Picture (`12`) after checking the bytes are a supported image format |
| unknown type code | hex string | decide from the dictionary; do not guess |

Notes:

* **Precision.** 4D Real is a binary double and cannot represent many
  decimal fractions exactly, even with fewer than 15 significant digits.
  Assess exactness, scale, range and arithmetic; use suitable integer
  minor units or Text decimals when necessary. Conversion of Integer
  64-bit into the 4D language can itself lose precision.
* **Widths are not constraints.** A `STRING(30)` field always holds 30
  bytes in the file, but the trimmed values are what matters; check the
  longest exported value before shrinking or growing a 4D
  `limiting_length`. Multi-byte code pages (cp932 ...) count *bytes*: a
  `STRING(10)` Japanese field holds at most 5 double-byte characters.
* **Blank vs. NULL.** TopSpeed has no NULL. A zero `DATE`/`TIME` (and a
  zero LONG date converted with `--clarion-date`) exports as `null` but
  meant "empty" to the old application; strings are `""`, numbers `0`.
  Decide each target representation from its application semantics; do
  not collapse distinctions without explicit approval.
* **Leading spaces** in STRING keys are significant (Clarion compares
  padded strings). Decide whether the port keeps the padded form or
  normalises keys -- and normalise both sides of every relation the same
  way.
* **Case.** Keys with `nocase: true` sort and match case-insensitively,
  which is 4D's default string comparison: a regular 4D index is
  enough. A key without `NOCASE` on a string field relies on
  case-sensitive matching; check whether the application depends on it.
* **Field names.** Clarion labels are up to 30+ characters, may contain
  `:` only as the prefix separator, and are case-insensitive. The
  export uses the label (`CUS:NAME` -> `NAME`); use the `.txd` field
  descriptions for readable 4D names where the labels are cryptic.

## Keys and relations

A TopSpeed file stores its keys (`schema.keys`) but **not** the
relations between files. Those are in the dictionary (`.dct`; ask for
the `.txd` text export, which lists `RELATION` blocks with the parent
key, child key and referential-integrity rules) and in the code
(`ProcessView`, `VIEW ... JOIN`, `CUS:ID = ORD:CUSTID; GET(Customers,
CUS:KeyID)`).

* **Primary key.** A key with `primary: true`, or failing that the
  unique (`unique: true`) single-field key on a LONG -- often an
  auto-numbered ID. Map it to a 4D Longint primary key; keep the values
  so child rows still match. If the table has no suitable key, add a
  Longint auto-sequence primary key.
* **Foreign keys.** For each relation from the `.txd` (or inferred from
  a child key whose leading field matches a parent's primary key, e.g.
  `ORD:KEYCUST` on `ORD:CUSTID`), model a Many-to-one relation in the
  `.4DCatalog`. Confirm every inferred relation against the data (every
  child value exists in the parent) before modelling it.
* **Composite keys** (`KEYPRODUCTNUMBERVENDORDATE` on three fields) have
  no direct 4D counterpart: create a composite index in 4D if lookups
  use it, and keep a single-field primary key.
* **DUP / OPT.** `unique: false` keys are lookup/sort indexes; `optional`
  keys leave out rows whose key fields are all blank, so a "unique" OPT
  key allows several blank rows -- enforce uniqueness of non-blank values
  in code or a trigger if the port needs it.
* **Referential integrity** rules from the `.txd` (`Restrict`,
  `Cascade`, `Clear`) become 4D relation properties or trigger logic.

## Application artifacts -> 4D

| Clarion artifact | How to read it | 4D target |
|---|---|---|
| `.tps` file | `schema`, `export`, `dump` | `.4DCatalog` table(s) + seeded data |
| keys in the file | `schema.keys`, `--ddl sqlite` | `.4DCatalog` indexes; primary key |
| `.txd` dictionary export | plain text | field descriptions, pictures (`@D6` = date in a LONG), relations, validation, initial values |
| `.dct` dictionary | binary (needs Clarion) | ask for a `.txd` export |
| `.txa` application export / `.app` | plain text / binary | procedures, windows, browses, reports: read the `.txa` |
| `.clw` / `.inc` source | plain text (code page!) | `.4dm` methods / classes |
| `WINDOW` structures | in `.txa`/`.clw` | `.4DForm` -- rebuild, do not convert mechanically |
| `BROWSE` procedures | in `.txa` | list box forms over ORDA entity selections |
| `REPORT` structures | in `.txa`/`.clw` | 4D print forms or method-generated output |
| `.tps` MEMO/BLOB images | `--blobs DIR` | Picture fields, or files under `Resources/` |

Porting notes:

* Clarion file I/O is record-buffer based (`SET(key)`, `NEXT(file)`,
  `GET(file, key)`, `ADD`, `PUT`, `DELETE` against a global record
  buffer). Port the intent with ORDA queries, entity selections and
  entities; do not emulate the record buffer.
* `ACCESS:File.Fetch`, `Relate:File` and other ABC class calls carry the
  same meaning one level up; the dictionary relations tell you what
  `Relate:` cascades.
* Picture tokens (`@D6`, `@T4`, `@N10.2`, `@P###-####P`) define display
  and entry formats; carry them into 4D form object formats.
* Dates computed with `TODAY()`, `DATE(m,d,y)` and arithmetic on day
  numbers map to 4D `Current date` and date arithmetic once the LONG
  fields are converted to 4D Date fields.
