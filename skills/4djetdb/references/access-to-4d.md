# Access to 4D: types and artifacts

Reference for `4djetdb`: how jetdb's view of an Access database maps onto
4D constructs when porting.
These mappings are candidates for an approved migration, not automatic
changes: preserve the source, review each field and constraint, and verify
imports and save paths on isolated copies.

## Column types

`jetdb schema` prints Access types; `--ddl sqlite` prints the equivalent
SQLite DDL. Suggested 4D mappings:

| jetdb / Access type | Meaning | Suggested 4D type |
|---|---|---|
| `Boolean` | Yes/No | Boolean |
| `Byte` | Integer 0–255 | Integer (or Smallint if targeting old 4D) |
| `Int` | 16-bit integer | Integer |
| `Long` | 32-bit integer; `AUTO` = AutoNumber | Longint; AutoNumber -> auto-increment primary key |
| `BigInt` | 64-bit integer (ACE) | Integer 64-bit (`type="5"`) for SQL use, or Text; 4D language conversion to Real can lose precision |
| `Float` | Single-precision | Real |
| `Double` | Double-precision | Real |
| `Money` | Currency, 4 decimals | Integer minor units or Text when exactness is required; Real only after an approved precision assessment |
| `Numeric` | Decimal(p,s), ACE only | Integer minor units or Text for exact decimals; assess range and arithmetic |
| `Timestamp` | Date+time | Date (`8`) plus Time (`9`), or Text when additional precision or zone information matters |
| `DateTimeExtended` | Extended date (ACE) | Date + Time or Text; check range and precision against 4D |
| `Text(n)` | Short Text, n chars | Alpha (`10`) up to 255 characters or Text (`14`) as needed; verify actual values |
| `Memo` | Long Text (RTF or plain) | Text (`14`), unclipped; note RTF flag |
| `Binary` | Binary data | Blob |
| `Ole` | OLE Object | Blob or omit; record the decision |
| `Guid` | GUID / Replication ID | Text(38) storing `{...}` form, or alpha UUID |
| `ComplexType` | Attachment / multi-value container | See "Complex columns" below |
| `CALC` marker | Calculated column (Access 2010+) | Not a stored column — recompute in 4D |

Notes:

* Evaluate `NOT NULL` per field against `.4DCatalog`'s `not_null` and
  `never_null` separately; UI Mandatory is not the same constraint.
  Assess `AllowZeroLength`, existing values and non-UI saves before changes.
* `Text(n)` is a *display/storage hint* in Access, not enforcement —
  Access truncates on entry but jetdb reads whatever is stored. Keep the
  length as a hint, do not assume the data obeys it.
* Some Access indexes enforce uniqueness; inspect each index's uniqueness
  and null behavior as well as enforced FK relationships. Do not make
  every index unique or discard a real constraint.

## Complex columns (Access 2007+)

jetdb flattens these for `export`; decide the 4D model explicitly:

* **Multi-value field** — exports `"v1;v2;v3"`. Options: keep the joined
  string verbatim, or normalize into a detail table (preferred when the
  values are queried individually — check `schema` for the hidden value
  table and `MSysComplexColumns`-style metadata).
* **Attachment field** — exports file names; `--attachments <DIR>` writes
  the files. Port as a table of attachment rows (file blob + metadata) or
  as a blob column per row, matching how the UI uses them.
* **Append-only Long Text (version history)** — the column holds the
  latest text; history lives in a hidden table whose ID the column
  exports. Port as a versions detail table if history matters.

## Application artifacts -> 4D

| Access object | jetdb command | 4D target |
|---|---|---|
| Table | `tables`, `schema`, `export` | `.4DCatalog` table + seeded data |
| Saved query (SELECT) | `queries list/show` | 4D method(s); ORDA entity selection for simple cases |
| Saved query (action: Update/Delete/Append/Make-Table) | `queries list/show` | 4D method with `UPDATE`/`DELETE`/`CREATE TABLE` or ORDA writes |
| VBA module / class / form module | `vba list/show` | `.4dm` methods; form-behind -> form methods |
| Form / report | `form list/controls/props` | `.4DForm` objects; report -> 4D print form or method-driven output |
| Named macro | `macro list/show` | `.4dm` method |
| Embedded macro (form/report event) | `macro embedded` | form method on that event |
| Data macro (table event/named) | `macro data` | trigger-equivalent: method called from write paths |
| Relationships without RI | `schema` DDL comments | model in `.4DCatalog` anyway; enforce in methods |

Porting notes:

* Access expressions (`ControlSource`, `RowSource`, `ValidationRule`,
  `DefaultValue`, query WHERE clauses) use Access SQL / VBA syntax —
  `Nz()`, `IIf()`, `Like "*x*"`, `#mm/dd/yyyy#` literals, `[bracketed`
  names. Translate each deliberately; bracketed names become 4D field
  names verbatim.
* `form props` `OnClick`/`OnLoad`/etc. values of `[Event Procedure]`
  point into the form's VBA module — pair `form props` with
  `vba show <form-module>` to recover the handler code.
* Combo/list `RowSource` may be a table, a query name, or an inline
  `SELECT ...`; `prop` on the control often shows the resolved value.
  Fixed value lists appear as `"a";"b";"c"` strings.
* Access reports map poorly to 4D's model: port the *data* and layout
  intent, expect to rebuild bands/subreports as 4D print objects or
  method-generated output.
* `~TMPCLPMacro` and other `~TMP*` objects are Access-internal clipboard
  macros — skip them.
