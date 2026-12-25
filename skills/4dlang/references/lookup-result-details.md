# Lookup Result Details

## The mixed-array result shape (read this before parsing `query` output)

`4d-language-oop query` returns a **heterogeneous array**. Every element
carries a `resultType` discriminator of `"member"` or `"class"` -- **class
cards appear inline in `query` results**, not only via the `class`
subcommand. This happens whenever many members of one class would
otherwise flood the results (the class-flooding cap is 3 member rows per
class). A consumer that assumes every element is a member record will
mis-render or crash on the class rows. `4d-language-classic query` results
are homogeneous (always commands) -- this discriminator only applies to OOP.

A **class** result (`resultType: "class"`), e.g. from
`4d-language-oop query "order a collection"`:

```json
{
  "resultType": "class",
  "id": "Collection",
  "typeName": "Collection",
  "score": 26.460016,
  "cardReason": "many members of this class matched; showing the class card instead of flooding the results",
  "instantiation": { "recipes": [ /* 3 recipes: literal, New collection, New shared collection */ ] },
  "howToObtain": [ "$c:=[1; 2; 3]   [literal] -- Collection literal — the most idiomatic form.", "/* + 2 more: this is the COMPLETE array (3 total, one per instantiation.recipes[] entry) -- also uncapped, elided here only for doc brevity */" ],
  "constructibleByUserCode": true,
  "memberCounts": { "total": 47, "declared": 47, "inherited": 0, "oop_function": 46, "oop_property": 1, "oop_constructor": 0 },
  "members": [ { "id": "Collection.at", "memberName": ".at", "kind": "oop_function", "summary": "Returns the element at the specified position in the collection" } /* + 46 more: the COMPLETE membership, in alphabetical order */ ]
}
```

### `docPage` is a citable permalink

Member results, class cards and every example block carry a `docPage`
such as `https://developer.4d.com/docs/API/CollectionClass` or
`https://developer.4d.com/docs/commands/json-parse`. It is an official
documentation URL and is safe to cite to the user verbatim.

It is **version-less by design**. Do not "helpfully" rewrite it into a
versioned form like `.../docs/21-R3/API/CollectionClass`: those URLs stop
resolving once that release is superseded, so a pinned link is a link that
will break. `4D.Transporter` has no API page and carries no `docPage`;
absence is meaningful, so do not synthesise a URL from the class name.

Text mode prints it as a `docs:` line. **Both CLIs carry it**: classic
commands point at `https://developer.4d.com/docs/commands/<slug>` (and
`.../docs/ViewPro/commands/...`, `.../docs/WritePro/commands/...`), OOP
members and classes at `https://developer.4d.com/docs/API/<Class>Class`.

OOP **member** links carry the member's section anchor, so they land on the
member itself rather than the top of a page listing dozens of them:

```
Document.exists      https://developer.4d.com/docs/API/Document#exists
4D.IMAPNotifier.new  https://developer.4d.com/docs/API/IMAPNotifierClass#4dimapnotifiernew
```

Cite the URL exactly as given. The anchor is not always the bare member
name -- constructors use the fully-qualified form -- so do not reconstruct
it from the member name. Class cards and classic commands have no anchor,
which is correct: the page is already the right target.

### Two different rules, often confused

They are unrelated, and conflating them leads to wrong code:

1. **The class-flooding cap** limits **top-level rows in the result array**
   to at most 3 members per class, and is why a class card appears at all.
   It is a *ranking* rule.
2. **A class card's `members` array is complete and uncapped.** It lists
   every member of the class in alphabetical order -- not the members that
   matched the query, and not a top-3 subset. `"web server"` returns a
   `WebServer` card whose `members` holds all 41.

The same "always complete" rule applies to `howToObtain` and
`instantiation.recipes[]`: both list every recipe for obtaining an
instance, never a truncated subset -- confirmed across `Collection` (3),
`WebServer` (2), `Entity` (3), `DataStore` (2), and `File` (3), where
`howToObtain.length` always equals `instantiation.recipes.length`
exactly. There is no cap on either array; a card with many recipes shows
all of them.

So do not call `members --class X` to "get the rest" after reading a card
from `query --json`: you already have all of them. And do not conclude a
class has only the few members you see.

Note that **text mode truncates the card's member list for display**
("`... and N more -- run 4d-language-oop members --class X`") while
`--json` does not. Verify claims about the JSON shape against `--json`
output; the text rendering is a presentation of it, not a description of
it.

A **member** result (`resultType: "member"`), e.g. `Collection.multiSort`
from the same query:

```json
{
  "resultType": "member",
  "id": "Collection.multiSort",
  "kind": "oop_function",
  "classId": "Collection",
  "classTypeName": "Collection",
  "receiverKind": "instance",
  "score": 26.460016,
  "rawSyntax": [ "**.multiSort**() : Collection", "**.multiSort**( *colsToSort* : Collection ) : Collection", "**.multiSort**( *formula* : 4D.Function ; *colsToSort* : Collection ) : Collection" ],
  "overloads": [ /* full typed IR overload objects, one per rawSyntax line */ ],
  "example": { "available": true, "primary": { "source": "documentation", "provenance": "documentation example, compiler-verified", "compilerVerified": true, "raw": "..." } }
}
```

Check `resultType` before reading any other field. Do not assume a `query`
response is a flat array of members.

## Instantiation recipes (the highest-value field for code generation)

4D OOP classes are obtained in wildly different ways, and getting this
wrong is the single most common mistake an agent makes writing OOP code.
Every class card carries `instantiation.recipes[]` (raw), `howToObtain`
(rendered one-liners) and `constructibleByUserCode` (boolean). The taxonomy,
verified directly against the vendored IR (`data/vendor/4d-oop-ir.json` in
the `4d-language-oop` checkout):

1. **19 classes have a real `.new()` constructor** -- `Blob`, `CryptoKey`,
   `File`, `Folder`, `HTTPAgent`, `HTTPRequest`, `IMAPNotifier`,
   `IMAPTransporter`, `MailAttachment`, `Method`, `POP3Transporter`,
   `SMTPTransporter`, `SystemWorker`, `TCPConnection`, `TCPListener`,
   `UDPSocket`, `Vector`, `WebSocket`, `WebSocketServer`. E.g.
   `$key:=4D.CryptoKey.new(New object("type"; "RSA"; "size"; 2048))`.
2. **4 abstract base classes** -- `Document`, `Directory`, `Function`,
   `Transporter` -- are never instantiated directly; obtain a concrete
   subclass instead (see "Inherited member resolution and abstract
   classes" below).
3. **4 ORDA templates** -- `cs`, `cs.<DataClass>`, `cs.<DataClass>Entity`,
   `cs.<DataClass>Selection` -- are generated per-project; substitute the
   real dataclass name for `<DataClass>` (`$dataClass:=ds.Employee`).
4. **4 classes cannot be constructed by user code at all** --
   `IncomingMessage`, `TCPEvent`, `UDPEvent`, `WebSocketConnection`.
   Instances arrive only as callback arguments:
   ```
   $ tools/4dlang/4d-language-oop class 4D.IncomingMessage
   4D.IncomingMessage (class IncomingMessage)
   HOW TO OBTAIN AN INSTANCE:
     NOT CONSTRUCTIBLE BY USER CODE.
     Instances of this class are created by 4D and passed into a callback;
     no expression in user code constructs one. Declare the callback
     parameter at this type and use the instance 4D hands you.
     Function handle($request : 4D.IncomingMessage) : 4D.OutgoingMessage
   ```
   Declare a callback parameter at that type (`Function handle($request :
   4D.IncomingMessage) : 4D.OutgoingMessage`) -- do **not** write code that
   tries to construct one, e.g. `4D.IncomingMessage.new()` does not exist.
5. **The remaining 20 of 51 class records** (`4D`, `Class`, `Collection`,
   `DataClass`, `DataStore`, `Email`, `Entity`, `EntitySelection`,
   `FileHandle`, `Formula`, `OutgoingMessage`, `QuotaManagerClass`, `Session`, `Signal`,
   `WebForm`, `WebFormItem`, `WebServer`, `ZipArchive`, `ZipFile`,
   `ZipFolder`) are obtained via a classic command (`$c:=[1; 2; 3]`,
   `$file:=File(...)`) or another object's member
   (`$handle:=File(...).open("write")`).

Always read `howToObtain`/`instantiation` before writing a `New <Class>`-
style constructor call that may not exist for that class.

## Two corpus subtleties

**Multi-variant properties.** Ten properties declare more than one valid
type -- all alternatives are valid simultaneously, none is "the real one":
`Email.bcc`/`.cc`/`.from`/`.to`/`.replyTo`/`.sender` are each `Text |
Object | Collection`; `Document.original` is `4D.File | 4D.Folder`;
`SMTPTransporter.certificate` is `4D.File | Blob`;
`SystemWorker.response` is `Text | Blob`; `WebServer.characterSet` is
`Number | Text`. The CLI labels these `MULTI-VARIANT`:

```
$ tools/4dlang/4d-language-oop member Email.bcc
...
property type: MULTI-VARIANT -- all 3 alternatives are valid: Text | Object | Collection
```

Do not treat the first-listed type as canonical and discard the rest --
`accessorTypes` in JSON is always a list for these.

**Dynamic pseudo-members.** Seven members are name *patterns*, not fixed
names -- `4D.classClassName`, `4D.classStoreName`, `DataClass.attributeName`,
`DataStore.dataclassName`, `Entity.attributeName`,
`EntitySelection.attributeName`, `WebForm.componentName`. They carry no
declared source line, so `rawSyntax` is empty; the CLI falls back to a
`dynamicMember.namePattern` note instead:

```
$ tools/4dlang/4d-language-oop member 4D.classClassName
4D.classClassName (oop_property)
class: 4D (instance member)
summary: Each exposed 4D.Class class in the class store is available as a property of the class store.
DYNAMIC MEMBER: the name is a pattern, not a literal member name.
  pattern: <classClassName>
  names a user or built-in class inside a class store
property type: any
  access: read/write
```

`<classClassName>` is a placeholder for whatever class name actually
appears in the project's class store (e.g. `cs.Invoice`), not a literal
member to write.

## Inherited member resolution and abstract classes

Inherited members are modelled once, on the declaring class. `member
File.exists` resolves to `Document.exists` and reports `requestedAs` /
`inheritedFrom` -- ask for the subclass spelling you actually have, the tool
resolves it:

```
$ tools/4dlang/4d-language-oop member File.exists
Document.exists (oop_property)
class: Document (declared type 4D.Document, instance member)
inherited: File.exists resolves to Document.exists, declared on Document
summary: True if the file exists on disk
```

The four abstract classes (`Document`, `Directory`, `Function`,
`Transporter`) are real, **declarable** 4D types even though instances are
always obtained via a concrete subclass -- `var $x : 4D.Document` compiles
and `tool4d` accepts it:

```
$ tools/4dlang/4d-language-oop class 4D.Document
4D.Document (class Document)
flags: abstract
subclasses: File, ZipFile
HOW TO OBTAIN AN INSTANCE:
  NOT CONSTRUCTIBLE BY USER CODE.
  This is an abstract base class: it is never instantiated directly. Obtain
  an instance of one of its concrete subclasses instead.
note: Document is a real, class-store-resolvable 4D type: tool4d
  check-syntax accepts `var $x : 4D.Document` and rejects fabricated names
  such as `4D.DocumentX` ...
```

`isAbstract` describes **instantiation** guidance only; it says nothing
about whether the type may be named. Do not describe `4D.Document` (or the
other three abstract classes) as unnameable -- declare a variable at that
type when a value may legitimately be either subclass, and construct it via
one of the concrete subclasses (`File`/`ZipFile` for `Document`).
