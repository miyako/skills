# Runtime errors and wrong names: what to write instead

Look here when code compiles but stops with an error, or when the compiler does
not know a name. Every row was run with tool4d 21 R4 (100224) on macOS. Error
codes are the same in every language of 4D; the messages are not.

The router shows the matching row to local models together with the error, so
keep each "What to do" complete, general and under 300 characters.

## Runtime errors by code

| Code | Message | What to do |
|---|---|---|
| `-10719` | Shared Object needs a "Use" before altering a property | Put the change inside `Use (x)` ... `End use`, where `x` is the shared object that is changed: `Use (Storage)` to set `Storage.a`, `Use (Storage.a)` to change something inside `Storage.a`. In a shared class, declare the function that changes `This` as `shared Function`. |
| `-10721` | Not supported value type in a shared object or a shared collection | An ordinary object or collection cannot be stored in a shared one. Store a shared copy: `OB Copy($object; ck shared)` for an object, `$collection.copy(ck shared)` for a collection. `Use` alone does not solve this. |
| `-10763` | An object or null was expected for the 'This' parameter | The first parameter of `.call()` is `This`, the values come after it: `$formula.call(Null; $value)`. |
| `-10728` | A 4D Method name was expected | This function needs a formula, not a value: `$c.filter(Formula($1.value>1))`. |
| `-10729` | Unknown member method | This object or collection has no such function. Collections have `length` (no parentheses), `includes()`, `indexOf()`, `push()`, `query()`, `map()`, `sum()`, `join()`. For an object use commands: `OB Keys($o)`, `OB Values($o)`, `OB Is defined($o; "name")`. |
| `317` | A function was expected | The value before the dot has no function with this name. A class is not an object: call its functions on `cs.MyClass.new()`, or on `cs.MyClass.me` if it is a singleton. To add an item to a collection use `$c.push($item)`. |
| `-10716` | Object or Collection Expected | The value before the dot is Null, or a text or number, which have no functions. For text use commands: `Length($text)`, `Uppercase($text)`. For an object that may be Null, test `If ($o#Null)` first. |
| `-10701` | Undefined Object | The object variable is Null. Create it before setting a property: `$o:={}`. |
| `-10708` | Undefined collection | The collection variable is Null. Create it before adding an item: `$c:=[]`. |
| `-10713` | Index in collection is out of range | Collection indexes start at 0 and end at `$c.length-1`. Test the length first. |
| `-10508` | Project method not found | No command or project method has this name. Check the spelling, or use a command that exists. |
| `15` | This operation is not compatible with the two arguments | The two values have different types. Join a number to text with `String($number)`. In a formula for `map`, `filter` or `sum` the item is `$1.value`, not `$1`. |
| `8` | An Alphanumeric argument was expected | The parameter must be a text and is Null or another type. Test for Null first, or convert it with `String()`. |
| `53` | Indice out of range | Characters are numbered from 1 to `Length($text)`. Test the length before `$text[[$i]]`. |
| `59` | 4D was expecting a field or a variable or a parameter | This command works on a field or a variable, not on a value. For the largest or smallest of some values write `[$a; $b].max()` or `[$a; $b].min()`. |
| `314` | "For each" statement expects a collection or an object | An array cannot be used here. Use a collection, or `For ($i; 1; Size of array($array))`. |
| `550`, `551` | JSON malformed | The text is not valid JSON. If that may happen, catch it: `$o:=Try(JSON Parse($text))` gives Null instead of stopping. |
| `600`, `2` | File not found | Test `$file.exists` (no parentheses) before reading. |

## Names that do not exist

Commands and functions from other languages, and what 4D has instead.

| Name | Write instead |
|---|---|
| `Ceiling`, `Ceil`, `Round up` | `-Int(-$x)` rounds up, for example `-Int(-($a/$b))`. |
| `Floor` | `Int($x)` rounds down. For whole numbers `$a\$b` divides without a remainder. |
| `Truncate` | `Trunc($x; 0)`; `Int($x)` rounds down. |
| `Sqrt` | `Square root($x)`. |
| `Len`, `Size of text` | `Length($text)`. |
| `Substr`, `Mid` | `Substring($text; $first; $count)`; the first character is 1. |
| `Upper`, `ToUpper`, `Upper case` | `Uppercase($text)`. |
| `Lower`, `ToLower`, `Lower case` | `Lowercase($text)`. |
| `Contains`, `InStr`, `IndexOf` | `Position($part; $text)>0`; add `; *` to tell upper from lower case. |
| `Pad`, `PadLeft`, `Pad left`, `Left pad`, `Format` | `String($n; "00000")` fills a number with zeros. |
| `ToString`, `Str`, `CStr`, `To text` | `String($value)`. |
| `ToNumber`, `Val`, `CInt`, `ParseInt`, `To number` | `Num($text)`. |
| `IsNull`, `Is null` | `$x=Null`. |
| `IsEmpty`, `Is empty` | `$text=""`, `$c.length=0`, or `OB Is empty($o)`. |
| `Now` | `Current date`, `Current time`, or `Timestamp` for a UTC text. |
| `Keys`, `Object keys`, `OB Get keys` | `OB Keys($o)`. |
| `Split` | `Split string($text; ","; sk ignore empty strings+sk trim spaces)`. |
| `Join` | `$c.join(", ")`. |
| `Replace` | `Replace string($text; $old; $new)`; add `; *` to tell upper from lower case. |
| `ParseJSON`, `Parse JSON` | `JSON Parse($text)`. |
| `Maximum`, `Largest` | `[$a; $b].max()`. |
| `Minimum`, `Smallest` | `[$a; $b].min()`. |
| `.size()` | `.length`, without parentheses, for a collection. |
| `.contains()`, `.has()` | `.includes($value)`, or `.indexOf($value)>=0`. |
| `.append()`, `.add()` | `.push($item)` for a collection. |
| `.keys()` | `OB Keys($o)`. |
| `.values()` | `OB Values($o)`. |
| `.hasOwnProperty()`, `.hasProperty()` | `OB Is defined($o; "name")`. |
| `.isEmpty()` | `$c.length=0`, or `OB Is empty($o)`. |
| `.forEach()` | `For each ($item; $c)` ... `End for each`. |

## No error, but not the result you expect

| Code | What happens |
|---|---|
| `Add to date($d; $y; $m; $days)` | The order is years, months, days. `Add to date($d; 2; 0; 0)` adds two years. |
| `$i:=170/60` with an Integer variable | Rounded to 3, not cut to 2. Use `170\60`. |
| `Match regex("[0-9]"; $text)` | True only if the **whole** text matches. Add a start position to search in it: `Match regex("[0-9]"; $text; 1)`. |
| `Replace string("Ab ab"; "ab"; "x")` | `"x x"`: case is ignored. Add `*` as the last parameter for an exact match. `Position` works the same way. |
| `$c.reduce(Formula($1.accumulator+$1.value); 0)` | Returns 0. The formula must assign: `$1.accumulator:=$1.accumulator+$1.value`. |
| `$c.orderByMethod(Formula(...))` | The formula must assign `$1.result:=...`, true when `$1.value` comes before `$1.value2`. |
| `Day number($d)` | 1 is Sunday, 2 is Monday. |
| `$objectA=$objectB` | Does not compare the content. Use `New collection($a).equal([$b])`. |
| `1/0` | Gives no error here. Test the divisor. |
