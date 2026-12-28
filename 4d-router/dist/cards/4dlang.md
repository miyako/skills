## 4dlang
Look up correct 4D syntax before writing code, across both the classic 4D language and the 4D object (OOP) language, via 4d-language-classic and 4d-language-oop. The two corpora overlap (classic `File` vs OOP `4D.File`), so query both and compare rather than picking one language up front.
Essential facts (extracted):
- A method's `.4dm` file is only its body. Do not write a `Method name(...)` header or `End method`.
- Declare parameters and result first: `#DECLARE($price : Real) : Real`. A comment showing the signature declares nothing.
- A method or class `Function` that returns a value must declare the result type, then `return` it.
- Declare every local before use: `var $total : Real` or `var $total : Real:=0`.
- A class file is not wrapped in `Class ... End class`: write `property`, `Class constructor`, `Function` and `Function get` at the top level.
- Blocks close with words (`End if`, `End for`, `End for each`), never with `{` `}`.
- Collections are zero-based: `$c[0]`, `$c.length`. Loop with `For each ($item; $c)` or `For ($i; 0; $c.length-1)`.
- No arithmetic precedence: Expressions are evaluated strictly left to right: `3+4*5` is `35`. Write `3+(4*5)`.
- A comparison mixed with arithmetic: `This.selected=$i-1` is `(This.selected=$i)-1`: a Boolea …
- Subscripts are parsed on their own: `$names[$i-1]` reads element `$i-1`: the brackets delimi …
- Silent layout errors from the same rule: Where no type error results, the value is just wrong: `$ …
- `#=` for "not equal": Not an operator: inequality is `#` ([Operators](https:// …
- `&&` / `||` have no precedence over each other: `$a || $b && $c` is `($a || $b) && $c`. Parenthesise every operand of a mixed condition.
- Negation: Use `Not($x)`.
- Text `=` is not exact: `"a"="A"` is True (case ignored), and `@` in the right operand is a wildcard (`"abcd"="ab@"` is True).
- Exact text comparison: Compare `Character code` of each character; test a literal `@` with `Character code(At sign)`.
- No implicit number-to-text conversion: `"count: "+$count` fails (*These operators cannot be use …
- `~=` is not a regex or "matches" operator: Use `Match regex("^/"; $path)`; `$path~=^/` raises *These operators cannot be used together* [50].
- Ternary in an inferred declaration: `var $label:=$ok ? "Ready" : String($n)+" left"` was inferred as Variant (`check-syntax` 550.11).
Rules (extracted):
- Both are deterministic, offline lookup tools over a compiler-verified IR -- not language models. The same query always returns the same result on any machine. Neither substitutes for `validate`/`check-syntax` (see the `4dlsp` skill) -- always still compile-check the code you write.
- See [documentation URLs](references/lookup-result-details.md#docpage-is-a-citable-permalink); do not invent missing URLs or anchors.
- 6. 4dref's compatibility, introduced-version and deprecation queries are **UNKNOWN** when no authoritative records exist; do not infer support from missing records or its embedded schema snapshot.
Routes (extracted):
- Task involves -> Open
- Looking up a command or class member -> this file …
More: read_section("4dlang", id). Sections: scope, route-table, writing-a-method-or-class-file, why-one-skill-not-two, tool-location, the-routing-heuristic-query-both-then-compare-by-content, the-mixed-array-result-shape-read-this-before-parsing-query-output, instantiation-recipes-the-highest-value-field-for-code-generation, the-placeholder-substitution-rule, two-corpus-subtleties, inherited-member-resolution-and-abstract-classes, workflow, when-the-lookup-tools-have-no-answer, windows. Reference files: references/lookup-result-details.md, references/pitfalls.md
