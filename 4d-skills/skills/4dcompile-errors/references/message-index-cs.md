# Compiler message index — cs

Generated from `references/messages.json`. IDs are `<group>.<unit>`. Use `4dcompile-errors lookup --id <id>` for the repair procedure. Texts are the compiler's XLIFF templates; placeholders such as `^0` are filled in by 4D at runtime.

## Syntax error / unexpected token (general-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 519.1 | Chyba syntaxe | Syntax error |
| 519.14 | Chyba syntaxe zpětné kompatibility. Tato metoda byla tokenizována novější verzí 4D. Otevřete prosím tuto metodu a  retokenizujte (CTRL-Enter) jestliže považujete řádek za správný. | Backward Compatibility Syntax Error. This method was tokenized with a newer version of 4D. Please open method and retokenize (CTRL-Enter) if you believe line to be correct. |
| 519.15 | Syntaxe objektu není platná. | Object syntax is not valid. |
| 527.9 | Nebyl očekáván operátor ^0. | Did not expect the operator ^0. |
| 560.1 | Chyba syntaxe | Syntax error |

## Required token missing (missing-token)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 520.1 | Očekávána proměnná | Variable expected |
| 520.2 | Očekávána uzavírací složená závorka } | Closing curly bracket } expected |
| 520.3 | Očekáván středník ;  | Semicolon ; expected  |
| 520.7 | Očekáváno pole | Field expected |
| 520.8 | Očekávána proměnná | Variable expected |
| 520.9 | Očekávána otevírací složená závorka | Opening curly bracket expected |
| 520.10 | Očekáváno konstantní číslo | Constant number expected |
| 526.1 | Očekávána otevírací závorka (. | Opening parenthesis ( expected. |
| 526.2 | Očekávána uzavírací závorka ). | Closing parenthesis ) expected. |
| 526.3 | Příliš mnoho symbolů uzavření. | Too many closing character reference symbols. |
| 526.4 | Příliš mnoho symbolů otevření. | Too many opening character reference symbols. |
| 526.5 | Příliš mnoho uzavíracích složených závorek (}). | Too many closing curly brackets (}). |
| 526.6 | Příliš mnoho otevíracích složených závorek ({). | Too many opening curly brackets ({). |
| 527.2 | Očekáváno číslo | Number expected |
| 560.2 | Chybějící trailer | Missing trailer |
| 560.7 | Chybějící závorka | Missing parenthesis |

## Unbalanced block / loop keyword (block-structure)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 560.3 | if bez end if | if without end if |
| 560.4 | Špatná smyčka | Malformed loop |
| 560.6 | case of bez end case | case of without end case |
| 560.8 | Try bez End try | Try without End try |

## Expression missing (missing-expression)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 560.5 | Chybějící výraz | Missing expression |

## Declaration not at the start of the method (declaration-position)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 560.9 | {0} musí být první spustitelný řádek metody. | {0} must be the first executable line of the method. |

## Loop control statement misplaced (loop-statement)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 519.21 | Příkazy 'break' a 'continue' jsou povoleny pouze ve smyčce. | 'break' and 'continue' statements are allowed only within loops. |
| 550.23 | Příkaz '{name1}' užit vně smyčky. | '{name1}' statement used outside a loop. |

## Class-only syntax outside a class (class-usage)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 519.18 | Příkaz třídy lze použít pouze uvnitř metody třídy. | A class statement may only be used inside a class method. |

## Expression types are not compatible (expression-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 519.5 | Nekompatibilní typ | Incompatible type |
| 527.4 | Typy proměnných používaných v tomto výrazu nejsou kompatibilní. | The types of the variables used in this expression are not compatible. |

## Operator not valid for this operand type (operator-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 514.1 | Typ proměnné není kompatibilní s použitým operátorem. | The type of the variable is not compatible with the operator. |
| 514.2 | Teto typ proměnné nelze negovat. | Cannot negate this type of variable. |
| 514.3 | Nelze porovnávat proměnné těchto typů. | Cannot compare two variables of those types. |
| 514.4 | Nelze přiřazovat tyto typy. | Cannot make an assignment with those types. |
| 514.5 | Argument výrazu v IF musí být boolean. | The argument of an IF statement must be a boolean. |
| 514.6 | Argument výrazu v WHILE musí být boolean. | The argument of a WHILE statement must be a boolean. |
| 514.7 | Argument výrazu v CASE musí být boolean. | The argument of a CASE statement must be a boolean. |
| 514.8 | Argument výrazu v UNTIL musí být boolean. | The argument of an UNTIL statement must be a boolean. |
| 514.9 | Argument výrazu v FOR musí být numerický. | The argument of a FOR statement must be a numerical. |
| 550.20 | Typ proměnné není kompatibilní s operátorem. | The type of the variable is not compatible with the operator. |

## Variable or array retyped (retyping)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 519.2 | Změna typu proměnné ^0 z typu ^1 na typ ^2 | Changing the type of the variable ^0 from type ^1 to type ^2 |
| 520.4 | Přetypování array ^0 z array typu ^1 na array typu ^2 | Retyping the array ^0 from array of type ^1 to array of type ^2 |
| 520.14 | Přetypování proměnné ^0 z typu ^1 na typ ^2 | Retyping of the variable ^0 from type ^1 to type ^2 |
| 520.16 | Přetypování array ^0 z array typu ^1 na proměnnou typu ^2 | Retyping the array ^0 from array of type ^1 to variable of type ^2 |
| 520.17 | Přetypování proměnné ^0 z typu ^1 na array typu ^2 | Retyping the variable ^0 from type ^1 to an array of type ^2 |
| 520.18 | Přetypování výsledku funkce ^0 z typu ^1 na typ ^2 | Retyping the result of the function ^0 from type ^1 to type ^2 |
| 550.6 | Předefinování proměnné {name1} z {type1} na {type2}. | Redefinition of variable {name1} from {type1} to {type2}. |
| 550.11 | Typ nelze odvodit, {name1} bude typována jako Variant. | Type cannot be inferred, {name1} will be typed as a Variant. |

## Same name declared twice (redefinition)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 520.19 | Předefinování proměnné ^0. | Redefinition of variable ^0. |
| 550.9 | Redefinice parametru {name1}. | Redefinition of the parameter {name1}. |
| 550.10 | Redefinice proměnné {name1}. | Redefinition of variable {name1}. |
| 550.22 | Duplicitní identifikátor '{name1}'. | Duplicate identifier '{name1}'. |

## Variable or parameter not explicitly declared (missing-declaration)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 536.1 | Proměnná ^0 nebyla explicitně typována v typovacích metodách (Compiler...). | The variable ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.2 | Parametr ^0 nebyl explicitně typován v typovacích metodách (Compiler...). | The parameter ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.5 | Chráněná nebo privátní proměnná nebyla explicitně typována v typovacích metodách (Compiler...). | A protected or private variable has not been explicitly declared in the typing methods (Compiler...). |
| 536.6 | Proměnná ^0 nebyla explicitně deklarována. | The variable ^0 has not been explicitly declared. |
| 536.7 | Parameter ^0 nebyl explicitně deklarován. | The parameter ^0 has not been explicitly declared. |
| 550.1 | Lokální proměnná {name1} není deklarována. | The local variable {name1} is not declared. |

## Unknown or invalid type (unknown-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 520.11 | Typ ^0 je neznámý | The type of ^0 is unknown |
| 520.13 | Typ ^0 není platný | The type of ^0 is not valid |
| 527.14 | Typ nelze odvodit | Type cannot be inferred |
| 550.4 | Třída {name1} je neznámá. | The class {name1} is unknown. |

## Invalid or duplicate constant (invalid-constant)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 518.11 | Konstanta ^0 byla předefinována | Constant ^0 redefined |
| 527.3 | Neplatný typ konstanty : ^0 | Invalid constant type : ^0 |

## Field, table or subtable used where not allowed (field-use)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 527.10 | Nebylo očekáváno pole. | Did not expect a field. |
| 527.11 | Nebyla očekávána tabulka. | Did not expect a table. |
| 527.12 | Nebyla očekávána podtabulka. | Did not expect a subtable. |
| 529.2 | Neznámá tabulka | Unknown table |
| 529.3 | Neznámé pole | Unknown field |
| 529.13 | Nesprávné použití pole | Incorrect usage of a field |
| 529.14 | Neočekávána podtabulka | Did not expect a subtable |
| 530.12 | Nebyla očekávána podtabulka | Did not expect a subtable |
| 534.1 | Neočekávána podtabulka. | Did not expect a subtable. |
| 550.5 | Tabulka {name1} je neznámá. | The table {name1} is unknown. |

## Array misuse or dimension mismatch (array)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 520.6 | Změna počtu dimenzí array | Changing the number of dimensions of an array |
| 520.15 | Deklarováno array bez dimenze | Declaring an array without dimensions |
| 524.3 | Array nemůže být parametr. | An array can not be a parameter. |
| 524.4 | Array musí být globální proměnná. | An array must be a global variable. |
| 524.7 | Očekávaný parametr je array a nikoliv prvek array. | The expected parameter was an array and not an element of an array. |
| 529.1 | Proměnná ^0 není array. | The variable ^0 is not an array. |
| 529.5 | Array index není číslo. | The array index is not a number. |
| 529.6 | Index generického parametru ${} není číslo. | The index of the generic parameter ${} is not a number. |
| 529.9 | Nesprávné užití indexu řetězce | Incorrect usage of string index |
| 534.6 | Počet dimenzí array užitých v tomto výrazu je nesprávný. | The number of dimensions of the array used in this expression is incorrect. |
| 534.8 | V tomto příkazu nelze použít Blob, typ Blob array neexistuje. | Cannot use a Blob in this command, the type array of Blob does not exist. |

## Pointer misuse (pointer)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 518.1 | Pointer v COPY ARRAY | Pointer in COPY ARRAY |
| 518.2 | Pointer v SELECTION TO ARRAY | Pointer in SELECTION TO ARRAY |
| 518.3 | Pointer v LIST TO ARRAY | Pointer in LIST TO ARRAY |
| 518.4 | Pointer v ARRAY TO LIST | Pointer in ARRAY TO LIST |
| 518.5 | Pointer v deklaraci array | Pointer in an array declaration |
| 518.6 | Pointer v ARRAY TO SELECTION | Pointer in ARRAY TO SELECTION |
| 518.10 | Pointer v DISTINCT VALUES | Pointer in DISTINCT VALUES |
| 527.8 | Pokus o dereferencování proměnné, která není typu pointer. | Trying to dereference a variable which is not of type Pointer. |
| 529.8 | Pointer na nesprávný výraz | Pointer to an incorrect expression |
| 529.12 | Výsledek funkce není pointer. | The result of the function is not a pointer. |

## Wrong command or method parameters (command-params)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 524.1 | Tento 4D příkaz vyžaduje alespoň jeden parametr. | This 4D command requires at least one parameter. |
| 524.2 | Tento 4D příkaz nevyžaduje žádný parametr. | This 4D command does not require any parameters. |
| 524.8 | Tato funkce byla volána jako metoda. | This function has been called as a procedure. |
| 527.13 | Jeden z parametrů COPY ARRAY je proměnná. | One of the parameters in COPY ARRAY is a variable. |
| 529.10 | Tento příkaz neočekává parametr. | This command does not expect a parameter. |
| 529.11 | ^0 nemůže být předán jako parametr této metody. | ^0 cannot be passed as a parameter to that method. |
| 530.8 | Tato hodnota nemůže být předána jako parametr do této metody nebo příkazu. | This value cannot be passed as a parameter to this method or command. |
| 530.10 | Byl předán nedostatečný počet parametrů do příkazu plug-in. | Not enough parameters were passed to this plug-in command. |
| 530.11 | Předáno příliš mnoho parametrů do příkazu plug-in. | Too many parameters were passed to this plug-in command. |
| 533.4 | Chybějící parametr ve volání procedury plug-in. | Missing parameter in the plug-in procedure call. |
| 534.3 | Příliš mnoho parametrů předávaných do této metody. | Too many parameters have been passed to this method. |
| 534.5 | Chybějící parametry. | Missing parameters. |
| 550.12 | Funkce {name1} přijala příliš mnoho parametrů. | The function {name1} received too many parameters. |
| 550.13 | Funkce {name1} má chybějící parametry. | The function {name1} has missing parameters. |
| 550.18 | {name1} obdržela příliš mnoho parametrů. | {name1} received too many parameters. |
| 550.19 | {name1} má chybějící parametry. | {name1} has missing parameters. |

## Callee is not a command or method (call-not-found)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 519.16 | Neplatné volání. Není to funkce, příkaz, funkce člena ani metoda. | Invalid call. Not a function, command, member function, or method. |
| 519.17 | Pokus o volání proměnné / pole / parametru {0} jako funkce nebo metody. | Trying to call the variable/field/parameter {0} like a function or method. |
| 524.5 | Proměnná ^0 není metoda. | The variable ^0 is not a method. |
| 524.6 | Metoda ^0 není proměnná. | The method ^0 is not a variable. |
| 529.4 | Metoda ^0 je neznámá. | The method ^0 is unknown. |
| 530.4 | Neznámý 4D příkaz. | Unknown 4D command. |

## Caller and callee disagree about a parameter type (parameter-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 519.6 | Změna typu parametru ^0 z typu ^1 na typ ^2 | Changing the type of the parameter ^0 from type ^1 to type ^2 |
| 527.5 | Typ parametru ^0 je odlišný ve volající a volané metodě. | The type of the parameter ^0 is different in the calling and in the called method. |
| 527.7 | Konflikt generických parametrů typu. může být již deklarován v Compiler_ method. | Generic parameter type conflict. It may already have been  declared in a Compiler_ method with a different type. |
| 527.15 | Konflikt typu parametru ^0. Může být již deklarován v metodě Compiler_ method. | Conflict type of parameter ^0. It might already be declared in Compiler_ method. |
| 530.6 | Konflikt typů parametrů. | Parameter type conflict. |
| 534.4 | Parametr $^0 nemůže být natypován. | The parameter $^0 could not be typed. |
| 534.7 | Proměnná ^0 nemůže být natypována. | The variable ^0 could not be typed. |
| 550.15 | Alespoň jeden typ parametru neodpovídá prototypu(ům) funkce "{name1}". | At least one parameter type does not match the prototype(s) of the function "{name1}". |
| 550.16 | Parametr {name1} by měl být deklarován v prototypu. | The parameter {name1} should be declared in the prototype. |

## Function result type or usage conflict (function-result)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 519.19 | Konstruktor třídy nemá žádný výsledek. | A class constructor have no result. |
| 527.6 | Konflikt typu výsledku funkce | Function result type conflict |
| 530.1 | Výsledek metody není kompatibilní s výrazem. | The result of the function is not compatible with the expression. |
| 530.7 | Konflikt typu výsledku funkce. | Function result type conflict. |
| 530.9 | Výsledek této funkce nemůže být předán jako parametr do této metody nebo příkazu. | The result of this function cannot be passed as a parameter to this method or command. |

## Implicit typing assumption (implicit-cast)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 533.1 | Předpokládá, že hodnota je alfanumerický výraz. | Assumes that the value is an alphanumeric expression. |
| 533.2 | Předpokládá, že index řetězce je číslo. | Assumes that the string index is numeric. |
| 533.3 | Předpokládá, že array index je typu real. | Assumes that the array index is of type real. |

## Name collision between method, variable, form or namespace (name-collision)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 300.1 | *** Obecné chyby a varování *** | *** General errors and warnings *** |
| 300.2 | Jmenný prostor {name} není jedinečný. | The namespace {name} is not unique. |
| 519.8 | Metoda a proměnná mají stejné názvy : ^0 | A method and a variable have the same name : ^0 |
| 519.9 | Příkaz z plug-in a proměnná mají stejné názvy : ^0 | A plug-in command and a variable have the same name : ^0 |
| 519.10 | Dvě metody stejného názvu : ^0 | Two methods have the same name : ^0 |
| 519.11 | Název funkce ^0 je rovněž název proměnné ve formuláři ^1. | The name of the function ^0 is also the name of a variable in the form ^1. |

## Plug-in command or plug-in definition problem (plugin)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 519.13 | Příkaz z plug-in ^0 se nezdá korektně definován. | The plug-in command ^0 does not seem to be correctly defined. |
| 525.1 | Nelze najít příkat plug-in ^0. | Cannot find the plug-in command ^0. |
| 525.2 | Původní soubor nelze nahradit. | The original file cannot be replaced. |
| 525.3 | Heslo návrháře: | Designer password: |
| 525.4 | Nelze nalézt plug-in ^0. | Cannot find the plug-in ^0. |
| 525.5 | Nelze najít plug-in jehož číslo je ^0. | Cannot find the plug-in whose number is ^0. |
| 525.6 | Příkaz plug-in ^0 není ve složce MAC4DX. | The plug-in command ^0 is not in the MAC4DX folder. |
| 525.7 | Příkaz plug-in ^0 není ve složce WIN4DX. | The plug-in command ^0 is not in the WIN4DX folder. |
| 525.8 | Nelze nalézt příkaz plug-in ^0. Chcete najít jiný plug-in? | Cannot find the plug-in command ^0. Do you want to localize another plug-in? |
| 525.9 | Nelze nalézt příkaz plug-in ^0.  Chcete najít jiný plug-in? | Cannot find the plug-in ^0. Do you want to localize the plug-in? |
| 525.10 | Nelze nalézt plug-in s číslem ^0.  Chcete najít jiný plug-in? | Cannot find the plug-in whose number is ^0. Do you want to localize the plug-in? |
| 530.2 | Příkaz plug-in ^0 nevypadá korektně definovaný. | The plug-in command ^0 does not seem to be correctly defined. |

## Thread-safety restriction (thread-safe)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 529.19 | Nelze užít meziprocesní proměnné '^0' v metodě definované jako thread-safe. | Cannot use interprocess variable '^0' from a method declared as thread-safe. |
| 529.20 | Nelze volat tuto metodu plugin z metody deklarované jako thread-safe. | Cannot call this plugin's method from a method declared as thread-safe. |
| 529.21 | Nelze užít SQL z metody deklarované jako thread-safe. | Cannot use SQL from a method declared as thread-safe. |
| 529.22 | Nelze volat příkaz '^0' z metody deklarované jako thread-safe. | Cannot call command '^0' from a method declared as thread-safe. |
| 529.23 | Nelze volat ne-thread-safe metodu '^0' z metody deklarované jako thread-safe. | Cannot call non-thread-safe method '^0' from a method declared as thread-safe. |
| 529.24 | Nelze volat ne-thread-safe trigger v ^0 z metody deklarované jako thread-safe. | Cannot call non-thread-safe trigger on ^0 from a method declared as thread-safe. |
| 529.25 | Nelze použít interprocesní proměnnou '^0' z kódu SQL uuvnitř metody definované jako thread-safe. | Cannot use interprocess variable '^0' from SQL code inside method declared thread-safe. |
| 529.26 | Nelze volat ne-thread-safe metodu '^0' z kódu SQL uvnitř metody deklarované jako thread-safe. | Cannot call non-thread-safe method '^0' from SQL code inside method declared thread-safe. |
| 529.27 | Metoda '^0' musí být pro toto použití thread-safe, bezpečná pro vlákna. | Method '^0' must be thread-safe for this usage. |

## Component compilation / unicode / duplicate method (component)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 529.15 | Komponenta '^1' musí být kompilována (metoda '^0') | The component '^1' must be compiled (method '^0') |
| 529.16 | Komponenta '^1' a hostitelská databáse musí být v tomtéž unicode módu (metoda '^0') | The component '^1' and the host database must be in the same unicode mode (method '^0') |
| 529.17 | Metoda ‘^0’ přepisuje metodu téhož názvu v komponentě ‘^1’. | The method ‘^0’ overrides a method with the same name in component ‘^1’. |
| 529.18 | Metoda ‘^0’ z komponenty ‘^1’ je rovněž definována v komponentě ‘^2’. | The method ‘^0’ from component ‘^1’ is also defined in component ‘^2’. |

## Form-related compiler diagnostic (form)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 518.9 | Tlačítko s automatickou akcí ve formuláři ^0 nemá název. | An automatic action button does not have a name in form ^0. |
| 519.12 | Přetypování proměnné ^0 ive formuláři ^1 | Retyping the variable ^0 in the form ^1 |
| 534.2 | Formulář ^0 je poškozen. | The form ^0 is damaged. |

## Method, local variable or expression is too large/complex (method-size)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 519.7 | TTato metoda přesahuje 32 K. | This method exceeds 32 K. |
| 528.1 | Celková velikost lokálních proměnných přesahuje 32 Kb, nyní je : ^0 bytů. | Total size of local variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.2 | Celková velikost proměnných procesu přesahuje 32 Kb, nyní je : ^0 bytů. | Total size of process variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.3 | Velikost metody přesahuje 32 Kb. | Method size exceeds 32 Kb. |
| 528.6 | Celková velikost meziprocesních proměnných přesahuje 32 Kb, nyní je : ^0 bytů. | Total size of interprocess variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 529.7 | Výraz je příliš složitý. | Expression is too complex. |
| 530.5 | Metoda je příliš složitá. | Method is too complex. |

## Internal compiler error or damaged method (internal)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 528.4 | Vnitřní chyba #  | Internal error #  |
| 528.5 | Metoda nemůže být kompilována protože obsahuje chybu. | The method could not be compiled because it contains an error. |
| 528.7 | ^0:<Privátní metoda #^1> | ^0:<Private Method #^1> |
| 530.3 | Původní metoda je poškozena. | The original method is damaged. |

## Object syntax checker diagnostic (object-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 550.2 | Funkce nebo vlastnost {name1} neexistuje v typu {name2}. | The function or property {name1} does not exist on type {name2}. |
| 550.3 | Funkce nebo vlastnost {name1} není očekávána. | A function or property {name1} is unexpected. |
| 550.7 | Chyba syntaxe v deklaraci parametrů. | Syntax error in the parameters declaration. |
| 550.8 | Deklarace proměnné musí být na první úrovni. | Variable declaration must be in the first level. |
| 550.14 | Nelze přenést {type1} na {type2}. | Impossible to cast {type1} to {type2}. |
| 550.17 | Vlastnost {name1} je neočekávaná. | The property {name1} is unexpected. |
| 550.21 | {name1} není povoleno. | {name1} is not allowed. |
| 550.25 | Duplicitní vlastnost '{name1}' v literálu objektu. | Duplicate property '{name1}' in object literal. |
| 550.26 | Užita nedeklarovaná vlastnost '{name1}'. | Undeclared property '{name1}' used. |
| 550.27 | Klíčové slovo '{name1}()' očekává jediný výraz. | Keyword '{name1}()' expects a single expression. |
| 550.28 | Klíčové slovo '{name1}' může být použito pouze uvnitř metody. | Keyword '{name1}' can only be used within a method. |
| 550.29 | Vícenásobné přiřazení není v deklaraci proměnné povoleno. | Multiple assignments not allowed in variable declaration. |
| 550.30 | Vícenásobný výraz není v deklaraci proměnné povolen. | Multiple expressions not allowed in variable declaration. |
| 550.31 | Člen '{name1}' není ecma kompatibilní. | The member '{name1}' is not ecma compliant. |

## Deprecated syntax or command (deprecated)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 518.7 | Použití funkce Undefined není doporučeno. | Using the function Undefined is not advised. |
| 551.1 | Příkaz '{name1}' je zastaralý. | The command '{name1}' is deprecated. |
| 551.2 | Typovací direktiva '{name1}' je zastaralá. Lepší je použít klíčové slovo 'var' s odpovídajícím typem. | The typing directive '{name1}' is deprecated. Better use the 'var' keyword with corresponding type. |
| 551.3 | Direktiva pro typování paramentů '{name1}' je zastaralá. Lepší je použít klíčové slovo '#DECLARE'. | The parameter typing directive '{name1}' is deprecated. Better use the '#DECLARE' keyword. |
| 551.4 | Konstanta '{name1}' je zastaralá. | The constant '{name1}' is deprecated. |

## Method is password-protected (protected-method)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 518.8 | Tato metoda je chráněna heslem. | This method is protected by a password. |

## String length or maximum length problem (string-length)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 520.5 | Změna maximální délky řetězce | Changing the maximum length of a string |
| 527.1 | Délka řetězce nemůže být větší než 255 znaků. | The length of a string cannot be greater than 255 characters. |

## DISTINCT VALUES selector/result type (selector)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 536.3 | DISTINCT VALUES může být použit pouze na indexovaná alfanumerická pole. | DISTINCT VALUES can only be used on indexed Alphanumeric fields. |
| 536.4 | Cílový array  DISTINCT VALUES musí být typu String nebo Text. | The destination array of DISTINCT VALUES must be of type String or Text. |

## Value out of range or not representable (invalid-value)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 534.9 | Číslo bitu v bitovém operátoru musí být mezi 0 a 31. | Bit number in bitwise operator must be between 0 and 31. |
| 534.10 | Tato reálná hodnota se nehodí jako celé číslo | This real value doesn't fit as an integer. |

## Variable used across method/form scope (declaration-scope)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 520.12 | Tato proměnná je použita v metodě ^0 | This variable is used in the method ^0 |

## Compiler build/environment or packaging error (build-environment)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (cs) | English source |
|---|---|---|
| 516.1 | Nelze otevřít dočasný soubor. | Cannot open a temporary file. |
| 516.2 | Zdroje 4D Compiler jsou poškozeny. | The resources of 4D Compiler are damaged. |
| 516.3 | MPřetečení paměti | Memory overflow |
| 516.4 | Nelze psát do cílového souboru. | Cannot write into the destination file. |
| 516.5 | Nelze otevřít cílový soubor. | Cannot open the destination file. |
| 516.6 | Nelze otevřít původní databázi. | Cannot open the original database. |
| 516.7 | Nelze otevřít aplikaci 4D Volume Desktop. | Cannot open the 4D Volume Desktop application. |
| 516.8 | Původní databáze je poškozena. | The original database is damaged. |
| 516.9 | Seznam systémových proměnných je poškozen. | The list of the System Variables is damaged. |
| 516.10 | Nelze najít původní databázi. | Cannot find the original database. |
| 516.11 | Projekt není platný. | The project is not valid. |
| 516.12 | Jeden z formulářů je příliš velký k zpracování. | One of the forms is too large to be processed. |
| 516.13 | Cílová databáze je již otevřena z jiné aplikace. | The destination database is already open from another application. |
| 516.14 | Soubor chyb nesmí být otevřen. | The error file must not be open. |
| 516.15 | Tabulka symbolů nesmí být otevřena. | The symbol table must not be open. |
| 516.16 | Soubor typů nesmí být otevřen. | The typing file must not be open. |
| 516.17 | Název jednoho souboru je příliš dlouhý. 4D Compiler jej zkrátí. | The name of one of the files is too long. 4D Compiler will truncate it. |
| 516.18 | 4D Compiler verze 6 nemůže kompilovat databáze 4th Dimension verze 3. | 4D Compiler version 6 cannot compile 4th Dimension version 3 databases. |
| 516.19 | 4D Compiler nemůže kompilovat databáze 4D First. | 4D Compiler cannot compile a 4D First database. |
| 516.20 | 4D Compiler verze 6.8  nemůže kompilovat databáze 4th Dimension verze 6.7 nebo starší. | 4D Compiler version 6.8 cannot compile 4th Dimension version 6.7 or older databases. |
| 516.21 | Jeden či několik souborů chybí nebo je poškozeno. | One or several file(s) are missing or damaged. |
| 516.22 | Váš soubor struktury je neplatný. Komponenta musí být poškozena. | Your database structure is invalid. A component must be damaged. |
| 516.23 | Komponenta instalovaná ve vaší databázi je příliš stará. | A component installed in your database is too old. |
| 516.24 | Verze 4D Compiler je příliš stará k otevření komponenty databáze. | The version of 4D Compiler is too old to open a database component. |
| 516.25 | Nelze kompilovat neunikódové databáze pro 64-bitové procesoory. | Cannot compile a non unicode database for 64-bit processors. |
| 538.1 | Databáze obsahuje více než 32 Kb proměnných procesu : ^0 bytů. | The database contains more than 32 Kb of process variables : ^0 bytes. |
| 538.2 | Databáze obsahuje více než 32 Kb meziprocesních proměnných : ^0 bytů. | The database contains more than 32 Kb of interprocess variables : ^0 bytes. |
| 538.3 | Jeden nebo více volitelných parametrů chybí ve volání tohoto příkazu. | One or more optional parameters are missing in the call to this command. |
| 538.4 | Příkaz plug-in definovány v souboru ^ 0 se používá, ale není definován pro jeden z cílových procesorů.. | A plug-in command defined in the ^0 file is used, but not defined for one of the target processors. |
| 538.5 | Příkaz plug-in definovány v Proc.ext souboru nebo ve struktuře je použit pro kompilaci zaměřenou pro Windows. | A plug-in command defined in the Proc.ext file or in the structure is used for a compilation aimed at Windows. |
| 538.6 |  *(English fallback)* |  |
| 538.7 | Nenalezena žádná licence 4D Volume Desktop. | No 4D Volume Desktop license number has been found. |
| 539.1 | 4D Volume Desktop k spojení | 4D Volume Desktop to merge with |
| 539.2 | DISTRIB *(English fallback)* | DISTRIB |
| 539.3 | Aplikace spustitelné databáze musí být ve složce. Složka ^0 bude použita. | The Database Executable Application must be in a folder. The ^0 folder will be used. |
| 539.4 | Složku pro spojenou databázi nelze použít. | The folder for the merged database is not usable. |
| 540.1 | 4D Volume Desktop je poškozen. | 4D Volume Desktop is damaged. |
| 540.2 |  *(English fallback)* |  |
| 540.3 | Soubor chyb a zdrojová databáze mají stejný název. | The error file and the source database have the same name. |
| 540.4 | Soubor symbolů a zdrojová databáze mají stejný název. | The symbol file and the source database have the same name. |
| 540.5 | Soubor typů a zdrojová databáze mají stejný název. | The typing file and the source database have the same name. |
| 541.1 | Užijte jinou kopii 4D Volume Desktop | Use another copy of 4D Volume Desktop |
| 541.2 |  *(English fallback)* |  |
| 541.3 | Přejmenujte soubor chyb v projektu. | Rename the error file in the project. |
| 541.4 | Přejmenujte soubor symbolů v projektu. | Rename the symbol file in the project. |
| 541.5 | Přejmenujte soubor typů v projektu. | Rename the typing file in the project. |
| 543.1 | ASINTPPC.DLL *(English fallback)* | ASINTPPC.DLL |
| 543.2 | ASIPORT.RSR *(English fallback)* | ASIPORT.RSR |
| 544.1 | ASIFONT.FON *(English fallback)* | ASIFONT.FON |
| 544.2 | ASIFONT.MAP *(English fallback)* | ASIFONT.MAP |
| 602.1 |  *(English fallback)* |  |
| 602.2 |  *(English fallback)* |  |
| 602.3 |  *(English fallback)* |  |
| 602.4 |  *(English fallback)* |  |
| 602.5 | Nelze najít 4D Volume Desktop | Impossible to find 4D Volume Desktop |
| 602.6 | Vyskytl se problém při kopírování 4D Volume Desktop. | A problem occured while copying 4D Volume Desktop. |
| 602.7 | Nemůžete spojit databázi pro Windows na MacOS. | You cannot merge a database for Windows on MacOS. |
| 602.8 | Nemůžete spojit databázi pro MacOS na Windows. | You cannot merge a database for MacOS on Windows. |
| 602.9 | Vyskytl se problém při kopírování jednoho ze souborů 4D Volume Desktop. | A problem occured while copying one of the files of 4D Volume Desktop. |
| 602.10 | Vaše verze 4D Volume Desktop je příliš stará. | Your version of 4D Volume Desktop is too old. |
| 603.1 |  *(English fallback)* |  |
| 603.2 |  *(English fallback)* |  |
| 603.3 |  *(English fallback)* |  |
| 603.4 |  *(English fallback)* |  |
| 603.5 | Vyberte opět 4D Volume Desktop aplikaci. | Select a 4D Volume Desktop application again. |
| 603.6 | Ujistěte se, že máte dostatel místa na pevném disku. Ujistěte se rovněž, že vaše 4D Volume Desktop aplikace není poškozena. | Make sure that you have enough room on your hard disk. Also, make sure that your 4D Volume Desktop application is not damaged. |
| 603.7 |  *(English fallback)* |  |
| 603.8 |  *(English fallback)* |  |
| 603.9 | Přeinstalujte prosím 4D Volume Desktop. | Please reinstall 4D Volume Desktop. |
| 603.10 | Použijte prosím novější 4D Volume Desktop. | Please use a newer 4D Volume Desktop. |

