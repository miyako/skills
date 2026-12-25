---
name: 4dcatalog
description: >
  Work with 4D Catalog source files (.4DCatalog), including understanding,
  modifying, and validating their XML structure against the 4D Catalog DTD,
  and visualizing the schema they describe as a diagram.
---

# 4D Catalog

## Scope

This skill covers 4D Catalog source files:

* `*.4DCatalog`

A `.4DCatalog` file is a 4D-specific XML artifact that defines the database
schema: tables, fields, primary keys, indexes, and relations.

Do not treat a `.4DCatalog` as generic XML. XML well-formedness is necessary
but is not sufficient to establish that the artifact is a valid 4D Catalog.

### Not in this skill

| Topic | Skill |
|---|---|
| Querying, saving, importing data through ORDA (`ds`, `fromCollection`, vector queries) | `4dorda` |
| Entity / dataclass classes in `Project/Sources/Classes/` | `4dorda` |
| Per-language field naming (`nameEN` / `nameJA`) | `4dlocalise` |
| Project layout (`Project/Sources/`, `Resources/`) | `4dproject` |

## Creating a new catalog

When instructed to create a new database schema:

- The file name must be `catalog.4DCatalog`.
- The file path must be `Project/Sources/catalog.4DCatalog`.
- Create `catalog.4DCatalog` only if it does not already exist.
- Create `catalog_editor.json` only if it does not already exist.
- If `Project/Sources/catalog.4DCatalog` already exists, ask the user for
  confirmation before replacing it.

## Validation (read this first)

From the consumer repository root, set `SKILLSET` to the actual skillset
directory (often `.agents`) and validate the catalog with:

```sh
SKILLSET=".agents"
CATALOG="Project/Sources/catalog.4DCatalog"
tools/4dcatalog/xmllint --noout --nonet \
  --dtdvalid "$SKILLSET/schemas/4dcatalog/base.dtd" "$CATALOG"
```

For a differently mounted skillset or nested project, replace these paths
with the actual locations.

Prefer `tools/4dcatalog/xmllint` (or `tools\4dcatalog\xmllint.exe` on Windows) over any
system-installed xmllint. If `tools/4dcatalog/xmllint` does not exist, provision it
first by reading `skills/4dtools/SKILL.md`.

- `--nonet` is **required**. Without it xmllint tries to fetch the remote
  DOCTYPE URL (`http://www.4d.com/dtd/2007/base.dtd`) which does not resolve
  and causes xmllint to hang or fail.
- `--dtdvalid` overrides the declared DOCTYPE with the local DTD copy.
- Do NOT use `--valid` or `--postvalid` -- they will attempt remote fetch.
- Do NOT try Python lxml, catalog files, or other workarounds. The command
  above is the correct and complete validation method.
- **Expected warning you can ignore:** xmllint will print
  `I/O warning : failed to load "http://www.4d.com/dtd/2007/base.dtd"`.
  This is normal and harmless. The `--dtdvalid` flag provides the real DTD.
  Check the exit code: 0 means validation passed.

### When 4D refuses the catalog

DTD validation checks the XML against the local catalog grammar; it does
not establish that a catalog will import or behave as intended in a
particular 4D version. When the DTD-valid file is rejected or behaves
differently after import:

1. Keep the original file and work on a disposable copy of the project and
   data.
2. Record the exact 4D version/build and the complete error or observed
   result.
3. Reduce the catalog to the smallest case that still reproduces the
   problem, then check the relevant field, index, and relation definitions
   against the DTD and current 4D documentation.

Do not treat a successful DTD validation as proof of runtime acceptance.
The local DTD declares UUID attributes as character data, so it does not
enforce their uniqueness. With `SKILLSET` and `CATALOG` set as above, check
for duplicate identifiers in defining elements:

```sh
python3 "$SKILLSET/skills/4dcatalog/scripts/check_catalog_uuids.py" "$CATALOG"
```

Exit `0` means no duplicate definitions were found, `1` means duplicates,
and `2` means the file could not be checked. The parser does not fetch
external DTDs and rejects internal DTD subsets. It checks case-insensitive
UUID text on `base`, `table`, `field`, `index` and `relation` elements;
references such as `field_ref`, `table_ref` and `field_uuid` are excluded.
It does not validate UUID format, references, historical IDs or runtime
behavior; perform DTD and applicable 4D validation separately.

When a port must preserve external UUID strings (e.g. FileMaker 主キー),
use a longint autosequence primary key plus a plain Text column holding
the original UUID verbatim (without the `unique` attribute), and resolve
foreign keys against that column while importing the data.

## Schema

The 4D Catalog DTD is:

```
schemas/4dcatalog/base.dtd
```

Use this DTD when validating a `.4DCatalog` file. It pulls in
`base_core.dtd` and `common.dtd` from the same folder; always pass
`base.dtd` to `--dtdvalid`.

Do not modify the DTD to make an invalid Catalog pass validation.

## Basic Structure

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE base SYSTEM "http://www.4d.com/dtd/2007/base.dtd" >
```

The DOCTYPE SYSTEM identifier is a conventional 4D reference. The URL does
not resolve over HTTP. The actual DTD is the local file
`schemas/4dcatalog/base.dtd`. Always keep the DOCTYPE declaration
exactly as shown -- do not change the SYSTEM identifier to a local path.
Validation uses `--dtdvalid` with the local DTD and `--nonet` to suppress
network access.

```xml
<base name="{ProjectName}" uuid="{BASE_UUID}" collation_locale="en-gb">
  <schema name="DEFAULT_SCHEMA"/>

  <!-- Tables go here -->

  <!-- Relations go here (after all tables, before indexes) -->

  <!-- Indexes go here (after relations, before base_extra) -->

  <base_extra>
    <journal_file journal_file_enabled="true"/>
  </base_extra>
</base>
```

- `journal_file_enabled="true"`: Catalog default for the global **Use log
  file** option. See [Journaling and Disposable Probes](#journaling-and-disposable-probes)
  for per-table inclusion, overrides and startup prompts.

## Element Ordering

The catalog XML must follow this order within `<base>`:
1. `<schema name="DEFAULT_SCHEMA"/>`
2. `<table>` elements (each containing fields, primary_key, optional table_extra)
3. `<relation>` elements
4. `<index>` elements
5. `<base_extra>` (journal settings)

## UUIDs

32-character hex string (0-9, A-F), unique within the catalog.

UUIDs must be **referentially consistent**: when a field has `uuid="X"`,
every `field_uuid="X"` and `<field_ref uuid="X">` in primary keys,
indexes, and relations must use the same value. Never change an existing
UUID.

**Deterministic fixture scheme** (for a new isolated catalog):

```
{prefix}{table_id 3 digits}{field_id 4 digits}{zero-padded to 32 chars}
```

Prefixes: `A` table, `B` base, `C` index, `D` relation, `F` field.

Example: table 1 field 2 = `F0010002000000000000000000000000`,
its index = `C0010002000000000000000000000000`.

This scheme is not globally unique and does not track previously used IDs.
Do not use it to merge catalogs or add to an existing one without checking
all existing and previously used identifiers. Generate new UUIDs for
existing projects, check for collisions, and never reuse a deleted
identifier. Preserve existing UUIDs and references.

## Naming Rules for Tables and Fields

References:
- 4D identifiers: https://developer.4d.com/docs/Concepts/identifiers
- Project catalog location and format: https://developer.4d.com/docs/21/Project/architecture
- Field definitions: https://developer.4d.com/docs/Develop/structure-fields
- Indexes: https://developer.4d.com/docs/Develop/structure-indexes

**Constraints:**
- Max **31 characters**
- Must begin with: **letter, underscore, or dollar sign** (`$`)
- Can contain: letters, digits, underscores, spaces (but avoid spaces)
- **Case insensitive** -- `Name` and `name` are the same identifier
- For SQL compatibility: only `_0123456789abcdefghijklmnopqrstuvwxyz` --
  no spaces

**CRITICAL -- Avoid reserved names as table or field names
(case-insensitive match).**

Common traps that agents fall into: `Type`, `Date`, `Time`, `String`,
`File`, `Folder`, `Form`, `Field`, `Table`, `Session`, `Storage`, `Log`,
`Length`, `Position`, `Null`, `True`, `False`, `Not`, `Old`, `Self`,
`This`, `Super`, `New`, `Query`, `Formula`, `Sum`, `Average`, `Max`,
`Min`, `Int`, `Num`, `Round`, `Mod`, `Char`, `Level`, `Timestamp`.

Instead of `type` use `itemType`, `penType`, `inkType`, etc. Instead of
`date` use `orderDate`, `createdDate`, etc. Instead of `string` use
`labelText`, etc.

Examples of reserved single-word 4D commands (not an exhaustive list;
verify against the target version's documentation):
`Sum`, `Average`, `Max`, `Min`, `Int`, `Dec`, `String`, `Date`, `Time`,
`Type`, `Length`, `Position`, `Num`, `Abs`, `Exp`, `Log`, `Cos`, `Sin`,
`Tan`, `Mod`, `Random`, `Round`, `Trunc`, `Char`, `Lowercase`,
`Uppercase`, `Substring`, `Bool`, `Choose`, `Not`, `Old`, `Modified`,
`Locked`, `Self`, `This`, `Super`, `Form`, `File`, `Folder`, `Table`,
`Field`, `Semaphore`, `Session`, `Storage`, `Null`, `True`, `False`,
`Undefined`, `Timestamp`, `Level`, `Keystroke`, `Variance`, `Formula`,
`ABORT`, `ACCEPT`, `ALERT`, `ASSERT`, `BACKUP`, `BEEP`, `CANCEL`,
`CONFIRM`, `DIALOG`, `IDLE`, `MESSAGE`, `PLAY`, `QUERY`, `REDRAW`,
`REJECT`, `RESTORE`, `TRACE`, `cs`, `ds`, `throw`

Also avoid 4D keywords: `If`, `Else`, `End if`, `For`, `While`, `Repeat`,
`Until`, `Case of`, `End case`, `Return`, `Break`, `Continue`, `var`, `New`

**Recommended conventions:**
- **Tables**: PascalCase, plural (e.g., `Persons`, `Companies`,
  `OrderItems`)
- **Fields**: camelCase (e.g., `firstName`, `lastName`, `companyID`)
- **No spaces** -- breaks ORDA dot notation and SQL
- Do not give a table the same name as a class (check
  `Project/Sources/Classes/` for existing `.4dm` files -- comparison is
  **case-insensitive**)
- **Relation names must not clash with field names** in the same table --
  both become ORDA attributes (e.g., if a table has field `company`, do not
  name a relation `name_Nto1="company"`)

## Field Types

| Code | Type | Notes |
|------|------|-------|
| `1` | Boolean | TRUE/FALSE |
| `3` | Integer (16-bit) | -32,768 to 32,767 |
| `4` | Longint (32-bit) | +/-2,147,483,647 -- **standard for primary keys** |
| `5` | Integer 64-bit | SQL engine only; converted to Real in 4D language |
| `6` | Real | +/-1.7E+/-308, 13 significant digits; do not use for identifiers |
| `8` | Date | Year 100 to 32,767 |
| `9` | Time | Stored as seconds |
| `10` | Alpha (string) | 1-255 chars; **requires `limiting_length` attribute** |
| `12` | Picture | Stored outside records; supports EXIF keyword indexing |
| `14` | Text | Up to 2 GB; B-tree indexes only cover first 1024 chars |
| `18` | BLOB | Up to 2 GB; binary data |
| `21` | Object | JSON key/value pairs; can contain nested objects, collections |

**Invalid type codes** (will cause 4D to reject/strip the field): `2`, `7`,
`11`, `13`, `15`, `16`, `17`, `19`, `20`. Always use the codes listed above.

**Vector field (4D 21+)** -- an Object field restricted to `4D.Vector`
values, required for vector similarity queries
(`skills/4dorda/references/queries.md`):

```xml
<field name="embedding" uuid="{UUID}" type="21" blob_switch_size="2147483647" id="5">
  <field_extra class_id="4D.Vector"/>
</field>
```

`<field_extra>` must stay the last child of `<field>` in the example
structure. See the 4D documentation for the supported vector field and
index behavior.

**Vector index** -- a top-level `<index>` with `type="20"` on the vector
field (see "Indexes"):

```xml
<index kind="regular" name="IndexedVector_cosine" uuid="{UUID}" type="20">
  <field_ref uuid="{FIELD_UUID}" name="IndexedVector">
    <table_ref uuid="{TABLE_UUID}" name="Tickets"/>
  </field_ref>
</index>
```

A `type="3"` (or other) index on a vector field is **not** a vector index:
a demo comparing "indexed vs scan" with one compares nothing. Also check
that the `type="20"` index belongs to the intended, non-trashed table.

## Field Attributes

Common attributes on `<field>`:
- `name` (required): Field name
- `uuid` (required): Unique identifier
- `type` (required): Numeric type code
- `id` (required): Sequential field number within the table (starting from 1)
- `limiting_length="N"`: **Required for Alpha (type 10)** -- max chars (1-255)
- `unique="true"`: Enforce uniqueness
- `autosequence="true"`: Auto-increment (for Longint primary keys)
- `autogenerate="true"`: Auto-generate value (for UUID primary keys)
- `not_null="true"`: Reject NULL values
- `never_null="true"`: Map NULL to blank/zero (4D language compatibility)
- `store_as_UUID="true"`: Store Alpha field as UUID format (breaks the Analyzer's ORDA relation resolution -- see Primary Keys)
- `outside_blob="true"`: Store data outside the record file
- `hide_in_REST="true"`: Hide from REST/ORDA exposure

## Primary Keys

A single-field primary key is required for ORDA access (tables without one
are invisible to ORDA) and for a table included in journaling, not for every
table unconditionally. Prefer explicit primary keys when representative
database behavior matters; see [Journaling and Disposable Probes](#journaling-and-disposable-probes)
for disposable fixtures.

**Longint auto-increment PK (recommended):**
```xml
<field name="ID" uuid="{UUID}" type="4" unique="true" autosequence="true" not_null="true" id="1"/>
<primary_key field_name="ID" field_uuid="{UUID}"/>
```

**UUID PK (alternative):**
```xml
<field name="ID" uuid="{UUID}" type="10" limiting_length="255" unique="true" autogenerate="true" not_null="true" id="1"/>
<primary_key field_name="ID" field_uuid="{UUID}"/>
```

## Journaling and Disposable Probes

When authoring disposable fixtures, either define a valid single-field
primary key (as above) or explicitly exclude the table from journaling.
Exclusion is valid for disposable probes that do not need journaling:

```xml
<table name="Parcels" uuid="A0010000000000000000000000000000" id="1" prevent_journaling="true">
  <field name="Caption" uuid="F0010001000000000000000000000000" type="10" limiting_length="255" id="1"/>
</table>
```

An every-table-primary-key probe guard is a conservative local fixture
policy, not a universal 4D schema rule. Do not change an existing
application's journaling policy just to suppress a prompt.

Per-table inclusion (`prevent_journaling`) is separate from the global
**Use log file** option. When the global option is enabled, 4D prompts to
create or select a journal when creating new data or opening data without
a journal. The default continues to be stored in the catalog
(`<journal_file journal_file_enabled="true"/>`). Starting in **4D 20 R3**,
backup settings may override it; precedence is **next to data > next to
structure > in structure**. That release introduced an override, not the
end of catalog storage. See the authoritative
[4D journal-management reference](https://blog.4d.com/enhancing-the-journal-management/).

A **Primary Key Manager** prompt alone does not establish a pre-v14
structure: a freshly authored modern project (for example,
`compatibilityVersion: 2100`) can also trigger it when a journaled table
lacks a primary-key declaration. Inspect project/catalog compatibility,
table journaling flags, primary-key declarations and startup diagnostics
before diagnosing migration. Use fresh modern disposable projects and data
for native probes; never click through migration or repair prompts on user
files. For features absent from tool4d, including Label Editor, follow
[4dcli's full-4D engine selection](../4dcli/SKILL.md#choosing-the-right-engine).

## Tables

```xml
<table name="TableName" uuid="{TABLE_UUID}" id="{TABLE_NUMBER}">
  <!-- fields -->
  <primary_key field_name="ID" field_uuid="{FIELD_UUID}"/>
</table>
```

- `id`: Sequential table number starting from 1
- `prevent_journaling="true"`: Excludes the table from journaling; see
  [Journaling and Disposable Probes](#journaling-and-disposable-probes)
  before changing an application's policy.
- `hide_in_REST="true"`: Hide from REST API

## Indexes

Indexes are defined as top-level elements (siblings of `<table>`, before
`<base_extra>`).

**Index type values:**

| Type | Meaning | Use for |
|------|---------|---------|
| `1` | B-tree | Primary keys, unique fields, composite indexes |
| `3` | Cluster B-tree | Foreign keys, booleans, low-cardinality fields |
| `7` | Automatic | **Default -- safe choice for agents** |
| `8` | Automatic for Object | Only for Object (type 21) fields |
| `20` | Vector | `4D.Vector` fields (4D 21+); see "Vector index" above |

**Index kind values:**

| Kind | Use for |
|------|---------|
| `regular` | Standard and composite indexes |
| `keywords` | Full-text search (Alpha, Text, Picture fields) |

**Primary key index (always required with PK):**
```xml
<index kind="regular" unique_keys="true" uuid="{INDEX_UUID}" type="7">
  <field_ref uuid="{FIELD_UUID}" name="ID">
    <table_ref uuid="{TABLE_UUID}" name="TableName"/>
  </field_ref>
</index>
```

Symptom of a missing one: the data file opens, but every save fails with
`Impossible to check non-indexed field ID in table X for uniqueness`,
then `The new entity of the "X" dataclass cannot be saved` -- 4D cannot
enforce `unique="true"` without an index. Seen on 21 R5 (100233) with a
hand-generated catalog that declared `<primary_key>` but no index; adding
the index element fixed it.

**Foreign key index:**
```xml
<index kind="regular" unique_keys="false" uuid="{INDEX_UUID}" type="3">
  <field_ref uuid="{FIELD_UUID}" name="foreignKeyField">
    <table_ref uuid="{TABLE_UUID}" name="TableName"/>
  </field_ref>
</index>
```

**Keyword index (for text search):**
```xml
<index kind="keywords" unique_keys="false" uuid="{INDEX_UUID}" type="7">
  <field_ref uuid="{FIELD_UUID}" name="textField">
    <table_ref uuid="{TABLE_UUID}" name="TableName"/>
  </field_ref>
</index>
```

**Composite index:**
```xml
<index kind="regular" unique_keys="false" name="IndexName" uuid="{INDEX_UUID}" type="1">
  <field_ref uuid="{FIELD1_UUID}" name="field1">
    <table_ref uuid="{TABLE_UUID}" name="TableName"/>
  </field_ref>
  <field_ref uuid="{FIELD2_UUID}" name="field2">
    <table_ref uuid="{TABLE_UUID}" name="TableName"/>
  </field_ref>
</index>
```

## Relations

Relations link tables via foreign key to primary key. They enable ORDA
navigation (the "R" in ORDA).

Reference: https://developer.4d.com/docs/ORDA/dsmapping

**In ORDA:**
- `name_Nto1` creates a `relatedEntity` attribute (e.g.,
  `person.employer` returns one Company)
- `name_1toN` creates a `relatedEntities` attribute (e.g.,
  `company.employees` returns many Persons)

```xml
<relation name_Nto1="employer" name_1toN="employees" uuid="{REL_UUID}"
  auto_load_Nto1="false" auto_load_1toN="false"
  integrity="reject" state="1">
  <related_field kind="source">
    <field_ref uuid="{FK_FIELD_UUID}" name="companyID">
      <table_ref uuid="{FK_TABLE_UUID}" name="Persons"/>
    </field_ref>
  </related_field>
  <related_field kind="destination">
    <field_ref uuid="{PK_FIELD_UUID}" name="ID">
      <table_ref uuid="{PK_TABLE_UUID}" name="Companies"/>
    </field_ref>
  </related_field>
</relation>
```

**Attributes:**
- `name_Nto1`: Relation name from Many to One (foreign key side to primary
  key side)
- `name_1toN`: Relation name from One to Many (primary key side to foreign
  key side)
- `auto_load_Nto1="false"`, `auto_load_1toN="false"`: Always `false` for
  ORDA/modern usage
- `integrity`: `"none"` (allow orphans), `"reject"` (block delete if
  related records exist), `"delete"` (cascade delete)
- `state="1"`: Active relation
- `foreign_key="false"`: Use `false` for 4D relations (use `true` for
  SQL-style foreign key constraints)

**Important:**
- The foreign key field must be the **same type** as the primary key it
  references -- and on 4D 21.2 both must be **longint**: an Alpha endpoint
  with `store_as_UUID="true"` or `autogenerate="true"` makes the importer
  silently drop the relation (no dialog, no log), and Text (type 14) or
  plain Alpha fields cannot be primary keys at all (data-file creation
  fails with "Wrong field type")
- Always create an **index on the foreign key field** (Cluster B-tree
  `type="3"` is ideal)
- `kind="source"` = Many side (foreign key), `kind="destination"` = One
  side (primary key)

## Comments on Tables and Fields

**Table comment** (inside `<table_extra>`):
```xml
<table_extra>
  <comment format="text">Description of this table</comment>
</table_extra>
```

**Field comment** (inside `<field_extra>`):
```xml
<field_extra>
  <comment format="text">Description of this field</comment>
</field_extra>
```

For agent-generated projects, use only `format="text"` (skip RTF).

### Review 4D-Saved Catalog Changes

After opening or saving a catalog in 4D, inspect the diff before accepting
the rewrite. Confirm that intended schema elements and identifiers remain
and that no unrelated changes were introduced. The serialization details
may vary by 4D version; do not rely on comments or formatting as a
persistent documentation store.

## Modifying an existing catalog

When modifying a `.4DCatalog`:

- Preserve the existing XML structure and element ordering.
- Make the smallest necessary change.
- Preserve elements and attributes not directly involved in the change.
- Do not remove unknown elements or attributes merely because they are not
  understood.
- Preserve the existing document encoding and XML declaration.
- Avoid unrelated formatting or whitespace changes.

Catalog changes can affect existing data and application behavior. Before
destructive or type-changing work, identify affected data, code, indexes and
relations; obtain explicit approval for the intended migration and verify an
independent recoverable backup outside disposable worktrees before applying
it. Do not assume that DTD validation proves data migration or application
compatibility.

### UUIDs are immutable

Never change an existing UUID. UUIDs are stable identifiers referenced by
the 4D runtime, data files, and other artifacts. Changing a UUID breaks
those references silently.

### Deleting a table

When removal is authorized, identify all `<relation>` elements where the
table is a source or destination and all `<index>` elements referencing its
fields. Include necessary catalog changes in the approved migration.
Independently assess foreign-key fields in other tables and the data they
contain; do not delete those fields or their data without explicit approval.
If the intended treatment is unclear, stop and ask.

### Deleting a field

When removal is authorized, identify `<index>` elements that reference the
field (check `<field_ref uuid>`), `<relation>` elements where it is a source
or destination, and any `<primary_key>` declaration. Include necessary
catalog changes in the approved migration; assess the stored values and
application dependencies separately.

### Renaming a table or field

Update the `name` attribute everywhere it appears:
- The element's own `name` attribute
- All `<field_ref name="...">` references in indexes and relations
- All `<table_ref name="...">` references in indexes and relations
- The `<primary_key field_name="...">` if renaming a PK field

Do NOT change the `uuid` when renaming.

### Changing a field type

- Fields at both ends of a relation must be the same type. If the field
  is used in a relation, remove the relation first, change the field type,
  then recreate the relation if both fields are now the same type.
- Check whether the field has an index. Some index types are not compatible
  with all field types (e.g., keyword indexes only work with Alpha, Text,
  Picture).
- If changing to Alpha (type 10), add `limiting_length`.
- If changing from Alpha (type 10), remove `limiting_length`.

### Adding a field to an existing table

- Assign the next sequential `id` value (one higher than the current max
  field id in that table).
- Generate a new UUID following the scheme in the UUIDs section.
- Do not reuse the id or UUID of a previously deleted field.

After any modification, validate the resulting file against the DTD.

## Visualizing a catalog

When the user asks to see, diagram, chart, map, or explore a catalog's schema
rather than edit it, use `4d-catalog-diagram`. It reads the same
`.4DCatalog` file and writes an interactive single-file HTML diagram, an SVG,
a PNG, or plain-text Mermaid/Graphviz source.

```sh
DIAGRAM_DIR=$(mktemp -d "${TMPDIR:-/tmp}/4d-catalog.XXXXXX") || exit 1
tools/4dcatalog/4d-catalog-diagram Project/Sources/catalog.4DCatalog \
  -o "$DIAGRAM_DIR/catalog.html"
```

The output is one self-contained file with no external assets, so it opens
straight from disk with no server. Without `-o`, the tool writes
`catalog.html` next to the input; avoid that default when an existing file
could be overwritten. Move the result to a requested destination only after
checking for collisions and obtaining approval for any replacement.

If `tools/4dcatalog/4d-catalog-diagram` does not exist, provision it first by
reading `skills/4dtools/SKILL.md`. Do not fall back to XSLT, Graphviz,
Mermaid, or a hand-written renderer — this tool exists to replace those. When
the user specifically wants a Mermaid `erDiagram` to paste into a document, or
Graphviz source to feed to `dot`, use `-f mmd` / `-f dot` rather than writing
that source by hand:

```sh
tools/4dcatalog/4d-catalog-diagram Project/Sources/catalog.4DCatalog -f mmd -o -
```

Both write to stdout with `-o -`, so they can be piped or appended directly.

To answer a question about the schema instead of drawing it, ask for JSON:

```sh
tools/4dcatalog/4d-catalog-diagram inspect Project/Sources/catalog.4DCatalog
```

The JSON lists every table, field, type and relation, plus an `analysis` block
naming tables with no primary key, isolated tables, and the most connected
tables. Prefer this over reading the raw XML when the question is about shape
rather than syntax.

A whole catalog is usually too much to look at. Narrow it:

| Intent | Flags |
|--------|-------|
| One table and its immediate relations | `--focus TABLE --depth 1` |
| A named set of tables | `--tables A,B,C` |
| Everything matching a pattern | `--tables-match '^INVOICE'` |
| What one field joins to | `--field TABLE.FIELD` |
| An image to paste into a document | `-f png --scale 2` |
| Mermaid source for a Markdown file | `-f mmd` |
| Graphviz source for another pipeline | `-f dot` |

Tables just outside the selection are drawn as dimmed stubs so the boundary is
visible; `--external-refs hide` removes them and `--external-refs include`
draws them in full.

In the HTML output, `file.html#TABLE` opens focused on one table and
`file.html#TABLE.FIELD` also highlights one field, which makes a rendered
diagram linkable from a review comment or an issue.

The tool reads the catalog without modifying it; output files still need
the collision safeguards above. It can run before validating.
Note that it is deliberately permissive — it will happily draw a file that
fails DTD validation, so do not treat a successful render as evidence that the
catalog is valid.

## DTD Errors

If a Catalog fails DTD validation, determine whether:

* the XML is malformed;
* an element is missing or unexpected;
* an attribute is invalid or missing;
* the document references the wrong DTD;
* the applicable 4D version uses a different structure; or
* the supplied DTD does not completely describe the artifact.

Do not "fix" validation failures by weakening or modifying the DTD.

## Complete Example

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE base SYSTEM "http://www.4d.com/dtd/2007/base.dtd" >
<base name="MyApp" uuid="B0000000000000000000000000000000" collation_locale="en-gb">
  <schema name="DEFAULT_SCHEMA"/>

  <table name="Companies" uuid="A0010000000000000000000000000000" id="1">
    <field name="ID" uuid="F0010001000000000000000000000000" type="4" unique="true" autosequence="true" not_null="true" id="1"/>
    <field name="companyName" uuid="F0010002000000000000000000000000" type="10" limiting_length="255" id="2"/>
    <field name="address" uuid="F0010003000000000000000000000000" type="10" limiting_length="255" id="3"/>
    <primary_key field_name="ID" field_uuid="F0010001000000000000000000000000"/>
  </table>

  <table name="Employees" uuid="A0020000000000000000000000000000" id="2">
    <field name="ID" uuid="F0020001000000000000000000000000" type="4" unique="true" autosequence="true" not_null="true" id="1"/>
    <field name="firstName" uuid="F0020002000000000000000000000000" type="10" limiting_length="80" id="2"/>
    <field name="lastName" uuid="F0020003000000000000000000000000" type="10" limiting_length="80" id="3"/>
    <field name="companyID" uuid="F0020004000000000000000000000000" type="4" id="4"/>
    <primary_key field_name="ID" field_uuid="F0020001000000000000000000000000"/>
  </table>

  <relation name_Nto1="employer" name_1toN="employees" uuid="D0010000000000000000000000000000"
    auto_load_Nto1="false" auto_load_1toN="false" integrity="reject" state="1">
    <related_field kind="source">
      <field_ref uuid="F0020004000000000000000000000000" name="companyID">
        <table_ref uuid="A0020000000000000000000000000000" name="Employees"/>
      </field_ref>
    </related_field>
    <related_field kind="destination">
      <field_ref uuid="F0010001000000000000000000000000" name="ID">
        <table_ref uuid="A0010000000000000000000000000000" name="Companies"/>
      </field_ref>
    </related_field>
  </relation>

  <index kind="regular" unique_keys="true" uuid="C0010001000000000000000000000000" type="1">
    <field_ref uuid="F0010001000000000000000000000000" name="ID">
      <table_ref uuid="A0010000000000000000000000000000" name="Companies"/>
    </field_ref>
  </index>
  <index kind="regular" unique_keys="true" uuid="C0020001000000000000000000000000" type="1">
    <field_ref uuid="F0020001000000000000000000000000" name="ID">
      <table_ref uuid="A0020000000000000000000000000000" name="Employees"/>
    </field_ref>
  </index>
  <index kind="regular" unique_keys="false" uuid="C0020004000000000000000000000000" type="3">
    <field_ref uuid="F0020004000000000000000000000000" name="companyID">
      <table_ref uuid="A0020000000000000000000000000000" name="Employees"/>
    </field_ref>
  </index>

  <base_extra>
    <journal_file journal_file_enabled="true"/>
  </base_extra>
</base>
```
