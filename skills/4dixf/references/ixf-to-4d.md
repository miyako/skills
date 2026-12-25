# Db2 / IXF to 4D: types and artifacts

Reference for `4dixf`: how ixf2json's view of a Db2 export maps onto 4D
constructs when porting. Catalog type codes are those of `4dcatalog`
(see "Field Types" in `skills/4dcatalog/SKILL.md`).
These mappings are candidates for an approved migration, not automatic
changes: preserve the source, review each field and constraint, and verify
imports and save paths on isolated copies.

## Column types

`ixf2json schema` reports the Db2 type (`type`, e.g. `DECIMAL(9,2)`), a
`typeName`, the IXF type code (`ixfTypeCode`), `length`, and for DECIMAL
`precision` and `scale`. Suggested 4D mappings:

| Db2 type (IXF code) | Exported as | Suggested 4D type |
|---|---|---|
| SMALLINT (500) | integer | Integer (`3`) |
| INTEGER (496) | integer | Longint (`4`) |
| BIGINT (492) | integer | Integer 64-bit (`5`) when values exceed Longint; check the exported range, Longint otherwise |
| DECIMAL / NUMERIC (484) | exact number with its scale | assess exactness and range; use Text decimal or suitable integer minor units when needed |
| REAL (480, length 4), DOUBLE / FLOAT (480, length 8) | number | Real (`6`) |
| DECFLOAT(16/34) (996) | decoding not yet verified | preserve source and verify decoding before choosing a mapping |
| CHAR(n) (452) | string, blank padded (`--trim`) | Alpha (`type="10"`, `limiting_length` = n) |
| VARCHAR(n) (448) | string | Alpha (`10`) up to 255 characters, Text (`14`) above |
| LONG VARCHAR (456), CLOB (408/964) | string | Text (`14`) |
| GRAPHIC / VARGRAPHIC (468/464), LONG VARGRAPHIC (472), DBCLOB (412/968) | string | Alpha (`10`) / Text (`14`) as above; n counts characters |
| CHAR/VARCHAR FOR BIT DATA (code pages 0), BINARY (912), VARBINARY (908) | `{"bytes", "hex"}` | BLOB (`18`); a 16-byte FOR BIT DATA key is often a UUID: Alpha 32 holding the hex text is easier to query in 4D |
| BLOB (404/960) | `{"bytes", ...}`, file with `--blobs DIR` | Picture (`12`) for images 4D reads, BLOB (`18`) otherwise |
| DATE (384) | `YYYY-MM-DD` | Date (`8`) |
| TIME (388) | `HH:MM:SS` | Time (`9`) |
| TIMESTAMP(p) (392) | `YYYY-MM-DDTHH:MM:SS.ffffff` | Date (`8`) + Time (`9`) pair, or Text when fractions matter -- check the data |
| XML (988) | string (the document) | Text (`14`), or Object (`21`) after converting to JSON deliberately |
| BOOLEAN, others | `{"unsupported", "raw"}` | decide from the DDL (`db2look`) and the raw bytes |

Notes:

* **Precision.** 4D Real is a binary double and cannot represent many
  decimal fractions exactly, even with fewer than 15 significant digits.
  DECIMAL holds up to 31 digits exactly. If exactness matters, assess
  scale and range and use suitable integer minor units or Text decimal;
  conversion of Integer 64-bit into the 4D language can lose precision.
* **NULL.** Db2 has real NULLs. Inspect each field's mapping and intended
  meaning; preserve the distinction from 0 / empty or use a flag when
  needed. Convert NULL to blank only with explicit per-field approval and
  account for non-UI saves.
* **NOT NULL / defaults.** For `nullable: false`, evaluate 4D's
  `not_null` and `never_null` properties separately; UI Mandatory behavior
  is not equivalent to rejecting NULL. `hasDefault` and
  `default` show Db2 default values; port them as 4D default values or
  in the ORDA entity's constructor/`event touched` logic.
* **Identity columns** (`GENERATED ... AS IDENTITY`) are not marked in
  the column records; find them in `db2look` DDL. Port them as a Longint
  `autosequence="true"` primary key and set the 4D sequence above the
  highest exported value after seeding.
* **Lengths.** CHAR/VARCHAR lengths are in bytes of the export code page
  (UTF-8: a Japanese character takes 3 bytes); GRAPHIC lengths are in
  characters. 4D's `limiting_length` counts characters, so the Db2 length
  is always enough; check the longest exported value before shrinking it.
* **Dates.** 4D Date covers years 100 to 32,767; Db2 accepts year 1.
  Verify whether `0001-01-01` is a sentinel before proposing a mapping;
  preserve unsupported source values unless a lossy conversion is approved.
  TIME `24:00:00` is valid in Db2 and not in 4D.
* **Names.** Db2 names are usually upper case (`CUST_NO`), possibly
  quoted mixed case or with special characters. 4D field names must be
  valid identifiers for ORDA: rename deliberately (`custNo` or keep
  `CUST_NO`) and record the mapping.
* **Case and collation.** Db2 string comparison follows the database
  collation (often binary/`IDENTITY`: case-sensitive). 4D compares
  case-insensitively by default, so unique keys that differ only in case
  can collide in 4D -- check before declaring a unique index.

## Keys, indexes and relations

* **Primary key.** `schema.primaryKey` (key order). Single-column integer
  keys map directly to a 4D primary key. For compound or text keys, add a
  Longint auto-sequence primary key to the 4D table and keep the original
  key columns with a composite unique index.
* **Indexes** (`schema.indexes`, from Db2 index records): index the same
  fields in 4D; `unique: true` becomes a unique index (check the case
  note above). Composite indexes become 4D composite indexes. Descending
  order does not need a separate 4D index.
* **Foreign keys** are not in IXF files. Read them from `db2look` DDL
  (`ALTER TABLE ... ADD CONSTRAINT ... FOREIGN KEY ... REFERENCES ...
  ON DELETE CASCADE|RESTRICT|SET NULL`), or infer them from matching
  key columns and the application's SQL joins. Confirm every relation
  against the data (each child value exists in the parent) before
  modelling it as a Many-to-one relation in the `.4DCatalog`; port
  delete rules as relation properties or trigger logic.

## Artifacts -> 4D

| Artifact | How to read it | 4D target |
|---|---|---|
| `.ixf` (+ `.lob`, `.xml` files) | `schema`, `export`, `dump` | `.4DCatalog` table + seeded data |
| Db2 index records (inside the `.ixf`) | `schema.indexes` | `.4DCatalog` indexes |
| `db2move.lst` | plain text | table names for `tabN.ixf` |
| `db2look` DDL | plain text SQL | relations, constraints, defaults, identity, views |
| Views | DDL | ORDA queries / computed attributes, or 4D SQL views |
| Triggers, SQL PL procedures and functions | DDL (`CREATE TRIGGER`, `CREATE PROCEDURE`) | 4D triggers / ORDA entity class code, project methods |
| Sequences | DDL | 4D auto-sequences or a counter table |
| Application SQL (embedded, JDBC/ODBC, stored queries) | source code | ORDA `query()` / `orderBy()`, or 4D SQL |

Porting notes:

* Db2 applications work in SQL sets and cursors. Port the intent with
  ORDA entity selections and entities; do not emulate cursors.
* Check constraints (`CHECK (...)`) become 4D field properties where
  possible (mandatory, range via code) or validation in the entity class.
* Generated columns (`GENERATED ALWAYS AS (expr)`) are exported with
  their values; port them as computed attributes rather than stored
  fields unless they are indexed and queried.
