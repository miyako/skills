## 4dlang
Look up correct 4D syntax before writing code, across both the classic 4D language and the 4D object (OOP) language, via 4d-language-classic and 4d-language-oop. The two corpora overlap (classic `File` vs OOP `4D.File`), so query both and compare rather than picking one language up front.
Essential facts (extracted):
- A method's `.4dm` file is only its body: no `Function name(...)` or `Method name(...)` line, and no `End function`.
- A method starts with one `#DECLARE` for all parameters and the result: `#DECLARE($price : Real; $name : Text) : Real`.
- A class file has no `#DECLARE`: parameters go in the `Function` line. A function ends where the next one starts, without `End function`.
- In a class, put `property` lines first, then one `Class constructor`.
- A computed property or attribute is `Function get size() : Integer`; a plain `Function size()` is a method.
- Declare every local, loop variables too: `var $total : Real:=0`. A function that returns a value declares its type, then uses `return`.
- Types are `Text`, `Real`, `Integer`, `Boolean`, `Date`, `Object`, `Collection`, `Variant`; there is no `String`, `Number`, `Array` or `Any`.
- A project or table class needs `cs.`: `cs.EmployeeSelection`, `cs.EmployeeEntity`, `cs.Basket.new()`.
- Close a block with its own words: `End if`, `End for`, `End for each`, `End while`, `End case`. No `Then`, no `{ }`.
- There is no `Else if` or `ElseIf`, even for two conditions: use `Case of`, with one `: (condition)` line per case, then `Else` and `End case`.
- Conditions: `If (($a=1) & ($b#2))`. Equal is `=`, different is `#`, then `&`, `|`, `Not($x)`; not `!=`, `<>`, `and`, `or`, `!`.
- Assign with `:=`; `$x = 2` only compares, without an error. Count with `$n+=1`; there is no `$n++` or `$n--`.
- Test the property itself for null: `If ($o.phone=Null)`. A `Text` or `Real` variable is never null, and there is no `isNull()`.
- Objects: start with `var $o : Object:={}`. A name held in a variable goes in brackets: `$o[$key]:=1`.
- Text functions are commands, not methods: `Split string($t; " ")`, `Uppercase($t)`, `Length($t)`, `Substring($t; 1; 1)` (the first character is 1).
- The current object is `This`, not `$this` or `self`: those compile in a class but do not refer to the object.
- Separate arguments with `;`, not `,`. No `;` at the end of a line. Continue a long line with `\`. Comments start with `//`.
- Collections: `var $c : Collection:=[]`, `$c.push($x)`, `$c.length`, first element `$c[0]`. Loops: `For each ($item; $c)`, `For ($i; 0; $c.length-1)`.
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
```4d
property name : Text

Class constructor($name : Text)
	This.name:=$name

Function greet($greeting : Text) : Text
	return $greeting+" "+This.name

Function get initial() : Text
	return Substring(This.name; 1; 1)
```
- No arithmetic precedence: Expressions are evaluated strictly left to right: `3+4*5` is `35`. Write `3+(4*5)`.
- A comparison mixed with arithmetic: Write `This.selected=($i-1)`: without parentheses the comparison runs first.
- Subscripts are parsed on their own: Brackets delimit the index: `$names[$i-1]` reads element `$i-1`.
- Silent layout errors from the same rule: Parenthesise each sub-expression: `$x+$w/2` is `($x+$w)/2`.
- `#=` for "not equal": Write `If ($n#$m)`: inequality is `#`, and `#=` is not an operator.
- `&&` / `||` have no precedence over each other: `$a || $b && $c` is `($a || $b) && $c`. Parenthesise every operand of a mixed condition.
- Negation: Use `Not($x)`.
- Text `=` is not exact: `"a"="A"` is True (case ignored), and `@` in the right operand is a wildcard (`"abcd"="ab@"` is True).
- Exact text comparison: Compare `Character code` of each character; test a literal `@` with `Character code(At sign)`.
- No implicit number-to-text conversion: `"count: "+$count` fails (*These operators cannot be use …
- `~=` is not a regex or "matches" operator: Use `Match regex("^/"; $path)`; `$path~=^/` raises *These operators cannot be used together* [50].
- Ternary in an inferred declaration: Declare the type when ternary branches are expressions: `var $label : Text:=...`.
Routes (extracted):
- Looking up a command or class member -> this file
- Writing the source of a method or class file -> Writing a method or class file …
More: read_section("4dlang", id). Sections: scope, route-table, writing-a-method-or-class-file, why-one-skill-not-two, tool-location, the-routing-heuristic-query-both-then-compare-by-content, the-mixed-array-result-shape-read-this-before-parsing-query-output, instantiation-recipes-the-highest-value-field-for-code-generation, the-placeholder-substitution-rule, two-corpus-subtleties, inherited-member-resolution-and-abstract-classes, workflow, when-the-lookup-tools-have-no-answer, windows. Reference files: references/lookup-result-details.md, references/pitfalls.md, references/runtime-errors.md
