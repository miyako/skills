# ORDA Query Strings

`$dataclass.query()` and `$entitySelection.query()` take a query string
plus values and an optional `querySettings` object. Rules here apply to
both.

Reference: https://developer.4d.com/docs/API/DataClassClass#query


## Shape

```
attributePath comparator value {& | | attributePath comparator value} {order by attributePath {asc | desc}}
```

* The left side is an **attribute path** (`lastName`, `employer.name`,
  `info.city`), not an expression. To filter on a computed value, use a
  formula (below) or a computed attribute with a `query` function
  (`skills/4dorda/SKILL.md`).
* Conjunctions: `and` / `&`, `or` / `|`, `not` / `!`.
* `=` (and `==`) treats `@` as a wildcard and is neither case- nor
  diacritic-sensitive. `===` / `IS` treats `@` as a literal character.
* `IN :1` takes a collection value: `query("status IN :1"; ["open"; "new"])`.
* Booleans in the string are `true` / `false` (lowercase).
* Filter on a related entity through its key, `query("customer.ID = :1";
  $customer.ID)`. The value must match the attribute's data type, and an
  entity object passed against the relation attribute itself
  (`"customer = :1"; $customer`) is not a documented value: on 21 R5
  (100233) it raised no error and returned no usable selection.

## Placeholders

Pass values through placeholders, never by concatenating text into the
query string. Besides avoiding quoting and type errors, this prevents query
injection: a user-typed value is matched as a value, never parsed as
criteria. Placeholders do not authorize an attribute or a free-form query:
validate attribute paths against an allowed set and enforce the caller's
data-access policy separately.

```4d
// indexed placeholders: values follow the query string
$sel:=ds.Employee.query("lastName = :1 and salary > :2"; $name; $min)

// named placeholders: values go in querySettings.parameters
$sel:=ds.Employee.query("lastName = :name"; {parameters: {name: $name}})

// attribute-path placeholders: querySettings.attributes
$sel:=ds.Employee.query(":att = :1"; $value; {attributes: {att: $attrName}})
```

A placeholder may be used by several criteria: `"code = :1 or name = :1"`
with one value matches either attribute, and so does a repeated named
placeholder (checked on 21 R4, 21 R5 and 21.3 LTS). A bare `:n` without an operator is
not a criterion at all (the parser then reads the following `or`/`and` as
an attribute name: `The "or" attribute cannot be found in ...`). For a
contains-search over several attributes, put the `@` wildcards in the bound
value:

```4d
// contains-search across attributes, one value for both criteria
$t:="@"+$search+"@"
$sel:=ds.Employee.query("lastName = :1 or firstName = :1"; $t)
```


Named values are read only from `querySettings.parameters`; a flat object
such as `{name: $name}` is not used as a placeholder source.

## Null Values

| Goal | Write |
|---|---|
| Attribute is null | `query("spouse = null")` -- literal `null`; a placeholder holding Null does not work |
| Attribute is not null | `query("spouse # null")` |
| Different from a value, **including** nulls | `query("status # :1 \| status = null"; "closed")` |

`#` (`!=`) never returns entities whose attribute is null or undefined, so
"everything except X" silently drops the null rows unless the
`| attr = null` branch is added.

## Order By in the Query

An `order by` clause returns a sorted selection in one call:

```4d
$sel:=ds.Employee.query("salary > :1 order by lastName asc, firstName asc"; $min)
```

Several keys are separated by commas; the default direction is ascending.

## Relation Attributes in Queries

Attribute paths may traverse ORDA relation attributes without joins:

* **N→1** (`relatedEntity`): `customer.country = :1`; multi-level paths
  work too (`order.orderDate`).
* **1→N** (`relatedEntities`): a bare path such as
  `orderOrderDetails.quantity > :1` matches entities having **at least
  one** related element that satisfies the criterion.
* **`[]` and `[a]` collection notation applies to object-attribute
  collections only.** On a `relatedEntities` path both fail at runtime
  with `The "..." attribute cannot be found in The "..." dataclass`
  (error 1500). Measured on 21.2 LTS (100695).
* **Many-to-many / different-elements criteria** use the *class index*
  `{x}` (x ≠ 0) on additional occurrences of the same relation attribute:
  `orderOrderDetails.product.productCode = :1 and
  orderOrderDetails{2}.product.productCode = :2` returns orders having one
  line with product A and (possibly a different) line with product B.

Two more comparators worth knowing: `IN :1` takes a Collection value
(`query("statusId IN :1"; New collection(0;1))`), and `%` is *contains
keyword* for string/picture attributes (`productName % :1`).

Entity selections returned by a query can be further traversed:
`.customer` / `.order` on a selection projects to the related dataclass
(deduplicated), and selections can be chained (`$parts.productOrderDetails.order`).

## Formulas

A formula criterion is evaluated for each entity (`This` is the entity) and
must return a Boolean. It is sequential, so combine it with indexed criteria
when possible.

```4d
$sel:=ds.Employee.query("eval(Length(This.lastName) >= 30)")

var $settings:={args: {exclude: "-"}}
$sel:=ds.Employee.query("eval(checkName($1.exclude))"; $settings)  // args arrive as $1
```

* Text formulas must be wrapped in `eval()`; a Formula object can be passed
  as a placeholder value instead.
* Inside a formula only `&` and `|` are logical operators.
* When the query string comes from a user, pass `{allowFormulas: False}` in
  `querySettings` so that an `eval()` in the input raises an error instead
  of running code. This alone does not make arbitrary criteria authorized;
  constrain the query and its accessible data.

## Collections in Object Attributes

| Need | Write |
|---|---|
| One element matches several criteria | `query("places.locations[a].kind = :1 and places.locations[a].city = :2"; "home"; "paris")` |
| At least one element differs | `query("info.coll[a].val # :1"; 0)` |

Without a letter, criteria on `coll[]` may be met by **different**
elements, and `coll[].val # x` matches only when **all** elements differ.
Use one letter per linked group (up to 26 groups per query).

## Vector Similarity (4D 21+)

For an attribute storing `4D.Vector` objects (catalog:
`skills/4dcatalog/SKILL.md`), the value is a comparison object:

```4d
var $cmp:={vector: $vector; metric: mk cosine; threshold: 0.7}
$sel:=ds.Document.query("embedding > :1 order by embedding desc"; $cmp)
// $sel.first() is the most similar
```

| Property | Meaning |
|---|---|
| `vector` | Mandatory `4D.Vector` |
| `metric` | `mk cosine` (default), `mk dot`, `mk euclidean` |
| `threshold` | Default `0.5`; compared with `<`, `<=`, `>`, `>=` only |

* cosine / dot: higher = more similar → `> :1` and `order by ... desc`.
* euclidean: lower = more similar → `< :1` and ascending order.
* Only one vector attribute can drive `order by`; if the same attribute
  appears twice, the first comparison is used for ordering.
* Vectors usually come from an embeddings model, e.g. through 4D AI Kit
  (`skills/4daikit/SKILL.md`); for a local model and checking its quality
  see `skills/4dembeddings/SKILL.md`.
* **Thresholds are model-specific**: some models compress cosine scores
  into a narrow band (ruri-v3: unrelated texts ≈ 0.8), so 0.01 changes hit
  counts tenfold. Calibrate on the real corpus
  (`skills/demo-vector-search/SKILL.md`, "Calibrate the Threshold").
* **Low thresholds also slow the indexed query.** The vector index earns its
  keep only above the noise floor: on 300k x 768-dim vectors, threshold 0.85
  answered in ≈ 320 ms while 0.55-0.75 (returning nearly every record) took
  6-10 s — close to the ≈ 11 s full scan. Keep the threshold above the
  model's unrelated-text floor. Measured on 21 R5 with ruri-v3-310m.
* **Sanity check:** compare the results of `order by <attr> desc` with a
  brute-force ordering of `ds.T.all().toCollection(...)` by
  `$v.cosineSimilarity($q)`, using the same corpus and threshold. Investigate
  differences, including ties, precision, filtering and index behavior;
  neither a mismatch nor poor results alone identifies the cause.

### Creating the vector index in code

```4d
ARRAY POINTER($fields; 1)
$fields{1}:=->[Data]IndexedVector
CREATE INDEX([Data]; $fields; Vector cosine index; "IndexedVector_cosine")
```

* The second parameter is an **array of pointers**, not a field reference:
  `CREATE INDEX([Data]; [Data]IndexedVector; ...)` fails at runtime with
  `[59] 4D was expecting a table/variable` (and the analyzer only complains
  about a type cast). Pass the table reference first, then the pointer array.
* The index type constant is `Vector cosine index` (also `Vector dot index`,
  `Vector euclidean index`); the last argument is the index name.
* Headless builds can create the index after the import in the same
  `tool4d` run; on 300k x 768-dim vectors it takes on the order of a minute.
