# SQLite to 4D: types and artifacts

Reference for `4dsqlite`: how sqlite2json's view of an SQLite database
maps onto 4D constructs when porting. Catalog type codes are those of
`4dcatalog` (see "Field Types" in `skills/4dcatalog/SKILL.md`).
These mappings are candidates for an approved migration, not automatic
changes: preserve the source, review each field and constraint, and verify
imports and save paths on isolated copies.

## Choosing a field type

SQLite has five storage classes (NULL, INTEGER, REAL, TEXT, BLOB) and
stores them per *value*, not per column. A column's declared type only
sets its affinity, which converts values on insert when it can (`'42'`
into an INTEGER-affinity column becomes 42, `'abc'` stays text). Choose
the 4D type from `profile` and the application's intent, using the
declared type and any `STRICT` constraints as evidence:

| `profile.storage` | Facts to read | Suggested 4D type |
|---|---|---|
| `integer` | `integer.only0and1` | Boolean (`1`) when the column means yes/no (declared `BOOLEAN`, `BOOL`, names like `is_*`, `has_*`) |
| `integer` | `integer.fits32bit` | Longint (`4`); Integer (`3`) only when the range is small and fixed |
| `integer` | not `fits32bit` | Integer 64-bit (`5`) for verified SQL paths, or Text; 4D language conversion to Real can lose digits above 2^53 |
| `integer` | a date convention (see below) | Date (`8`) / Time (`9`) after conversion |
| `real` | `real.min/max`, `withFraction` | Real (`6`); `withFraction` = 0 on an integral range may be an integer column stored as REAL |
| `text` | `text.maxChars`, `multiline` | Alpha (`10`, `limiting_length` ≥ `maxChars` and ≤ 255) for suitable short values, Text (`14`) otherwise |
| `text` | `looksLike.date` / `datetime` / `time` = all non-null rows | Date (`8`), Date + Time (`8` + `9`), Time (`9`), or Text if offsets/zones matter |
| `text` | `looksLike.integer` / `real` | numeric field after checking leading zeros and codes (`'007'`, ZIP codes, phone numbers stay text) |
| `text` | JSON content (check samples) | Object (`21`) |
| `blob` | `blob.formats`: jpg, png, gif, tif, bmp, webp, heic, pdf | Picture (`12`) for images 4D reads, BLOB (`18`) otherwise |
| `blob` | 16-byte values | inspect the application encoding before deciding whether a value is a UUID or another binary value |
| `blob` | plist, zip, gz, sqlite, ole, bin | BLOB (`18`), or decode and remodel |
| `mixed` | `counts` per class | decide: the dominant class with the others converted (record each conversion), a Text field, or an Object field holding the original value |
| `null` (`allNull`) | | inspect the code and schema; retain the field unless removal is explicitly approved |

`nullable: true` means at least one NULL. Inspect each field's meaning and
mapping; preserve NULL where it differs from empty/0, or use a flag. Map
NULL to blank only with explicit per-field approval and assess non-UI saves.

## Dates and times

SQLite has no date type; the application decides. Identify the
convention per column from `profile` and the code (`strftime`, `date()`,
`julianday()`, ORM field types):

| Convention | How it looks | Conversion |
|---|---|---|
| ISO-8601 text | `2024-01-31`, `2024-01-31 10:00:00`, `...T10:00:00.123Z` | split date / time; note `Z` / `+hh:mm` offsets |
| Unix epoch seconds | INTEGER about 1e9..2e9 | `!1970-01-01!` + days; time from the remainder (UTC) |
| Unix epoch milliseconds | INTEGER about 1e12..2e12 | divide by 1000 first |
| Julian day | REAL about 2.4e6 (`julianday()`) | day 2440587.5 = 1970-01-01 00:00 UTC |
| Core Data / Cocoa | REAL about 1e8..1e9, seconds since 2001-01-01 UTC | add 978307200 to get Unix seconds |
| .NET ticks | INTEGER about 6e17 | 100-ns units since 0001-01-01 |

Store UTC values as UTC in 4D and convert at display time, or convert to
local once during import -- decide and record it. Preserve the source
instant and relevant offset or zone when needed, and verify daylight-saving
transitions and ambiguous local times. 4D Date covers years 100 to 32,767.

## Declared types seen in practice

`declaredType` is free text; common spellings and their affinity:

| Declared | Affinity | Usual meaning |
|---|---|---|
| `INTEGER`, `INT`, `BIGINT`, `TINYINT` | INTEGER | integers; `INTEGER PRIMARY KEY` is the rowid |
| `BOOLEAN`, `BOOL`, `BIT` | NUMERIC | 0/1 |
| `REAL`, `DOUBLE`, `FLOAT` | REAL | doubles |
| `NUMERIC`, `DECIMAL(10,2)`, `MONEY` | NUMERIC | numbers; stored as INTEGER when integral, REAL otherwise; *not* exact decimals |
| `DATE`, `DATETIME`, `TIMESTAMP` | NUMERIC | text dates (usually), or epoch numbers |
| `TEXT`, `VARCHAR(n)`, `CHAR(n)`, `CLOB`, `NVARCHAR(n)` | TEXT | strings; `(n)` is **not** enforced -- use `maxChars` |
| `BLOB`, empty | BLOB | bytes, or anything |
| `JSON` | NUMERIC | JSON text |
| `UUID`, `GUID` | NUMERIC | text `xxxxxxxx-...` or 16-byte BLOBs |

`DECIMAL` money stored as REAL is binary floating point already: sums
may be off by a cent in the original too. If using integer minor units in
4D, first establish the currency scale and approved rounding rules, check
range and conversion results, and preserve the original values.

## Keys, indexes and relations

* **Primary key.** For a single `INTEGER PRIMARY KEY` (`rowidAlias`),
  choose Longint only when the values and expected growth fit; otherwise
  verify an Integer 64-bit or other lossless key path on the target. With
  `autoincrement`, configure an appropriate sequence above `sequence`
  after seeding and verify its range. For compound or text keys, consider
  a surrogate such as a Longint auto-sequence only after reviewing its
  capacity and relationships; preserve the original key semantics with a
  verified unique constraint. Ordinary tables have a rowid even without
  an alias, but the application may identify rows by other keys; export
  `--rowid` if other tables refer to it.
* **UNIQUE constraints and indexes** (`indexes[]` with `unique: true`)
  become unique 4D indexes. Check case first: 4D string comparison is
  case-insensitive by default, SQLite's `BINARY` collation is not, so
  values that differ only in case can collide in 4D. SQLite's `NOCASE`
  is ASCII-oriented; verify non-ASCII and locale-specific comparisons
  before claiming equivalent behavior.
* **Partial indexes** (`partial: true`) and **expression indexes**
  (`expression`) have no direct 4D equivalent: index the underlying
  column, and enforce partial uniqueness using a reviewed target design.
  Verify concurrency and every write path, including non-ORDA and bulk
  writes, rather than assuming entity code covers them.
* **Foreign keys** become Many-to-one relations in the `.4DCatalog`.
  SQLite enforces them only when the application enables
  `PRAGMA foreign_keys`; run `verify` and fix or document violations
  before relying on them. `onDelete: "CASCADE"` / `"SET NULL"` map to
  relation delete control or trigger logic. Relations the schema does not
  declare are often implied by `*_id` columns and the application's
  JOINs: confirm them against the data.
* **CHECK constraints and DEFAULTs** are in the table's `sql` and
  `default`; port them as field properties, triggers or entity class
  code. `DEFAULT CURRENT_TIMESTAMP` is UTC text.

## Application artifacts -> 4D

| Artifact | How to read it | 4D target |
|---|---|---|
| Table | `schema`, `profile`, `export`, `dump` | `.4DCatalog` table + seeded data |
| Index, UNIQUE, PRIMARY KEY | `schema.tables[].indexes`, `primaryKey` | `.4DCatalog` indexes, primary key |
| FOREIGN KEY | `schema.tables[].foreignKeys` | relations |
| View | `schema.views[].sql` | ORDA query in a dataclass function, or a computed attribute |
| Trigger | `schema.triggers[].sql` | 4D trigger or ORDA entity event |
| Generated column | `generated`, table `sql` | computed attribute |
| FTS virtual table | `type: "virtual"`, `module` | Evaluate a 4D keyword index on the source field; verify search semantics |
| R*Tree virtual table | `type: "virtual"`, `module: "rtree"` | Evaluate range queries on indexed numeric fields; verify spatial semantics |
| `user_version` and migrations | `info.header.userVersion`, application code | port the current schema only; keep the version for data imports |
| SQL in the application | plain text | ORDA `query()` / `orderBy()`, or 4D SQL |

Porting notes:

* SQLite SQL differs from 4D SQL and from ORDA in details that change
  results: `||` concatenation, `LIKE` case-insensitive only for ASCII,
  `GLOB`, integer division (`5/2 = 2`), `NULL` sorting first, `LIMIT`/
  `OFFSET`, `INSERT OR REPLACE` / `ON CONFLICT` upserts, date functions
  (`date('now','-7 days')`), `json_*` functions. Port the intent.
* Applications often keep several SQLite files (data, cache, settings,
  bundled reference data). Port the data and import reference data as
  seed data. Regenerate caches only after confirming they are reproducible
  and obtaining approval; preserve the originals.
* Inspect ORM conventions (Django `*_id`, Rails `created_at`/`updated_at`,
  Core Data `Z_PK`, `Z_ENT`, `Z_OPT` and `Z_PRIMARYKEY`) for application,
  synchronization and relation dependencies. Preserve or deliberately map
  needed values; do not discard bookkeeping merely because it is generated.
