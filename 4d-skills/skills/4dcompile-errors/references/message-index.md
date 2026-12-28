# Compiler message index

Generated from `references/messages.json`. IDs are `<group>.<unit>`. Use `4dcompile-errors lookup --id <id>` for the repair procedure. Texts are the compiler's XLIFF templates; placeholders such as `^0` are filled in by 4D at runtime.

## Syntax error / unexpected token (general-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 519.1 | Syntax error |
| 519.14 | Backward Compatibility Syntax Error. This method was tokenized with a newer version of 4D. Please open method and retokenize (CTRL-Enter) if you believe line to be correct. |
| 519.15 | Object syntax is not valid. |
| 527.9 | Did not expect the operator ^0. |
| 560.1 | Syntax error |

## Required token missing (missing-token)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 520.1 | Variable expected |
| 520.2 | Closing curly bracket } expected |
| 520.3 | Semicolon ; expected  |
| 520.7 | Field expected |
| 520.8 | Variable expected |
| 520.9 | Opening curly bracket expected |
| 520.10 | Constant number expected |
| 526.1 | Opening parenthesis ( expected. |
| 526.2 | Closing parenthesis ) expected. |
| 526.3 | Too many closing character reference symbols. |
| 526.4 | Too many opening character reference symbols. |
| 526.5 | Too many closing curly brackets (}). |
| 526.6 | Too many opening curly brackets ({). |
| 527.2 | Number expected |
| 560.2 | Missing trailer |
| 560.7 | Missing parenthesis |

## Unbalanced block / loop keyword (block-structure)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 560.3 | if without end if |
| 560.4 | Malformed loop |
| 560.6 | case of without end case |
| 560.8 | Try without End try |

## Expression missing (missing-expression)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 560.5 | Missing expression |

## Declaration not at the start of the method (declaration-position)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 560.9 | {0} must be the first executable line of the method. |

## Loop control statement misplaced (loop-statement)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 519.21 | 'break' and 'continue' statements are allowed only within loops. |
| 550.23 | '{name1}' statement used outside a loop. |

## Class-only syntax outside a class (class-usage)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 519.18 | A class statement may only be used inside a class method. |

## Expression types are not compatible (expression-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 519.5 | Incompatible type |
| 527.4 | The types of the variables used in this expression are not compatible. |

## Operator not valid for this operand type (operator-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 514.1 | The type of the variable is not compatible with the operator. |
| 514.2 | Cannot negate this type of variable. |
| 514.3 | Cannot compare two variables of those types. |
| 514.4 | Cannot make an assignment with those types. |
| 514.5 | The argument of an IF statement must be a boolean. |
| 514.6 | The argument of a WHILE statement must be a boolean. |
| 514.7 | The argument of a CASE statement must be a boolean. |
| 514.8 | The argument of an UNTIL statement must be a boolean. |
| 514.9 | The argument of a FOR statement must be a numerical. |
| 550.20 | The type of the variable is not compatible with the operator. |

## Variable or array retyped (retyping)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 519.2 | Changing the type of the variable ^0 from type ^1 to type ^2 |
| 520.4 | Retyping the array ^0 from array of type ^1 to array of type ^2 |
| 520.14 | Retyping of the variable ^0 from type ^1 to type ^2 |
| 520.16 | Retyping the array ^0 from array of type ^1 to variable of type ^2 |
| 520.17 | Retyping the variable ^0 from type ^1 to an array of type ^2 |
| 520.18 | Retyping the result of the function ^0 from type ^1 to type ^2 |
| 550.6 | Redefinition of variable {name1} from {type1} to {type2}. |
| 550.11 | Type cannot be inferred, {name1} will be typed as a Variant. |

## Same name declared twice (redefinition)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 520.19 | Redefinition of variable ^0. |
| 550.9 | Redefinition of the parameter {name1}. |
| 550.10 | Redefinition of variable {name1}. |
| 550.22 | Duplicate identifier '{name1}'. |

## Variable or parameter not explicitly declared (missing-declaration)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 536.1 | The variable ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.2 | The parameter ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.5 | A protected or private variable has not been explicitly declared in the typing methods (Compiler...). |
| 536.6 | The variable ^0 has not been explicitly declared. |
| 536.7 | The parameter ^0 has not been explicitly declared. |
| 550.1 | The local variable {name1} is not declared. |

## Unknown or invalid type (unknown-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 520.11 | The type of ^0 is unknown |
| 520.13 | The type of ^0 is not valid |
| 527.14 | Type cannot be inferred |
| 550.4 | The class {name1} is unknown. |

## Invalid or duplicate constant (invalid-constant)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 518.11 | Constant ^0 redefined |
| 527.3 | Invalid constant type : ^0 |

## Field, table or subtable used where not allowed (field-use)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 527.10 | Did not expect a field. |
| 527.11 | Did not expect a table. |
| 527.12 | Did not expect a subtable. |
| 529.2 | Unknown table |
| 529.3 | Unknown field |
| 529.13 | Incorrect usage of a field |
| 529.14 | Did not expect a subtable |
| 530.12 | Did not expect a subtable |
| 534.1 | Did not expect a subtable. |
| 550.5 | The table {name1} is unknown. |

## Array misuse or dimension mismatch (array)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 520.6 | Changing the number of dimensions of an array |
| 520.15 | Declaring an array without dimensions |
| 524.3 | An array can not be a parameter. |
| 524.4 | An array must be a global variable. |
| 524.7 | The expected parameter was an array and not an element of an array. |
| 529.1 | The variable ^0 is not an array. |
| 529.5 | The array index is not a number. |
| 529.6 | The index of the generic parameter ${} is not a number. |
| 529.9 | Incorrect usage of string index |
| 534.6 | The number of dimensions of the array used in this expression is incorrect. |
| 534.8 | Cannot use a Blob in this command, the type array of Blob does not exist. |

## Pointer misuse (pointer)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 518.1 | Pointer in COPY ARRAY |
| 518.2 | Pointer in SELECTION TO ARRAY |
| 518.3 | Pointer in LIST TO ARRAY |
| 518.4 | Pointer in ARRAY TO LIST |
| 518.5 | Pointer in an array declaration |
| 518.6 | Pointer in ARRAY TO SELECTION |
| 518.10 | Pointer in DISTINCT VALUES |
| 527.8 | Trying to dereference a variable which is not of type Pointer. |
| 529.8 | Pointer to an incorrect expression |
| 529.12 | The result of the function is not a pointer. |

## Wrong command or method parameters (command-params)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 524.1 | This 4D command requires at least one parameter. |
| 524.2 | This 4D command does not require any parameters. |
| 524.8 | This function has been called as a procedure. |
| 527.13 | One of the parameters in COPY ARRAY is a variable. |
| 529.10 | This command does not expect a parameter. |
| 529.11 | ^0 cannot be passed as a parameter to that method. |
| 530.8 | This value cannot be passed as a parameter to this method or command. |
| 530.10 | Not enough parameters were passed to this plug-in command. |
| 530.11 | Too many parameters were passed to this plug-in command. |
| 533.4 | Missing parameter in the plug-in procedure call. |
| 534.3 | Too many parameters have been passed to this method. |
| 534.5 | Missing parameters. |
| 550.12 | The function {name1} received too many parameters. |
| 550.13 | The function {name1} has missing parameters. |
| 550.18 | {name1} received too many parameters. |
| 550.19 | {name1} has missing parameters. |

## Callee is not a command or method (call-not-found)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 519.16 | Invalid call. Not a function, command, member function, or method. |
| 519.17 | Trying to call the variable/field/parameter {0} like a function or method. |
| 524.5 | The variable ^0 is not a method. |
| 524.6 | The method ^0 is not a variable. |
| 529.4 | The method ^0 is unknown. |
| 530.4 | Unknown 4D command. |

## Caller and callee disagree about a parameter type (parameter-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 519.6 | Changing the type of the parameter ^0 from type ^1 to type ^2 |
| 527.5 | The type of the parameter ^0 is different in the calling and in the called method. |
| 527.7 | Generic parameter type conflict. It may already have been  declared in a Compiler_ method with a different type. |
| 527.15 | Conflict type of parameter ^0. It might already be declared in Compiler_ method. |
| 530.6 | Parameter type conflict. |
| 534.4 | The parameter $^0 could not be typed. |
| 534.7 | The variable ^0 could not be typed. |
| 550.15 | At least one parameter type does not match the prototype(s) of the function "{name1}". |
| 550.16 | The parameter {name1} should be declared in the prototype. |

## Function result type or usage conflict (function-result)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 519.19 | A class constructor have no result. |
| 527.6 | Function result type conflict |
| 530.1 | The result of the function is not compatible with the expression. |
| 530.7 | Function result type conflict. |
| 530.9 | The result of this function cannot be passed as a parameter to this method or command. |

## Implicit typing assumption (implicit-cast)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 533.1 | Assumes that the value is an alphanumeric expression. |
| 533.2 | Assumes that the string index is numeric. |
| 533.3 | Assumes that the array index is of type real. |

## Name collision between method, variable, form or namespace (name-collision)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 300.1 | *** General errors and warnings *** |
| 300.2 | The namespace {name} is not unique. |
| 519.8 | A method and a variable have the same name : ^0 |
| 519.9 | A plug-in command and a variable have the same name : ^0 |
| 519.10 | Two methods have the same name : ^0 |
| 519.11 | The name of the function ^0 is also the name of a variable in the form ^1. |

## Plug-in command or plug-in definition problem (plugin)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 519.13 | The plug-in command ^0 does not seem to be correctly defined. |
| 525.1 | Cannot find the plug-in command ^0. |
| 525.2 | The original file cannot be replaced. |
| 525.3 | Designer password: |
| 525.4 | Cannot find the plug-in ^0. |
| 525.5 | Cannot find the plug-in whose number is ^0. |
| 525.6 | The plug-in command ^0 is not in the MAC4DX folder. |
| 525.7 | The plug-in command ^0 is not in the WIN4DX folder. |
| 525.8 | Cannot find the plug-in command ^0. Do you want to localize another plug-in? |
| 525.9 | Cannot find the plug-in ^0. Do you want to localize the plug-in? |
| 525.10 | Cannot find the plug-in whose number is ^0. Do you want to localize the plug-in? |
| 530.2 | The plug-in command ^0 does not seem to be correctly defined. |

## Thread-safety restriction (thread-safe)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 529.19 | Cannot use interprocess variable '^0' from a method declared as thread-safe. |
| 529.20 | Cannot call this plugin's method from a method declared as thread-safe. |
| 529.21 | Cannot use SQL from a method declared as thread-safe. |
| 529.22 | Cannot call command '^0' from a method declared as thread-safe. |
| 529.23 | Cannot call non-thread-safe method '^0' from a method declared as thread-safe. |
| 529.24 | Cannot call non-thread-safe trigger on ^0 from a method declared as thread-safe. |
| 529.25 | Cannot use interprocess variable '^0' from SQL code inside method declared thread-safe. |
| 529.26 | Cannot call non-thread-safe method '^0' from SQL code inside method declared thread-safe. |
| 529.27 | Method '^0' must be thread-safe for this usage. |

## Component compilation / unicode / duplicate method (component)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 529.15 | The component '^1' must be compiled (method '^0') |
| 529.16 | The component '^1' and the host database must be in the same unicode mode (method '^0') |
| 529.17 | The method ‘^0’ overrides a method with the same name in component ‘^1’. |
| 529.18 | The method ‘^0’ from component ‘^1’ is also defined in component ‘^2’. |

## Form-related compiler diagnostic (form)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 518.9 | An automatic action button does not have a name in form ^0. |
| 519.12 | Retyping the variable ^0 in the form ^1 |
| 534.2 | The form ^0 is damaged. |

## Method, local variable or expression is too large/complex (method-size)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 519.7 | This method exceeds 32 K. |
| 528.1 | Total size of local variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.2 | Total size of process variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.3 | Method size exceeds 32 Kb. |
| 528.6 | Total size of interprocess variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 529.7 | Expression is too complex. |
| 530.5 | Method is too complex. |

## Internal compiler error or damaged method (internal)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 528.4 | Internal error #  |
| 528.5 | The method could not be compiled because it contains an error. |
| 528.7 | ^0:<Private Method #^1> |
| 530.3 | The original method is damaged. |

## Object syntax checker diagnostic (object-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 550.2 | The function or property {name1} does not exist on type {name2}. |
| 550.3 | A function or property {name1} is unexpected. |
| 550.7 | Syntax error in the parameters declaration. |
| 550.8 | Variable declaration must be in the first level. |
| 550.14 | Impossible to cast {type1} to {type2}. |
| 550.17 | The property {name1} is unexpected. |
| 550.21 | {name1} is not allowed. |
| 550.25 | Duplicate property '{name1}' in object literal. |
| 550.26 | Undeclared property '{name1}' used. |
| 550.27 | Keyword '{name1}()' expects a single expression. |
| 550.28 | Keyword '{name1}' can only be used within a method. |
| 550.29 | Multiple assignments not allowed in variable declaration. |
| 550.30 | Multiple expressions not allowed in variable declaration. |
| 550.31 | The member '{name1}' is not ecma compliant. |

## Deprecated syntax or command (deprecated)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 518.7 | Using the function Undefined is not advised. |
| 551.1 | The command '{name1}' is deprecated. |
| 551.2 | The typing directive '{name1}' is deprecated. Better use the 'var' keyword with corresponding type. |
| 551.3 | The parameter typing directive '{name1}' is deprecated. Better use the '#DECLARE' keyword. |
| 551.4 | The constant '{name1}' is deprecated. |

## Method is password-protected (protected-method)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 518.8 | This method is protected by a password. |

## String length or maximum length problem (string-length)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 520.5 | Changing the maximum length of a string |
| 527.1 | The length of a string cannot be greater than 255 characters. |

## DISTINCT VALUES selector/result type (selector)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 536.3 | DISTINCT VALUES can only be used on indexed Alphanumeric fields. |
| 536.4 | The destination array of DISTINCT VALUES must be of type String or Text. |

## Value out of range or not representable (invalid-value)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 534.9 | Bit number in bitwise operator must be between 0 and 31. |
| 534.10 | This real value doesn't fit as an integer. |

## Variable used across method/form scope (declaration-scope)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 520.12 | This variable is used in the method ^0 |

## Compiler build/environment or packaging error (build-environment)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message |
|---|---|
| 516.1 | Cannot open a temporary file. |
| 516.2 | The resources of 4D Compiler are damaged. |
| 516.3 | Memory overflow |
| 516.4 | Cannot write into the destination file. |
| 516.5 | Cannot open the destination file. |
| 516.6 | Cannot open the original database. |
| 516.7 | Cannot open the 4D Volume Desktop application. |
| 516.8 | The original database is damaged. |
| 516.9 | The list of the System Variables is damaged. |
| 516.10 | Cannot find the original database. |
| 516.11 | The project is not valid. |
| 516.12 | One of the forms is too large to be processed. |
| 516.13 | The destination database is already open from another application. |
| 516.14 | The error file must not be open. |
| 516.15 | The symbol table must not be open. |
| 516.16 | The typing file must not be open. |
| 516.17 | The name of one of the files is too long. 4D Compiler will truncate it. |
| 516.18 | 4D Compiler version 6 cannot compile 4th Dimension version 3 databases. |
| 516.19 | 4D Compiler cannot compile a 4D First database. |
| 516.20 | 4D Compiler version 6.8 cannot compile 4th Dimension version 6.7 or older databases. |
| 516.21 | One or several file(s) are missing or damaged. |
| 516.22 | Your database structure is invalid. A component must be damaged. |
| 516.23 | A component installed in your database is too old. |
| 516.24 | The version of 4D Compiler is too old to open a database component. |
| 516.25 | Cannot compile a non unicode database for 64-bit processors. |
| 538.1 | The database contains more than 32 Kb of process variables : ^0 bytes. |
| 538.2 | The database contains more than 32 Kb of interprocess variables : ^0 bytes. |
| 538.3 | One or more optional parameters are missing in the call to this command. |
| 538.4 | A plug-in command defined in the ^0 file is used, but not defined for one of the target processors. |
| 538.5 | A plug-in command defined in the Proc.ext file or in the structure is used for a compilation aimed at Windows. |
| 538.6 |  |
| 538.7 | No 4D Volume Desktop license number has been found. |
| 539.1 | 4D Volume Desktop to merge with |
| 539.2 | DISTRIB |
| 539.3 | The Database Executable Application must be in a folder. The ^0 folder will be used. |
| 539.4 | The folder for the merged database is not usable. |
| 540.1 | 4D Volume Desktop is damaged. |
| 540.2 |  |
| 540.3 | The error file and the source database have the same name. |
| 540.4 | The symbol file and the source database have the same name. |
| 540.5 | The typing file and the source database have the same name. |
| 541.1 | Use another copy of 4D Volume Desktop |
| 541.2 |  |
| 541.3 | Rename the error file in the project. |
| 541.4 | Rename the symbol file in the project. |
| 541.5 | Rename the typing file in the project. |
| 543.1 | ASINTPPC.DLL |
| 543.2 | ASIPORT.RSR |
| 544.1 | ASIFONT.FON |
| 544.2 | ASIFONT.MAP |
| 602.1 |  |
| 602.2 |  |
| 602.3 |  |
| 602.4 |  |
| 602.5 | Impossible to find 4D Volume Desktop |
| 602.6 | A problem occured while copying 4D Volume Desktop. |
| 602.7 | You cannot merge a database for Windows on MacOS. |
| 602.8 | You cannot merge a database for MacOS on Windows. |
| 602.9 | A problem occured while copying one of the files of 4D Volume Desktop. |
| 602.10 | Your version of 4D Volume Desktop is too old. |
| 603.1 |  |
| 603.2 |  |
| 603.3 |  |
| 603.4 |  |
| 603.5 | Select a 4D Volume Desktop application again. |
| 603.6 | Make sure that you have enough room on your hard disk. Also, make sure that your 4D Volume Desktop application is not damaged. |
| 603.7 |  |
| 603.8 |  |
| 603.9 | Please reinstall 4D Volume Desktop. |
| 603.10 | Please use a newer 4D Volume Desktop. |

