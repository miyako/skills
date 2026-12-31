---
name: 4dlang
description: >
  Look up correct 4D syntax before writing code, across both the classic 4D
  language and the 4D object (OOP) language, via 4d-language-classic and
  4d-language-oop. The two corpora overlap (classic `File` vs OOP `4D.File`),
  so query both and compare rather than picking one language up front.
  Also covers language pitfalls that compile but misbehave: left-to-right
  operator evaluation, case-insensitive text comparison and the @ wildcard,
  object literal keys and computed-key assignments, Value type / Is number
  guards and Null, File / Folder path types (platform versus POSIX and 4D
  filesystem paths), number formatting
  (`String` with a format pattern or a locale decimal separator), `4D.File` /
  `4D.Folder` behaviour, `var`
  inside blocks, Formula and This capture, .call() arguments, 4D.HTTPRequest body
  types and callbacks, stretched timers in background windows, commonly
  mis-guessed signatures.
---

# 4D Language Lookup

## Scope

This skill looks up correct 4D syntax and compiler-verified examples before
writing or fixing code, across **both** 4D language subsets:

* **classic 4D language** (procedural commands, e.g. `ALERT`, `Get document size`)
  via `4d-language-classic`
* **4D object (OOP) language** (classes and their members, e.g.
  `4D.File`, `Collection.orderBy`) via `4d-language-oop`

Use it for language syntax and API lookup; select a different primary skill
for a form, catalog, ORDA, or compiler-diagnostic task and consult this skill
only when that task needs language details.

Both are deterministic, offline lookup tools over a compiler-verified IR --
not language models. The same query always returns the same result on any
machine. Neither substitutes for `validate`/`check-syntax` (see the `4dlsp`
skill) -- always still compile-check the code you write.

### Corpus version and verification scope

The source pins in this skillset use **21 R5 BETA**, from the documentation
corpus at commit
`1dfd4e7eb832d19361f8ec1f4801603899087ca3`: 1,460 classic commands and
528 OOP members across 51 class records. Installed binaries can be older:
updating `.agents` does not replace `tools/4dlang/`. Inspect the installed
tools' metadata; if a newer snapshot is needed, follow `4dtools` and obtain
explicit approval before replacing existing binaries.

`compilerVerified` means a clean `tool4d` **checkSyntax in fixture projects**,
using build `21R5.100156`. It is not runtime execution, full-application
compilation, or exhaustive argument-count validation. All 1,338 classic
synthetic methods and 528 OOP synthetic methods passed that check; the 122
classic View Pro commands have no synthetic examples. Unverified documentation
examples remain labelled as such.

OOP responses include additive `snapshot` provenance and, where applicable,
`syntaxWarning` and example `verificationScope` fields. Read these before
adapting an example. In particular, `Folder.new`'s documented trailing `*`
is rejected by this compiler, and quota properties document
`4D.QuotaManager` while the compiler accepts `4D.QuotaManagerClass`.
Classic example provenance states its verification scope too.

Both CLI repositories retain `data/vendor/r5_conflict_inventory.json` and
`data/vendor/r5_snapshot.json`, with reviewed conflict dispositions and
source-bound evidence. The inventory is not an exhaustive audit of all prose.
For example, database parameter 135 documents seconds for GET and minutes
for SET; do not assume identical units. Version-less `docPage` URLs can show
newer documentation than an installed binary's embedded snapshot.

The beta corpus is a reference, not the consumer project's target version.
Check the project/runtime version before using newly returned APIs; validate
against the intended runtime, not merely the corpus's R5 compiler.

### Not in this skill

| Topic | Skill |
|---|---|
| Compile check, diagnostics, hover / definition | `4dlsp` |
| Form JSON, object properties, form / object method bindings and events | [4dform](../4dform/SKILL.md#route-table) |
| ORDA queries, entities, locking, `fromCollection` | `4dorda` |
| Rewriting `C_*` / deprecated `_o_` commands | `4dmodernise` |

## Route Table

| Task involves | Open |
|---|---|
| Looking up a command or class member | this file |
| Writing the source of a method or class file | [Writing a method or class file](#writing-a-method-or-class-file) |
| A runtime error by its code, a command name that 4D does not know, or a wrong result without an error | [Runtime errors and wrong names](references/runtime-errors.md) |
| File / Folder path types, platform paths, POSIX paths and 4D filesystem roots | [Paths, File and Folder](references/pitfalls.md#paths-file-and-folder) |
| Operator precedence, text comparison, literals and computed object-key assignments, Object guards for instance checks, inheritance boundaries, `Value type` / `Is number` guards, Null and process-scoped `var`, path conventions (HFS vs POSIX), `Formula` / `This`, `.call()`, `4D.HTTPRequest`, `4D.SystemWorker`, workers and `Signal.wait()` timeouts, stretched timers, mis-guessed command signatures, number formatting (`String` with a format or locale), Text member access (`Length` vs `.length`), `For each` loop-variable typing, `4D.File` / `4D.Folder` behaviour, `var` placement, tool4d's form-method blind spot, `QUERY BY SQL` / SQL server / 4D SQL dialect (tool4d has no SQL, TLS, quirks) | `references/pitfalls.md` |

For `File()` / `Folder()` path strings, choose the path type by **syntax**, not
by whether the path refers to a system location: platform-formatted paths
(such as `Get 4D folder` or `.platformPath`) require `fk platform path`;
POSIX paths and 4D filesystem paths such as `/DATA/...` use the default
`fk posix path`. See `references/pitfalls.md` for examples and boundaries.

## Writing a method or class file

* A method's `.4dm` file is only its body: no `Function name(...)` or `Method name(...)` line, and no `End function`.
* A method starts with one `#DECLARE` for all parameters and the result: `#DECLARE($price : Real; $name : Text) : Real`.
* A class file has no `#DECLARE`: parameters go in the `Function` line. A function ends where the next one starts, without `End function`.
* In a class, put `property` lines first, then one `Class constructor`.
* A computed property or attribute is `Function get size() : Integer`; a plain `Function size()` is a method.
* Declare every local, loop variables too: `var $total : Real:=0`. A function that returns a value declares its type, then uses `return`.
* Types are `Text`, `Real`, `Integer`, `Boolean`, `Date`, `Object`, `Collection`, `Variant`; there is no `String`, `Number`, `Array` or `Any`.
* A project or table class needs `cs.`: `cs.EmployeeSelection`, `cs.EmployeeEntity`, `cs.Basket.new()`.
* Close a block with its own words: `End if`, `End for`, `End for each`, `End while`, `End case`. No `Then`, no `{ }`.
* There is no `Else if` or `ElseIf`, even for two conditions: use `Case of`, with one `: (condition)` line per case, then `Else` and `End case`.
* Conditions: `If (($a=1) & ($b#2))`. Equal is `=`, different is `#`, then `&`, `|`, `Not($x)`; not `!=`, `<>`, `and`, `or`, `!`.
* Assign with `:=`; `$x = 2` only compares, without an error. Count with `$n+=1`; there is no `$n++` or `$n--`.
* Test the property itself for null: `If ($o.phone=Null)`. A `Text` or `Real` variable is never null, and there is no `isNull()`.
* Objects: start with `var $o : Object:={}`. A name held in a variable goes in brackets: `$o[$key]:=1`.
* Text functions are commands, not methods: `Split string($t; " ")`, `Uppercase($t)`, `Length($t)`, `Substring($t; 1; 1)` (the first character is 1).
* The current object is `This`, not `$this` or `self`: those compile in a class but do not refer to the object.
* Separate arguments with `;`, not `,`. No `;` at the end of a line. Continue a long line with `\`. Comments start with `//`.
* Collections: `var $c : Collection:=[]`, `$c.push($x)`, `$c.length`, first element `$c[0]`. Loops: `For each ($item; $c)`, `For ($i; 0; $c.length-1)`.

`Project/Sources/Methods/addTax.4dm`:

```4d
#DECLARE($amounts : Collection; $region : Text) : Real

var $amount; $rate : Real
var $total : Real:=0

Case of
	: ($region="EU")
		$rate:=0.2
	: ($region="JP")
		$rate:=0.1
	Else
		$rate:=0
End case

For each ($amount; $amounts)
	If (($amount>0) & ($region#"none"))
		$total+=($amount*(1+$rate))
	End if
End for each

return $total
```

`Project/Sources/Classes/Greeter.4dm`:

```4d
property name : Text

Class constructor($name : Text)
	This.name:=$name

Function greet($greeting : Text) : Text
	return $greeting+" "+This.name

Function get initial() : Text
	return Substring(This.name; 1; 1)
```

Both examples and the rejected forms were compiled, and the examples run, on tool4d
21 R4 (100224), 21 R5 (100227) and 21.3 LTS (100719).

## Why one skill, not two

An agent asking "how do I read a text file in 4D" does not know in advance
whether the answer is a classic command or an OOP class member. A skill
that forces that choice up front is unusable for exactly the queries that
matter most. The two corpora also genuinely **overlap**: 4D has a classic
command literally named `File` that constructs and returns a `4D.File`
object --

```
$ tools/4dlang/4d-language-classic query "File" --limit 10 --json | \
  python3 -c "import json,sys; [print(x['id'], x['score']) for x in json.load(sys.stdin) if x['id']=='File']"
File 34.727154
```

-- so "the classic answer" and "the OOP answer" for a file-handling question
are frequently two views of the same feature, not competitors. Query both.

## Tool location

Prefer `tools/4dlang/4d-language-classic` and `tools/4dlang/4d-language-oop`
over any system-installed copy. If either does not exist, provision it first
by reading `skills/4dtools/SKILL.md`.

```sh
test -x tools/4dlang/4d-language-classic
test -x tools/4dlang/4d-language-oop
```

On Windows, check for `tools\4dlang\4d-language-classic.exe` and
`tools\4dlang\4d-language-oop.exe`.

For an optional combined query, `tools/4dref/4dref search language "<query>"`
can use the same corpora when `4DREF_LANGUAGE_CLASSIC` and
`4DREF_LANGUAGE_OOP` point explicitly to the installed backend executables.
The corpora remain independently provisioned; 4dref does not bundle or
replace them. See [4dref provisioning](../4dtools/references/tool-provisioning.md#4dref).

Both tools share the same `query`/`serve` flags (`--limit N`, `--json`,
`--port`), so routing between them needs no special-casing beyond picking
which binary(ies) to invoke.

```sh
tools/4dlang/4d-language-classic query "how do I parse json" --limit 3 --json
tools/4dlang/4d-language-oop     query "sort an entity selection" --limit 3 --json
```

`4d-language-oop` additionally has four OOP-only subcommands with no
classic equivalent:

```
4d-language-oop class <class>                    [--json]
4d-language-oop member <Class.member>            [--json]
4d-language-oop members --class <class> [--kind function|property|constructor] [--json]
4d-language-oop returns <class>                  [--json]
```

A long-running task that will look up many things can instead start each as
an HTTP server once (`serve --port <port>`) and query over HTTP, avoiding
repeated process startup:

```
4d-language-classic serve --port 8080  # GET /lookup, /health
4d-language-oop     serve --port 8081  # GET /lookup, /class, /member, /members, /returns, /health
```

## The routing heuristic: query both, then compare by content

There is no reliable way to tell from the English question alone which
language subset answers it, and the two tools' scores are **not on a
shared scale** -- a higher number from one binary does not mean it beat the
other. Judge by whether the returned summary/example actually addresses the
query, not by comparing raw scores across tools.

**Worked example -- OOP answers, classic does not:**

```
$ tools/4dlang/4d-language-oop query "read a text file line by line" --limit 1
```
returns the `4D.FileHandle` class card (members include `.readLine`,
`.readText`, `.breakModeRead`) -- a direct hit. The same query against
classic:

```
$ tools/4dlang/4d-language-classic query "read a text file line by line" --limit 2
1. DOM Parse XML source ...
2. Load 4D View document ...
```
returns two commands about XML parsing and 4D View documents -- neither is
about reading a text file, and rephrasing the query (`"read line from
document"`, `"read text file"`) surfaces the same kind of irrelevant
results. Line-based text reading in 4D is done through
`4D.FileHandle.readLine`; the answer here is genuinely OOP-only.

**Worked example -- classic answers, OOP does not:**

```
$ tools/4dlang/4d-language-classic query "hash a password" --limit 2
1. Verify password hash ...  score=99.64
2. Generate password hash ...  score=95.60
```
Both are exact, high-confidence hits. The same query against OOP:

```
$ tools/4dlang/4d-language-oop query "hash a password" --limit 1 --json
```
returns the `4D.CryptoKey` class (RSA/EC key generation) at a much lower
score -- a plausible-looking but wrong answer: `4D.CryptoKey` signs and
encrypts, it does not hash passwords. Likewise `create a formula from text`
hits classic's `Formula from string` cleanly, while OOP's best match
(`EntitySelection.orderByFormula`, about sorting) is off-topic. **`hash a
password` and `create a formula from text` have no OOP equivalent** -- a
weak or off-topic OOP result for a classic-only capability is a correct
outcome, not a failed lookup. Do not force an OOP answer where none exists.

**Worked example -- both answer, and both are right:**

```
$ tools/4dlang/4d-language-classic query "get file size" --limit 1
1. Get document size ...  score=49.92
$ tools/4dlang/4d-language-oop query "get file size" --limit 1 --json
class FileHandle / member FileHandle.getSize   score=25.70
```
Both are genuine, correct answers to the same question, in different
language subsets. When this happens, the deciding factor is which language
subset the surrounding code is already written in -- not which tool scored
higher.

## The mixed-array result shape (read this before parsing `query` output)

OOP `query --json` returns class cards and members in one array: check
`resultType` before accessing fields. The top-level class-flooding cap is
not a limit on a class card's complete JSON `members` and recipe arrays;
text display may truncate. Classic query results contain commands. Cite
returned `docPage` URLs exactly, but note that they are version-less and
can differ from the installed snapshot. See [result details](references/lookup-result-details.md#the-mixed-array-result-shape-read-this-before-parsing-query-output).

### `docPage` is a citable permalink

See [documentation URLs](references/lookup-result-details.md#docpage-is-a-citable-permalink); do not invent missing URLs or anchors.

### Two different rules, often confused

See [result caps and complete class cards](references/lookup-result-details.md#two-different-rules-often-confused).

## Instantiation recipes (the highest-value field for code generation)

Read a class card's `howToObtain`, `instantiation.recipes[]` and
`constructibleByUserCode` before constructing an instance. A class may be
abstract, created by a callback, generated by ORDA or obtained from another
object rather than having `.new()`. See [the complete taxonomy and examples](references/lookup-result-details.md#instantiation-recipes-the-highest-value-field-for-code-generation).

## The placeholder substitution rule

In the pinned OOP corpus, `example.primary`, when present, is compiler-verified
only within the fixture `checkSyntax` scope above; unverified documentation
examples can appear in `alternates` instead. Installed releases may differ,
so inspect each example's verification metadata. When the primary example's
`source` is `"synthetic"` it carries a `placeholder_note` and its tokens (`$result1`,
`$options2`, `[SynthTable]`, `cs.SynthOOPHandler`, `SynthOOPCallback`, and
similar) **must be substituted** with the caller's own receiver, values,
and names before the example is usable code. Verified directly from a live
`member --json` call:

```json
"placeholder_note": "Tokens such as $result1/$blobScal2/$options3, [SynthTable], SynthRelated, cs.SynthOOPHandler and SynthOOPCallback in `raw` are auto-generated placeholder variable names, table/dataclass references and stub class names from the check project -- substitute your own receiver expression, variable names, and table/field/class references when adapting this example; do not copy them verbatim."
```

This is a repeat of a **real failure from the classic rollout**: agents
copied the placeholders verbatim into user code. Treat any `synthText`,
`$result`/`$read`/`$receiver`\<N\>, `[SynthTable]`, `SynthRelated`,
`cs.SynthOOPHandler`, or `SynthOOPCallback` token in an example's `raw`
field as a stand-in, never as a literal name to keep. The human-readable
CLI output prints the same warning inline before the code block -- read it
even when not using `--json`.

## Two corpus subtleties

A multi-variant property may accept all listed types; dynamic pseudo-members
are name patterns, not literal project member names. See [corpus subtleties](references/lookup-result-details.md#two-corpus-subtleties).

## Inherited member resolution and abstract classes

A subclass member query can resolve to its declaring class. Abstract base
classes can still be valid declared types even though instances must be
obtained through concrete subclasses. See [inheritance and abstract classes](references/lookup-result-details.md#inherited-member-resolution-and-abstract-classes).

## Workflow

1. Before writing an unfamiliar 4D command or OOP class member, query both
   `4d-language-classic` and `4d-language-oop` (see "The routing heuristic"
   above) rather than assuming which language subset answers the question.
2. Check `resultType` on every OOP result before reading further fields.
3. For a class you intend to instantiate, read `instantiation`/
   `howToObtain`/`constructibleByUserCode` before writing a constructor
   call.
4. Substitute every synthetic placeholder token before using an example as
   real code (see "The placeholder substitution rule").
5. Write the code, then validate it with the `4dlsp` skill -- a lookup
   result alone is not proof the code compiles.
6. 4dref's compatibility, introduced-version and deprecation queries are
   **UNKNOWN** when no authoritative records exist; do not infer support
   from missing records or its embedded schema snapshot.

## When the lookup tools have no answer

The two tools cover the language. For everything else -- form objects and
their properties (see `skills/4dform/references/docs-index.md` for page
slugs), settings, concepts, release notes -- or when a tool returns nothing:

* **Documentation search:** `https://developer.4d.com/docs/search?q=<terms>`
  and fetch the page; prefer the `docPage` permalink when a tool gave one.
* **Forum search** (troubleshooting, past experience):
  `https://discuss.4d.com/search?q=<terms>`. Results look like
  `https://discuss.4d.com/t/<topic-slug>/<topic_id>`; the topic id is what
  matters -- `https://discuss.4d.com/t/<topic_id>` is equivalent.

Treat forum answers as hints to verify (with `4dlsp` or the docs), not as
reference.

## Windows

Use `tools\4dlang\4d-language-classic.exe` and
`tools\4dlang\4d-language-oop.exe`.
