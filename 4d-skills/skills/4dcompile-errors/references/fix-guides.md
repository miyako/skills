# Fix guides by diagnostic family

Each section is a repair guide for the messages mapped to that family. Verify the actual diagnostic and project context. The source-version message text and numeric IDs are in [message-index.md](message-index.md); machine lookup is `4dcompile-errors lookup`. Preserve local safety clarifications when regenerating this reference.

Use the real compiler for validation after every edit (see the `4dlsp` skill), and let the first error guide the fix before chasing cascades.

## Syntax error / unexpected token (`general-syntax`)

**Looks like**

- The compiler reports a bare Syntax error or Object syntax is not valid.
- The reported line looks harmless; often the real mistake is on the previous line.

**Repair**

1. Read the whole logical statement, not only the reported line. Use 4dcompile-errors context to see the statement with comments removed and string literals kept.
2. Balance parentheses, square brackets and braces, then check for a missing or extra semicolon between statements.
3. Check assignment versus comparison: := assigns, = compares, # means not equal (<> is not an operator).
4. Check string delimiters and comment markers. A quote opened inside a string must be escaped, and a // inside a string is data, not a comment.
5. If the line is a continuation, keep the continuation marker/operator intact and make sure the previous line did not already end the statement.
6. Fix the first parser error only, then recompile: later errors are frequently cascades.

**Precision guard:** Do not rewrite or reformat the whole method. Fix the smallest token range and preserve token suffixes such as :C10 and :K12:3.

**Trigger example**

```4d
MyMethod("a"
  "b")   // missing separator between arguments
```

**Corrected example**

```4d
MyMethod("a"; \
  "b")
```

## Required token missing (`missing-token`)

**Looks like**

- The message names the token the parser expected: ), }, ;, (, a variable, a field, a number or an expression.

**Repair**

1. Go to the exact position named by the compiler and inspect the token before and after it.
2. Insert only the token the message asks for; do not append it at the end of the file.
3. If the missing token is a closing parenthesis or brace, check whether an earlier call is already unbalanced instead of adding a second closer.
4. If the missing token is a semicolon, remember that semicolons separate arguments inside calls but statements are normally separated by line breaks (or backslash continuations).
5. Recompile and confirm the message moved or disappeared.

**Precision guard:** Never delete a block keyword to silence a missing-token error. Never add an empty argument; each argument is either required or has a documented default.

**Trigger example**

```4d
MyMethod("a"; "b"   // Closing parenthesis ) expected
```

**Corrected example**

```4d
MyMethod("a"; "b")
```

## Unbalanced block / loop keyword (`block-structure`)

**Looks like**

- if without end if, case of without end case, Try without End try, Malformed loop.
- break or continue appears outside a loop.

**Repair**

1. List the block openers and closers in the method: If/End if, While/End while, Repeat/Until, For/End for, For each/End for each, Case of/End case, Try/End try.
2. Add the missing closer or remove the extra opener; keep the block contents unchanged.
3. Remember that 4D block keywords are paired by nesting order, so close the innermost block first.
4. For break/continue, move the statement inside the intended loop or replace it with a value-based condition.

**Precision guard:** Do not convert a malformed loop by moving code out of it; preserve the control-flow intent and validate with a real compile.

**Trigger example**

```4d
If ($ok)
  DoWork()
// End if is missing
```

**Corrected example**

```4d
If ($ok)
  DoWork()
End if
```

## Expression missing (`missing-expression`)

**Looks like**

- The parser found an operator, assignment, parameter or condition with nothing usable after it.

**Repair**

1. Find the operator or delimiter immediately before the error position.
2. Supply the missing operand, or remove the dangling operator/delimiter if it was accidental.
3. For a call, give each required parameter an expression; use the real command signature from 4dlang rather than guessing.
4. Recompile and check that no later block became malformed.

**Precision guard:** Do not invent a placeholder such as 0 or "" just to make the parser happy; an empty expression usually means the intended value was lost.

**Trigger example**

```4d
var $total : Integer
$total :=
```

**Corrected example**

```4d
var $total : Integer
$total := 0
```

## Declaration not at the start of the method (`declaration-position`)

**Looks like**

- A declaration keyword must be the first executable line of the method.
- The usual keyword is #DECLARE; a var line may also be misplaced by an earlier edit.

**Repair**

1. Move #DECLARE directly after the method's //%attributes line and any leading comments, before every executable statement.
2. Keep exactly one #DECLARE per method; remove any duplicate C_* parameter declarations it replaces.
3. If the original ordering mixed declarations with executable code, move only the declarations and leave the executable lines in their original relative order.
4. Do not move the //%attributes line below the declaration.

**Precision guard:** Do not change the signature while moving it. A return declaration must be named: #DECLARE($a : Text) -> $result : Text.

**Trigger example**

```4d
$result:=0
#DECLARE($a : Text) -> $result : Text
```

**Corrected example**

```4d
#DECLARE($a : Text) -> $result : Text
$result:=0
```

## Loop control statement misplaced (`loop-statement`)

**Looks like**

- break or continue is reported outside a loop.
- The statement may look inside an If block but no enclosing loop exists.

**Repair**

1. Identify the innermost enclosing For, For each, While or Repeat block.
2. Move break/continue inside that loop, or replace it with a condition on the loop.
3. If the loop was lost during an edit, restore the opener with its matching End for/End while/Until.

**Precision guard:** Do not turn break into return unless the method's contract allows an early return; return changes the result and the caller's behaviour.

**Trigger example**

```4d
If ($skip)
  continue
End if
```

**Corrected example**

```4d
For each ($item; $items)
  If ($skip)
    continue
  End if
End for each
```

## Class-only syntax outside a class (`class-usage`)

**Looks like**

- A class statement appears in a project method or a method that is not a class method.
- A class constructor returns a result.

**Repair**

1. Move the statement to the class file that owns it (for example, the constructor into Class constructor inside the .4dm class).
2. Remove any return value from Class constructor; the constructor produces the instance itself.
3. An ordinary class method returns a value only when its declaration has an explicit -> $result : Type.

**Precision guard:** Do not convert a constructor into a factory method merely to keep the return statement. Change the call sites to the factory method only when that is the intended design.

**Trigger example**

```4d
// project method
Class constructor
  $0:=New object
```

**Corrected example**

```4d
// MyClass.4dm
Class constructor
  This.value:=0
```

## Expression types are not compatible (`expression-type`)

**Looks like**

- Types of variables used in an expression are not compatible.
- A comparison or operator receives operands of unrelated types.

**Repair**

1. Split the expression into its operands and confirm each operand's declared type.
2. Convert at the boundary with the documented conversion command (String, Num, Date, Time, etc.) or compare values of the same type.
3. For object/collection comparisons, compare identity or a property explicitly; do not compare unrelated object types.
4. If one operand is an untyped Variant, give it a concrete type or guard its runtime type before the operation.

**Precision guard:** A conversion changes semantics; make it explicit at the source of the value, not by retyping a shared variable that is also used elsewhere.

**Trigger example**

```4d
var $count : Integer
$text:="count: "+$count
```

**Corrected example**

```4d
var $count : Integer
$text:="count: "+String($count)
```

## Operator not valid for this operand type (`operator-type`)

**Looks like**

- The type of the variable is not compatible with the operator.
- Cannot negate, compare or assign values of these types.
- An If, While, Case, Until or For condition has the wrong type.

**Repair**

1. Identify the operator and the required operand type: If/While/Case/Until need Boolean, For needs numeric.
2. Rewrite the condition as a comparison that produces Boolean, for example If ($count#0) instead of If ($count).
3. For arithmetic or negation, make sure both operands are numeric; use Num() only when the text really represents a number.
4. For assignment, assign a value of the variable's declared type or declare a new variable with the correct type.
5. Recompile; if the message changes to a retyping warning, resolve that next instead of adding another conversion.

**Precision guard:** Do not silence a condition error with If (True) or an unrelated conversion. Keep the original truth test.

**Trigger example**

```4d
var $count : Integer
If ($count)
  DoWork()
End if
```

**Corrected example**

```4d
var $count : Integer
If ($count#0)
  DoWork()
End if
```

## Variable or array retyped (`retyping`)

**Looks like**

- Changing the type of the variable, parameter, array dimension or string length.
- Retyping the result of a function.
- Type cannot be inferred, variable will be a Variant.

**Repair**

1. Decide the authoritative type from the data and the method contract, then declare that type once.
2. If the value arrives in a different type, convert at that boundary and store the converted value in the correctly typed variable.
3. For arrays, keep the number of dimensions and either use a fresh variable or resize explicitly with the documented array command.
4. For a function result, align the declared return type with every return path (and with the assignment at the caller).
5. When a parameter is retyped, change the #DECLARE and every caller together; do not retype only the callee.

**Precision guard:** A retyping warning is a data-flow problem, not a formatting problem. Do not fix it by changing every variable to Variant; that removes compiler checking.

**Trigger example**

```4d
var $n : Integer
$n:="12"
```

**Corrected example**

```4d
var $n : Integer
$n:=Num("12")
```

## Same name declared twice (`redefinition`)

**Looks like**

- Redefinition of variable or parameter, duplicate identifier or duplicate object-literal property.
- The same name is declared in two branches or in both #DECLARE and var.

**Repair**

1. Find every declaration of the name in the method and in the class scope.
2. Keep one declaration, at the correct scope; merge the types only if both branches genuinely need the same variable and type.
3. A #DECLARE parameter or return variable is already declared. Remove the matching var line; do not rename the parameter unless its public name must change.
4. For an object literal, remove the repeated key or use a computed key if two values are truly needed.
5. Recompile and check all call sites if a public parameter name changed.

**Precision guard:** Do not rename one declaration and leave the other: 4D is case-insensitive for identifiers, so $total and $TOTAL are the same name.

**Trigger example**

```4d
var $x : Integer
var $x : Text
```

**Corrected example**

```4d
var $x : Text
```

## Variable or parameter not explicitly declared (`missing-declaration`)

**Looks like**

- The variable or parameter has not been explicitly declared.
- A protected/private variable is not declared in the typing methods (Compiler...).
- Compiled mode reports an undeclared local in a form or object method.

**Repair**

1. Declare every local variable with var at the start of the method; use #DECLARE for parameters and the return variable.
2. For a parameter, add it to the method's #DECLARE rather than adding a C_* line.
3. For a process/interprocess variable, declare it once in the approved compiler typing method; never declare the same variable in two methods.
4. Do not mix C_* declarations with #DECLARE in one method.
5. If a method is compiled without parameters, check its callers too: a missing argument can surface as an undeclared parameter.

**Precision guard:** Do not add a blanket C_* declaration list or change the variable to Variant. Declare the real type at the real scope.

**Trigger example**

```4d
$total:=$total+1   // $total is not declared
```

**Corrected example**

```4d
var $total : Integer
$total:=$total+1
```

## Unknown or invalid type (`unknown-type`)

**Looks like**

- The type of a variable is unknown or not valid.
- The class is unknown; the table is unknown; the type cannot be inferred.

**Repair**

1. Compare the type name with the 4D type names; use Integer, Real, Text, Boolean, Date, Time, Picture, Blob, Object, Collection, Variant or the declared class name.
2. In 21.x, Longint is not a valid modern declared type: use Integer (or Real) instead.
3. A class name must match a class in the project or an available component; check its namespace and constructor spelling with 4dlang.
4. For table and field names, check the .4DCatalog rather than guessing from old source.
5. When type inference fails, annotate the variable explicitly instead of leaving it as Variant.

**Precision guard:** Do not change a real data type to Variant to make an unknown type disappear. A Variant hides the mismatch and moves the failure to runtime.

**Trigger example**

```4d
var $x : Intger
var $s : Longint
```

**Corrected example**

```4d
var $x : Integer
var $s : Integer
```

## Invalid or duplicate constant (`invalid-constant`)

**Looks like**

- Invalid constant type or a constant is redefined.
- A deprecated constant is used.

**Repair**

1. Check the constant's documented type with 4dlang; a constant is a fixed, literal-like value, not a mutable object or collection.
2. Use a variable when the value must be created, edited or assigned later.
3. For a redefined name, keep one definition and rename the other consistently at all references.
4. Replace a deprecated constant with the current constant or value from 4dlang; do not keep the old spelling just because it still parses.

**Precision guard:** Do not replace a constant with a hard-coded literal across the project. Use the named current constant so intent stays visible.

**Trigger example**

```4d
Constant redefined: the same name is defined twice
```

**Corrected example**

```4d
Keep one definition and reference its name everywhere
```

## Field, table or subtable used where not allowed (`field-use`)

**Looks like**

- Did not expect a field, table or subtable.
- Unknown table or field; incorrect usage of a field.
- A command parameter receives a field or table reference that it cannot accept.

**Repair**

1. Verify the table and field names against the catalog and the record context; remember 4D field syntax is [Table]Field.
2. Check the command signature: many commands require a variable, array or expression, not a field reference.
3. Read the field into a correctly typed variable/array first, pass that to the command, then write it back if needed.
4. Remove old subtable syntax: subtables are not part of the modern data model.
5. For an untyped receiver, disambiguate with an explicit type or a local record variable instead of relying on context.

**Precision guard:** Do not rewrite a field reference into a pointer-based legacy expression that happens to parse. Preserve the record context and make the conversion explicit.

**Trigger example**

```4d
SomeCommand([Orders]Status)   // a command that requires an expression
```

**Corrected example**

```4d
var $status : Text
$status:=[Orders]Status
SomeCommand($status)
```

## Array misuse or dimension mismatch (`array`)

**Looks like**

- The variable is not an array; the array index is not numeric.
- Wrong number of dimensions; array used where an element is expected.
- Some legacy commands require a global (process) array.

**Repair**

1. Declare the variable as an array with the intended element type and number of dimensions.
2. Use a numeric index for array elements; use a variable when the index is computed.
3. Pass the array itself to commands that expect an array, and an element to commands that expect a scalar.
4. If a legacy command requires an array with external scope, move the declaration to the appropriate process/interprocess variable and check the command's current signature.
5. A Blob is not an array of Blob in 4D: pass it as a Blob or use the documented buffer command.

**Precision guard:** Do not add an extra dimension or index to silence the message. Dimension count changes data layout and must match every consumer.

**Trigger example**

```4d
var $items : Text
$items[1]:="a"
```

**Corrected example**

```4d
var $items : Text[10]
$items[1]:="a"
```

## Pointer misuse (`pointer`)

**Looks like**

- Trying to dereference a variable that is not a Pointer.
- A pointer appears in a command that does not accept pointers.
- Pointer to an incorrect expression; function result is not a pointer.

**Repair**

1. Check the variable's declared type. Only a value declared Pointer can use ->.
2. If the code wants the pointed-to value, pass the value directly instead of constructing a pointer.
3. If a pointer is genuinely needed, declare the target with the right type and use a pointer variable consistently.
4. For legacy array commands, use the modern value-based command or an array parameter permitted by the current signature.
5. For pointer-related type errors, make the dereferenced target type explicit so the compiler can verify the result.

**Precision guard:** Do not add -> to every variable or remove pointer declarations blindly. Pointer indirection changes the value being read or written.

**Trigger example**

```4d
var $p : Text
$v:=$p->
```

**Corrected example**

```4d
var $p : Pointer
// assign a valid pointer, then
$v:=$p->
```

## Wrong command or method parameters (`command-params`)

**Looks like**

- Required parameter missing, unexpected extra parameter, or a value cannot be passed to this method/command.
- A command does not accept a parameter; an implicit typing assumption is reported.
- Parameter count or parameter type conflicts with the documented signature.

**Repair**

1. Look up the command and its overload with 4dlang before editing; copy the argument order from the signature, not from memory.
2. Count the arguments actually passed (4dcompile-errors context splits top-level semicolons for you). Remember optional arguments are positional: to reach parameter 3 you must supply parameters 1 and 2.
3. Pass a value of the documented type; use a local variable when a parameter requires a variable.
4. If the only problem is an implicit typing assumption warning, declare the argument variable with the exact expected type.
5. For plug-in commands, confirm the plug-in is installed and the parameter count matches its prototype.

**Precision guard:** Do not add dummy parameters or wrap every argument in Variant. Remove the wrong argument, convert the right one, or use the command that actually has the needed signature.

**Trigger example**

```4d
ALERT()
ALERT("a"; "b")
```

**Corrected example**

```4d
ALERT("a")
```

## Callee is not a command or method (`call-not-found`)

**Looks like**

- Unknown method or 4D command; invalid call.
- A variable, field or parameter is being called as a function.
- Object syntax is not valid.

**Repair**

1. Search the project and components for the method name; confirm it is a project method, component method or 4D command via 4dlang.
2. Correct the spelling and argument count; 4D is case-insensitive for identifiers, so a different capitalisation is not a different method.
3. If the callee is meant to be a method, create it (or import the component) rather than leaving the call as a guessed name.
4. If the callee is a value, remove the call parentheses or index the collection/object member correctly.
5. Check token suffixes: a wrong :Cnnnn can resolve to a different real command. Compare with the project's existing tokens; never invent one.

**Precision guard:** Do not rename a method globally to match the call without checking the caller and callee are the same concept. A typo and a missing component look identical at the call site.

**Trigger example**

```4d
DateTime($x)   // not a 4D command
MyMethodt($x)  // typo
```

**Corrected example**

```4d
Timestamp        // for a UTC timestamp
MyMethod($x)     // after correcting the name
```

## Caller and callee disagree about a parameter type (`parameter-type`)

**Looks like**

- The type of parameter ^0 differs between calling and called method.
- A value cannot be passed to a method/command; a parameter type conflict or missing prototype type.
- A generic parameter has a conflicting declaration.

**Repair**

1. Identify the callee's authoritative contract: its #DECLARE, its class function declaration, or the Compiler_ typing method.
2. Inspect every call site for that method. Use the same logical value everywhere; if callers pass text but the callee declares Integer, decide which side represents the real contract.
3. If the callee contract is right, convert at the caller boundary (Num, String, etc.) or fix the caller's variable type. If the contract is wrong, change the callee declaration and every caller together.
4. For a compiler typing method conflict, keep one declaration and remove the duplicate; #DECLARE supersedes the old C_* prototype.
5. For generic parameters, make the generic declaration match the concrete type at the call.
6. Use 4dcompile-errors context to see multi-line calls and remove comments when counting arguments. Token suffixes on commands do not change their types.

**Precision guard:** Do not blanket-change one side to Variant or add a converted copy at only one call site. Choose the contract, then make the smallest complete change and recompile all callers.

**Trigger example**

```4d
// caller
Callee("text")
// callee
#DECLARE($in : Integer)
```

**Corrected example**

```4d
// caller, if Integer is the contract
Callee(10)
// callee
#DECLARE($in : Integer)
```

**Alternative correction**

```4d
// if Text is the contract, change the declaration and every caller:
#DECLARE($in : Text)
```

## Function result type or usage conflict (`function-result`)

**Looks like**

- Function result type conflict; result incompatible with the expression.
- A function result is not a pointer or cannot be used as a parameter.
- A class constructor has a result.

**Repair**

1. Read the callee's declared return type; make every return path produce that type.
2. If the caller stores the result in a different type, convert at the assignment or change the caller variable, matching the function's real contract.
3. If a command returns no value (a procedure), do not assign its result; call it without assignment.
4. For a pointer result, only use -> if the function is declared to return a Pointer.
5. If the result is used as an argument, match the parameter type at that position.

**Precision guard:** Do not add a Return value to a procedure or a result to Class constructor. Decide whether the API returns a value; if not, remove the assignment at all callers.

**Trigger example**

```4d
// callee: #DECLARE -> $out : Integer
var $s : Text
$s:=Callee()
```

**Corrected example**

```4d
var $n : Integer
$n:=Callee()
```

## Implicit typing assumption (`implicit-cast`)

**Looks like**

- Assumes the value is an alphanumeric expression.
- Assumes the string index is numeric or the array index is Real.

**Repair**

1. Declare the value with the type the surrounding operation actually expects.
2. If the value arrives as Variant, convert it explicitly once and use the converted local variable.
3. For an index, compute a numeric index variable rather than depending on automatic conversion.
4. Recompile and confirm the warning is gone; do not suppress it by adding a cast that changes the value.

**Precision guard:** An implicit cast may be accepted by the interpreter but is unsafe in compiled code. Fix the type at the declaration, not at every use.

**Trigger example**

```4d
var $index : Variant
$item:=$items[$index]
```

**Corrected example**

```4d
var $index : Integer
$item:=$items[$index]
```

## Name collision between method, variable, form or namespace (`name-collision`)

**Looks like**

- A method and a variable have the same name.
- Two methods have the same name; a function and a form variable share a name; a namespace is not unique.

**Repair**

1. Find all declarations and call sites of the shared name, including components and form objects.
2. Rename the variable or the method (not both) and update every reference with a compiler-verified search.
3. For two methods with the same name, check whether one is in a component or another namespace; resolve the duplicate at the source rather than choosing a call-time winner.
4. After renaming, recompile the whole project and check form method bindings.

**Precision guard:** Do not rename a public method in a large project just to avoid a local variable name. Rename the local variable, which has the smaller blast radius.

**Trigger example**

```4d
var $Calculate : Integer   // project method Calculate exists
```

**Corrected example**

```4d
var $calculated : Integer
```

## Plug-in command or plug-in definition problem (`plugin`)

**Looks like**

- The plug-in command cannot be found or does not seem to be correctly defined.
- The plug-in itself or its localized resource is missing.

**Repair**

1. Check that the plug-in is installed, for the correct platform/architecture and 4D version, before changing source code.
2. Confirm the command name and parameter count with 4dlang or the plug-in's own documentation.
3. If only one target architecture fails, rebuild the component for that target; do not delete the call.
4. If the plug-in is not required, replace the call with a supported 4D command rather than keeping a stale dependency.

**Precision guard:** Never remove a working plug-in call just because one build cannot resolve it. Fix the build/installation and keep the source contract.

**Trigger example**

```4d
SomePluginCommand()   // plug-in missing for this architecture
```

**Corrected example**

```4d
Install/provision the plug-in for that target, then recompile
```

## Thread-safety restriction (`thread-safe`)

**Looks like**

- An interprocess variable, SQL, plug-in or non-thread-safe command/method is used from a method declared thread-safe.

**Repair**

1. Read the method's //%attributes threadSafe flag and the specific offending call.
2. Prefer removing the thread-safe declaration if the body genuinely needs interprocess state, UI or SQL.
3. If the method must stay thread-safe, remove the shared/interprocess state, use process-local data and choose thread-safe commands only.
4. For a non-thread-safe helper, either pass data in and keep the helper non-thread-safe, or reimplement the needed operation with a thread-safe command.
5. Recompile and test under concurrent execution, not only a single-threaded check.

**Precision guard:** Do not flip the threadSafe attribute globally. That changes the execution contract and can introduce data races.

**Trigger example**

```4d
//%attributes = {"threadSafe":true}
<>cache:=New collection()
```

**Corrected example**

```4d
//%attributes = {"threadSafe":true}
var $cache : Collection
$cache:=New collection()
```

## Component compilation / unicode / duplicate method (`component`)

**Looks like**

- The component must be compiled; host and component use different unicode modes.
- A method overrides or duplicates another component method.

**Repair**

1. Compile the component with the matching 4D version; unicode mode must match the host.
2. If two components define the same method, remove one duplicate or rename the method in the component you own.
3. Verify the component is staged via the project's dependencies workflow before starting tool4d.
4. Recompile the host after changing the component.

**Precision guard:** Do not delete a conflicting method from a third-party component blindly. If you cannot change the component, resolve the call site or component selection.

**Trigger example**

```4d
A project and a component both define GetSettings
```

**Corrected example**

```4d
Keep one implementation and call the intended one explicitly
```

## Form-related compiler diagnostic (`form`)

**Looks like**

- The form is damaged; form variables/functions conflict; an automatic action button has no name.

**Repair**

1. Preserve the original and investigate the form in an isolated copy. If the editor proposes repair or save, review the resulting changes before applying any approved fix; use the 4dform skill for its JSON structure rather than hand-editing blindly.
2. Check the form's object names and the variable types exposed by its objects.
3. Rename the conflicting form variable or function and update the form method/object methods.
4. For an automatic action button, give the button a stable name and re-run the compiler.

**Precision guard:** Do not delete a form object merely to clear a compiler message. Preserve bindings and user-visible behaviour.

**Trigger example**

```4d
Automatic action button without a name
```

**Corrected example**

```4d
Name the button and keep its action binding
```

## Method, local variable or expression is too large/complex (`method-size`)

**Looks like**

- 32 Kb limit for methods, local/process/interprocess variables, or method size.
- Expression is too complex; method is too complex.

**Repair**

1. Split the method into small helpers with #DECLARE contracts; move related branches into called methods.
2. For a large expression, assign subexpressions to local variables so the parser sees a shorter expression.
3. Reduce the number/size of local variables or move per-process data out of the method.
4. Remove dead code and duplicate branches only after confirming they are unreachable.
5. Recompile and check that helpers are private/invisible as appropriate.

**Precision guard:** Do not replace a split with a single huge Collection/Object to bypass the limit; that preserves the complexity and removes type checking.

**Trigger example**

```4d
A 40 Kb method with one long deeply nested expression
```

**Corrected example**

```4d
Extract cohesive helpers and intermediate variables
```

## Internal compiler error or damaged method (`internal`)

**Looks like**

- Internal error #N; the method could not be compiled because it contains an error; the original method is damaged.

**Repair**

1. Fix any earlier ordinary syntax/type error first; internal error often follows a parser state that was already broken.
2. Re-save/re-tokenize the method in the 4D editor (open the method and retokenize) and recompile.
3. Check the exact tool4d/4D build; an obsolete build may report false internal errors on newer syntax.
4. If it persists, reduce to a minimal reproduction and compare with another build (use the 4dbugreport skill for a report).

**Precision guard:** Do not keep rewriting correct code around an internal error. Capture the message, build and minimal repro first.

**Trigger example**

```4d
Internal error #36 on a valid line after an earlier malformed block
```

**Corrected example**

```4d
Fix the earlier block/structure error, then retokenize and recompile
```

## Object syntax checker diagnostic (`object-syntax`)

**Looks like**

- Unknown class, unknown member/property, unexpected member, duplicate identifier/property, undeclared property, invalid cast or invalid member declaration.
- Keyword or declaration used in the wrong place.

**Repair**

1. Determine the receiver's declared type (for example var $x : 4D.File or $entity : cs.Customer); an untyped Object hides member errors, so type the receiver when possible.
2. Look up the member and its exact spelling/casing with 4dlang. Do not guess properties from memory.
3. For a method/property that does not exist, check whether it belongs to another class or whether the receiver is a different type at runtime.
4. Fix the declaration syntax first: #DECLARE parameters, a named return, and no duplicate declarations at a deeper level.
5. For an object literal, remove duplicate keys and use a computed key only when the key really varies.
6. After the declaration is valid, recompile and address any remaining member errors one at a time.

**Precision guard:** Do not change the receiver to Object/Variant to suppress member checking. That turns a compile-time error into a runtime failure.

**Trigger example**

```4d
var $file : 4D.File
$file.relativPath:="x"   // typo / unknown property
```

**Corrected example**

```4d
var $file : 4D.File
$file.relativePath:="x"
```

## Deprecated syntax or command (`deprecated`)

**Looks like**

- A command, typing directive, parameter directive or constant is deprecated.

**Repair**

1. Identify the replacement from the deprecation message and 4dlang, then migrate the call as a deliberate code change.
2. For typing directives, use var or #DECLARE per the 4dmodernise skill.
3. For a deprecated command, replace it with the documented current command and recompile; do not merely change its token suffix.
4. If migration changes behaviour, keep a test and compare before/after.

**Precision guard:** A deprecation warning does not mean the code is wrong today. Do not batch-migrate unrelated calls while fixing one compile error.

**Trigger example**

```4d
C_TEXT($name)   // deprecated typing directive
```

**Corrected example**

```4d
var $name : Text
```

## Method is password-protected (`protected-method`)

**Looks like**

- This method is protected by a password.

**Repair**

1. Ask the project owner for the Designer password or use an unprotected copy authorized for the task.
2. Once open, make the smallest fix and re-save; do not strip protection as a workaround.

**Precision guard:** Do not remove the password protection to make the compiler proceed; that is a project-security change.

## String length or maximum length problem (`string-length`)

**Looks like**

- The length of a string cannot exceed 255 characters; changing the maximum length of a string.

**Repair**

1. Decide whether the value should be Text (unlimited) or a fixed-length legacy string; use Text when the content can grow.
2. If the declared length is wrong, change it once at the declaration and update the data flow that produced the longer value.
3. Do not truncate user data merely to satisfy the compiler; check whether the source field or concatenation is producing too much.

**Precision guard:** Do not silently cut strings with Substring to make the message disappear; that changes stored data.

**Trigger example**

```4d
A C_STRING(10; ...) variable assigned a longer value
```

**Corrected example**

```4d
Use a Text variable, or raise the declared fixed length deliberately
```

## DISTINCT VALUES selector/result type (`selector`)

**Looks like**

- DISTINCT VALUES requires an indexed alphanumeric field.
- The destination array must be String or Text.

**Repair**

1. Use an indexed alphanumeric field for DISTINCT VALUES, or replace the call with a query/selection that returns the needed values.
2. Declare the destination as an array of String or Text.
3. Check that the field's index type still matches the query requirement.

**Precision guard:** Do not add an index just to satisfy the compiler without checking the data model; indexing is a schema change.

**Trigger example**

```4d
var $tags : Integer[10]
DISTINCT VALUES([Items]Tags; $tags)
```

**Corrected example**

```4d
var $tags : Text[10]
DISTINCT VALUES([Items]Tags; $tags)
```

## Value out of range or not representable (`invalid-value`)

**Looks like**

- Bit number in a bitwise operator must be between 0 and 31.
- This Real value does not fit as an Integer.

**Repair**

1. Check the value at the source; use the correct operator/type for the required range.
2. For a bitwise operation, pass a bit index in 0..31 (or use the documented 64-bit command).
3. For a Real-to-Integer conversion, round or truncate explicitly only if that is the intended numeric behaviour.
4. If the value is data-driven, guard the range before the conversion.

**Precision guard:** Do not widen the type blindly or mask the value; validate it first so the program semantics stay correct.

**Trigger example**

```4d
BitShift(1; -1)
```

**Corrected example**

```4d
Validate the shift count before BitShift
```

## Variable used across method/form scope (`declaration-scope`)

**Looks like**

- This variable is used in the method ^0; a form function name collides with a variable.

**Repair**

1. Identify the shared variable's owner and every method that reads or writes it.
2. If it is method-local, declare it locally; if it must be shared, declare it once as a process/interprocess variable in the approved place.
3. Do not declare the same shared variable separately in multiple methods; remove duplicates.
4. If a form variable is shadowing a function name, rename one and update bindings.

**Precision guard:** Do not convert a local variable to interprocess just to avoid declaring it. Shared mutable state is a behavioural change.

**Trigger example**

```4d
The same shared variable declared in two methods
```

**Corrected example**

```4d
One declaration in the compiler typing method; methods only use it
```

## Compiler build/environment or packaging error (`build-environment`)

**Looks like**

- Cannot open/write a file, database damaged, 4D Volume Desktop missing or too old, license/architecture failures.
- Source files are valid but compilation environment or packaging cannot proceed.

**Repair**

1. Read the companion remedy message (517/541/603) for the suggested action.
2. Check the actual paths and permissions of the project, error file, symbol table and typing file; close files held open by another process.
3. Verify the 4D version/build, 64-bit/unicode mode, target architecture and the 4D Volume Desktop version.
4. Discard only derived build outputs (error/symbol files) before retrying; keep source and version control intact.
5. If the project itself is damaged, compare with the last good commit and verify form/method files individually.

**Precision guard:** Do not delete project source to clear a build-environment error. Fix the output path, permissions or tool version instead.

**Trigger example**

```4d
Cannot write into the destination file
```

**Corrected example**

```4d
Close the file, fix permissions/disk space, and recompile
```

