# Compiler message index — de

Generated from `references/messages.json`. IDs are `<group>.<unit>`. Use `4dcompile-errors lookup --id <id>` for the repair procedure. Texts are the compiler's XLIFF templates; placeholders such as `^0` are filled in by 4D at runtime.

## Syntax error / unexpected token (general-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 519.1 | Syntaxfehler. | Syntax error |
| 519.14 | Abwärtskompatibilitäts-Syntaxfehler. Diese Methode wurde mit einer neueren Version von 4D signiert. Bitte öffnen Sie die Methode und aktualisieren Sie die Methode (CTRL-Enter), wenn Sie glauben, dass die Zeile korrekt ist. | Backward Compatibility Syntax Error. This method was tokenized with a newer version of 4D. Please open method and retokenize (CTRL-Enter) if you believe line to be correct. |
| 519.15 | Object syntax is not valid. | Object syntax is not valid. |
| 527.9 | Der Operator ^0 wurde hier nicht erwartet. | Did not expect the operator ^0. |
| 560.1 | Syntax Fehler | Syntax error |

## Required token missing (missing-token)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 520.1 | Eine Variable wurde erwartet. | Variable expected |
| 520.2 | Eine schließende geschweifte Klammer } wurde erwartet. | Closing curly bracket } expected |
| 520.3 | Ein Semikolon ; wurde erwartet.  | Semicolon ; expected  |
| 520.7 | Es wurde ein Feld erwartet. | Field expected |
| 520.8 | Es wurde eine Variable erwartet. | Variable expected |
| 520.9 | Eine linke geschweifte Klammer { wurde erwartet. | Opening curly bracket expected |
| 520.10 | Die konstante Zahl wurde erwartet. | Constant number expected |
| 526.1 | Klammer auf ( erwartet. | Opening parenthesis ( expected. |
| 526.2 | Klammer zu ) erwartet. | Closing parenthesis ) expected. |
| 526.3 | Zu viele rechte Klammern für den direkten Zeichenzugriff ]].  | Too many closing character reference symbols. |
| 526.4 | Zu viele linke Klammern für den direkten Zeichenzugriff [[.  | Too many opening character reference symbols. |
| 526.5 | Zu viele rechte geschweifte Klammern } | Too many closing curly brackets (}). |
| 526.6 | Zu viele linke geschweifte Klammern { | Too many opening curly brackets ({). |
| 527.2 | Es wurde eine Zahl erwartet | Number expected |
| 560.2 | Fehlender Trailer | Missing trailer |
| 560.7 | Fehlende Parameter | Missing parenthesis |

## Unbalanced block / loop keyword (block-structure)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 560.3 | if ohne end if | if without end if |
| 560.4 | Fehlerhafte Schleife | Malformed loop |
| 560.6 | case of ohne end case | case of without end case |
| 560.8 | Try ohne End try | Try without End try |

## Expression missing (missing-expression)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 560.5 | Fehlender Ausdruck | Missing expression |

## Declaration not at the start of the method (declaration-position)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 560.9 | {0} muss die erste ausführbare Zeile der Methode sein. | {0} must be the first executable line of the method. |

## Loop control statement misplaced (loop-statement)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 519.21 | Die Anweisungen ‚break' und ‚continue' dürfen nur innerhalb von Schleifen verwendet werden. | 'break' and 'continue' statements are allowed only within loops. |
| 550.23 | '{name1}'-Anweisung außerhalb einer Schleife verwendet. | '{name1}' statement used outside a loop. |

## Class-only syntax outside a class (class-usage)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 519.18 | Ein Klassen-Statement kann nur innerhalb einer Klassen-Methode verwendet werden. | A class statement may only be used inside a class method. |

## Expression types are not compatible (expression-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 519.5 | Inkompatibler Typ | Incompatible type |
| 527.4 | Die in diesem Ausdruck verwendeten Variablentypen sind nicht kompatibel. | The types of the variables used in this expression are not compatible. |

## Operator not valid for this operand type (operator-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 514.1 | Der Variablentyp ist mit dem Operator nicht kompatibel. | The type of the variable is not compatible with the operator. |
| 514.2 | Dieser Variablentyp kann nicht negiert werden. (Funktion NOT). | Cannot negate this type of variable. |
| 514.3 | Variablen von diesem Typ können nicht miteinander verglichen werden. | Cannot compare two variables of those types. |
| 514.4 | Diese Typen können nicht einander zugewiesen werden. | Cannot make an assignment with those types. |
| 514.5 | Das Argument einer IF Anweisung muß vom Typ Boolean sein. | The argument of an IF statement must be a boolean. |
| 514.6 | Das Argument einer WHILE Anweisung muß vom Typ Boolean sein. | The argument of a WHILE statement must be a boolean. |
| 514.7 | Das Argument einer CASE Anweisung muß vom Typ Boolean sein. | The argument of a CASE statement must be a boolean. |
| 514.8 | Das Argument einer UNTIL Anweisung muß vom Typ Boolean sein. | The argument of an UNTIL statement must be a boolean. |
| 514.9 | Das Argument einer FOR Anweisung muss vom Typ Numerisch sein. | The argument of a FOR statement must be a numerical. |
| 550.20 | Der Typ der Variablen ist nicht mit dem Operator kompatibel. | The type of the variable is not compatible with the operator. |

## Variable or array retyped (retyping)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 519.2 | Änderung des Typs der Variablen ^0 von Typ ^1 auf ^2. | Changing the type of the variable ^0 from type ^1 to type ^2 |
| 520.4 | RRetypisierung des Arrays ^0 vom Arraytyp ^1 auf  ^2. | Retyping the array ^0 from array of type ^1 to array of type ^2 |
| 520.14 | Retypisierung der Variablen ^0 vom Typ ^1 auf ^2. | Retyping of the variable ^0 from type ^1 to type ^2 |
| 520.16 | Retypisierung des Arrays ^0 von Array Typ ^1 auf Variable Typ ^2. | Retyping the array ^0 from array of type ^1 to variable of type ^2 |
| 520.17 | Retypisierung der Variablen ^0 von Typ ^1 auf Array von Typ ^2. | Retyping the variable ^0 from type ^1 to an array of type ^2 |
| 520.18 | Retypisierung des Ergebnisses der Funktion ^0 von Typ ^1 auf ^2. | Retyping the result of the function ^0 from type ^1 to type ^2 |
| 550.6 | Redefinition der Variablen {name1} von {type1} in {type2}. | Redefinition of variable {name1} from {type1} to {type2}. |
| 550.11 | Typ kann nicht abgeleitet werden, {name1} wird als Variante typisiert. | Type cannot be inferred, {name1} will be typed as a Variant. |

## Same name declared twice (redefinition)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 520.19 | Neudefinition der Variablen ^0. | Redefinition of variable ^0. |
| 550.9 | Neudefinition des Parameters {name1}. | Redefinition of the parameter {name1}. |
| 550.10 | Neudefinition der Variablen {name1}. | Redefinition of variable {name1}. |
| 550.22 | Doppelter Bezeichner '{name1}'. | Duplicate identifier '{name1}'. |

## Variable or parameter not explicitly declared (missing-declaration)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 536.1 | Die Variable ^0 wurde nicht explizit in den Compiler-Methoden (Compiler...) deklariert. | The variable ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.2 | Der Parameter ^0 wurde nicht explizit in den Compiler-Methoden (Compiler...) deklariert. | The parameter ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.5 | Eine Variable vom Typ Protected oder Private einer Komponente wurde nicht explizit in einer Typing-Methode (Compiler...) deklariert. | A protected or private variable has not been explicitly declared in the typing methods (Compiler...). |
| 536.6 | Die Variable ^0 wurde nicht explizit deklariert. | The variable ^0 has not been explicitly declared. |
| 536.7 | Der Parameter ^0 wurde nicht explizit deklariert. | The parameter ^0 has not been explicitly declared. |
| 550.1 | Die lokale Variable {name1} ist nicht deklariert. | The local variable {name1} is not declared. |

## Unknown or invalid type (unknown-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 520.11 | Der Typ von ^0 ist unbekannt. | The type of ^0 is unknown |
| 520.13 | Der Typ von ^0 ist ungültig. | The type of ^0 is not valid |
| 527.14 | Typ kann nicht abgeleitet werden | Type cannot be inferred |
| 550.4 | Die Klasse {name1} ist unbekannt. | The class {name1} is unknown. |

## Invalid or duplicate constant (invalid-constant)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 518.11 | Konstante ^0 doppelt definiert. | Constant ^0 redefined |
| 527.3 | Ungültiger Konstantentyp : ^0 | Invalid constant type : ^0 |

## Field, table or subtable used where not allowed (field-use)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 527.10 | Ein Feld wurde hier nicht erwartet. | Did not expect a field. |
| 527.11 | Eine Tabelle wurde nicht erwartet. | Did not expect a table. |
| 527.12 | Eine Untertabelle wurde nicht erwartet. | Did not expect a subtable. |
| 529.2 | Unbekannte Tabelle | Unknown table |
| 529.3 | Unbekanntes Feld | Unknown field |
| 529.13 | Fehlerhafte Verwendung eines Feldes. | Incorrect usage of a field |
| 529.14 | Eine Untertabelle wurde nicht erwartet. | Did not expect a subtable |
| 530.12 | Es wurde keine Untertabelle erwartet. | Did not expect a subtable |
| 534.1 | Es wurde keine Untertabelle erwartet. | Did not expect a subtable. |
| 550.5 | Die Tabelle {name1} ist unbekannt. | The table {name1} is unknown. |

## Array misuse or dimension mismatch (array)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 520.6 | Änderung der Anzahl Dimensionen eines Arrays. | Changing the number of dimensions of an array |
| 520.15 | Deklaration eines Arrays ohne Dimensionen. | Declaring an array without dimensions |
| 524.3 | Ein Array kann nicht als Parameter verwendet werden. | An array can not be a parameter. |
| 524.4 | Ein Array muß eine Prozessvariable sein. | An array must be a global variable. |
| 524.7 | Es wurde ein Array als Parameter erwartet und kein Element eines Arrays. | The expected parameter was an array and not an element of an array. |
| 529.1 | Die Variable ^0 ist kein Array. | The variable ^0 is not an array. |
| 529.5 | Das Index des Arrays ist keine Zahl. | The array index is not a number. |
| 529.6 | Das Index des generischen Parameters ${} ist keine Zahl. | The index of the generic parameter ${} is not a number. |
| 529.9 | Fehlerhafte Anwendung der Symbole für direkten Zeichenzugriff. | Incorrect usage of string index |
| 534.6 | Die in diesem Ausdruck verwendete Anzahl Dimensionen für das Array ist fehlerhaft. | The number of dimensions of the array used in this expression is incorrect. |
| 534.8 | Ein Blob ist in diesem Befehl nicht erlaubt, es gibt kein Array von Typ Blob. | Cannot use a Blob in this command, the type array of Blob does not exist. |

## Pointer misuse (pointer)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 518.1 | Zeiger in COPY ARRAY | Pointer in COPY ARRAY |
| 518.2 | Zeiger in SELECTION TO ARRAY | Pointer in SELECTION TO ARRAY |
| 518.3 | Zeiger in LIST TO ARRAY | Pointer in LIST TO ARRAY |
| 518.4 | Zeiger in ARRAY TO LIST | Pointer in ARRAY TO LIST |
| 518.5 | Zeiger in Array-Deklaration | Pointer in an array declaration |
| 518.6 | Zeiger in ARRAY TO SELECTION | Pointer in ARRAY TO SELECTION |
| 518.10 | Zeiger in DISTINCT VALUES | Pointer in DISTINCT VALUES |
| 527.8 | Versuch, eine Variable zu dereferenzieren, die nicht vom Typ Zeiger ist. | Trying to dereference a variable which is not of type Pointer. |
| 529.8 | Zeiger auf einen fehlerhaften Ausdruck. | Pointer to an incorrect expression |
| 529.12 | Das Ergebnis der Funktion ist kein Zeiger. | The result of the function is not a pointer. |

## Wrong command or method parameters (command-params)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 524.1 | Dieser 4D Befehl benötigt mindestens einen Parameter. | This 4D command requires at least one parameter. |
| 524.2 | Dieser 4D Befehl erwartet keine Parameter. | This 4D command does not require any parameters. |
| 524.8 | Diese Funktion wurde als Methode aufgerufen (Rückgabewert nicht ausgewertet). | This function has been called as a procedure. |
| 527.13 | Einer der Parameter in COPY ARRAY ist eine Variable. | One of the parameters in COPY ARRAY is a variable. |
| 529.10 | Dieser Befehl erwartet keinen Parameter. | This command does not expect a parameter. |
| 529.11 | ^0 kann dieser Methode nicht als Parameter übergeben werden. | ^0 cannot be passed as a parameter to that method. |
| 530.8 | Dieser Wert kann nicht als Parameter an diese Methode oder Befehl übergeben werden. | This value cannot be passed as a parameter to this method or command. |
| 530.10 | Es wurden diesem Plug-In Befehl zu wenige Parameter übergeben. | Not enough parameters were passed to this plug-in command. |
| 530.11 | Es wurden diesem Plug-In Befehl zu viele Parameter übergeben. | Too many parameters were passed to this plug-in command. |
| 533.4 | Es fehlt ein Parameter beim PlugIn-Befehl. | Missing parameter in the plug-in procedure call. |
| 534.3 | Es wurden der Methode zu viele Parameter übergeben. | Too many parameters have been passed to this method. |
| 534.5 | Es fehlen Parameter. | Missing parameters. |
| 550.12 | Die Funktion {Name1} hat zu viele Parameter erhalten. | The function {name1} received too many parameters. |
| 550.13 | Die Funktion {name1} hat fehlende Parameter. | The function {name1} has missing parameters. |
| 550.18 | {Name1} hat zu viele Parameter erhalten. | {name1} received too many parameters. |
| 550.19 | {Name1} hat fehlende Parameter. | {name1} has missing parameters. |

## Callee is not a command or method (call-not-found)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 519.16 | Ungültiger Anruf. Keine Funktion, Befehl, Memberfunktion oder Methode. | Invalid call. Not a function, command, member function, or method. |
| 519.17 | Versuche die Variable/Feld/Parameter {0} wie eine Funktion oder Methode aufzurufen. | Trying to call the variable/field/parameter {0} like a function or method. |
| 524.5 | Die Variable ^0 ist keine Methode. | The variable ^0 is not a method. |
| 524.6 | Die Methode ^0 ist keine Variable. | The method ^0 is not a variable. |
| 529.4 | Die Methode ^0 ist unbekannt. | The method ^0 is unknown. |
| 530.4 | Unbekannter 4D Befehl. | Unknown 4D command. |

## Caller and callee disagree about a parameter type (parameter-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 519.6 | Änderung des Typs des Parameters ^0 von Typ ^1 auf ^2. | Changing the type of the parameter ^0 from type ^1 to type ^2 |
| 527.5 | Der Typ ist des Parameters ^0 ist beim Aufruf und innerhalb der gerufenen Methode unterschiedlich. | The type of the parameter ^0 is different in the calling and in the called method. |
| 527.7 | Generischer Parametertyp-Konflikt. Er kann bereits in der Methode Compiler_ deklariert sein. | Generic parameter type conflict. It may already have been  declared in a Compiler_ method with a different type. |
| 527.15 | Konflikt beim Typ des Parameters ^0. Er kann bereits in der Methode Compiler_ deklariert sein. | Conflict type of parameter ^0. It might already be declared in Compiler_ method. |
| 530.6 | Konflikt beim Parametertyp. | Parameter type conflict. |
| 534.4 | Der Parameter $^0 konnte nicht typisiert werden. | The parameter $^0 could not be typed. |
| 534.7 | Die Variable ^0 konnte nicht typisiert werden. | The variable ^0 could not be typed. |
| 550.15 | Mindestens ein Parametertyp stimmt nicht mit dem/den Prototyp(en) der Funktion "{name1}" überein. | At least one parameter type does not match the prototype(s) of the function "{name1}". |
| 550.16 | Der Parameter {name1} sollte im Prototyp deklariert werden. | The parameter {name1} should be declared in the prototype. |

## Function result type or usage conflict (function-result)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 519.19 | Ein Klassen-Constructor kann kein Ergebnis haben. | A class constructor have no result. |
| 527.6 | Der Typ des Funktionsergebnisses ist nicht kompatibel. | Function result type conflict |
| 530.1 | Das Ergebnis der Funktion ist zu diesem Ausdruck nicht kompatibel. | The result of the function is not compatible with the expression. |
| 530.7 | Konflikt beim Typ des Funktionsergebnis. | Function result type conflict. |
| 530.9 | Das Funktionsergebnis kann nicht als Parameter an diese Methode oder Befehl übergeben werden. | The result of this function cannot be passed as a parameter to this method or command. |

## Implicit typing assumption (implicit-cast)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 533.1 | Nehme an, dass der Wert ein alphanumerischer Ausdruck ist. | Assumes that the value is an alphanumeric expression. |
| 533.2 | Nehme an, dass der Index auf die Zeichenkette numerisch ist. | Assumes that the string index is numeric. |
| 533.3 | Nehme an, dass der Index auf die Tabelle numerisch ist. | Assumes that the array index is of type real. |

## Name collision between method, variable, form or namespace (name-collision)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 300.1 | *** Allgemeine Fehler und Warnungen *** | *** General errors and warnings *** |
| 300.2 | Der Namespace {name} ist nicht eindeutig. | The namespace {name} is not unique. |
| 519.8 | Eine Methode und eine Variablen haben den gleichen Namen: ^0 | A method and a variable have the same name : ^0 |
| 519.9 | Ein Plug-In und eine Variable haben den gleichen Namen: ^0 | A plug-in command and a variable have the same name : ^0 |
| 519.10 | Zwei Methoden haben den gleichen Namen: ^0 | Two methods have the same name : ^0 |
| 519.11 | Der Name der Funktion ^0 wird bereits als Name für eine Variable im Formular ^1 verwendet. | The name of the function ^0 is also the name of a variable in the form ^1. |

## Plug-in command or plug-in definition problem (plugin)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 519.13 | Der PlugIn Befehl ^0 ist nicht korrekt definiert. | The plug-in command ^0 does not seem to be correctly defined. |
| 525.1 | Der Plug-In Befehl ^0 kann nicht gefunden werden. | Cannot find the plug-in command ^0. |
| 525.2 | Die Original-Datei kann nicht ersetzt werden. | The original file cannot be replaced. |
| 525.3 | Designer Kennwort: | Designer password: |
| 525.4 | Das Plug-In ^0 kann nicht gefunden werden. | Cannot find the plug-in ^0. |
| 525.5 | Das Plug-In ID ^0 kann nicht gefunden werden. | Cannot find the plug-in whose number is ^0. |
| 525.6 | Der Plug-In Befehl ^0 ist nicht im Mac4DX Ordner. | The plug-in command ^0 is not in the MAC4DX folder. |
| 525.7 | Der Plug-In Befehl ^0 ist nicht im Win4DX Ordner. | The plug-in command ^0 is not in the WIN4DX folder. |
| 525.8 | Der Plug-In Befehl ^0 kann nicht gefunden werden. Wollen Sie ein anderes Plug-In auswählen? | Cannot find the plug-in command ^0. Do you want to localize another plug-in? |
| 525.9 | Das Plug-In ^0 kann nicht gefunden werden. Wollen Sie ein anderes Plug-In auswählen? | Cannot find the plug-in ^0. Do you want to localize the plug-in? |
| 525.10 | Das Plug-In ID ^0 kann nicht gefunden werden. Wollen Sie ein anderes Plug-In auswählen? | Cannot find the plug-in whose number is ^0. Do you want to localize the plug-in? |
| 530.2 | Der Plug-In Befehl ^0 scheint nicht richtig definiert zu sein. | The plug-in command ^0 does not seem to be correctly defined. |

## Thread-safety restriction (thread-safe)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 529.19 | Die Verwendung der Interprozess-Variablen '^0' in einer als Thread-Safe deklarierten Methode ist nicht möglich. | Cannot use interprocess variable '^0' from a method declared as thread-safe. |
| 529.20 | Der Aufruf dieser Plug-In Methode in einer als Thread-Safe deklarierten Methode ist nicht möglich. | Cannot call this plugin's method from a method declared as thread-safe. |
| 529.21 | Die Verwendung von SQL in der als Thread-Safe deklarierten Methode '^0' ist nicht möglich. | Cannot use SQL from a method declared as thread-safe. |
| 529.22 | Die Verwendung eines Nicht-Thread-Safe Befehls in einer als Thread-Safe deklarierten Methode ist nicht möglich. | Cannot call command '^0' from a method declared as thread-safe. |
| 529.23 | Die Verwendung der Nicht-Thread-Safe Methode '^0' in einer als Thread-Safe deklarierten Methode ist nicht möglich. | Cannot call non-thread-safe method '^0' from a method declared as thread-safe. |
| 529.24 | Der Aufruf eines Nicht-Thread-Safe Trigger für ^0 von einer als Thread-Safe deklarierten Methode ist nicht möglich. | Cannot call non-thread-safe trigger on ^0 from a method declared as thread-safe. |
| 529.25 | Die Interprozessvariable '^0' aus dem SQL-Code kann nicht innerhalb der als thread-safe deklarierten Methode verwendet werden. | Cannot use interprocess variable '^0' from SQL code inside method declared thread-safe. |
| 529.26 | Die nicht-threadsichere Methode '^0' kann nicht aus dem SQL-Code innerhalb der als thread-safe deklarierten Methode aufgerufen werden. | Cannot call non-thread-safe method '^0' from SQL code inside method declared thread-safe. |
| 529.27 | Methode '^0' muss für diese Anwendung threadsicher sein. | Method '^0' must be thread-safe for this usage. |

## Component compilation / unicode / duplicate method (component)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 529.15 | Die Methode  '^0' gehört zu Komponente '^1', diese muß kompiliert werden. | The component '^1' must be compiled (method '^0') |
| 529.16 | Die Komponente '^1' und die Host Anwendung müssen im gleichen Unicode Modus laufen (Methode '^0') | The component '^1' and the host database must be in the same unicode mode (method '^0') |
| 529.17 | Die Methode ‘^0’ überschreibt eine Methode mit gleichem Namen in Komponente ‘^1’. | The method ‘^0’ overrides a method with the same name in component ‘^1’. |
| 529.18 | Die Methode ‘^0’ von Komponente ‘^1’ wird auch von Komponente ‘^2’ definiert. | The method ‘^0’ from component ‘^1’ is also defined in component ‘^2’. |

## Form-related compiler diagnostic (form)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 518.9 | Eine Schaltfläche mit automatischer Aktion in Formular ^0 hat keinen Namen. | An automatic action button does not have a name in form ^0. |
| 519.12 | Retypisierung der Variablen ^0 im Formular ^1. | Retyping the variable ^0 in the form ^1 |
| 534.2 | Das Formular ^0 ist beschädigt. | The form ^0 is damaged. |

## Method, local variable or expression is too large/complex (method-size)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 519.7 | Diese Methode überschreitet 32K. | This method exceeds 32 K. |
| 528.1 | Die Gesamtgröße der lokalen Variablen überschreitet 32 kb, derzeit: ^0 Bytes. | Total size of local variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.2 | Die Gesamtgröße der Prozessvariablen überschreitet 32 kb, derzeit: ^0 Bytes. | Total size of process variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.3 | Die Größe der Methode überschreitet 32 Kb. | Method size exceeds 32 Kb. |
| 528.6 | Die Gesamtgröße der Interprozeß-Variablen überschreitet 32 kb, derzeit: ^0 Bytes. | Total size of interprocess variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 529.7 | Der Ausdruck ist zu komplex. Vereinfachen Sie ihn. | Expression is too complex. |
| 530.5 | Die Methode ist zu komplex. | Method is too complex. |

## Internal compiler error or damaged method (internal)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 528.4 | Interner Fehler #  | Internal error #  |
| 528.5 | Diese Methode konnte nicht kompiliert werden, da sie einen Fehler enthält. | The method could not be compiled because it contains an error. |
| 528.7 | ^0:<Private Methode #^1> | ^0:<Private Method #^1> |
| 530.3 | Die Methode ist beschädigt. | The original method is damaged. |

## Object syntax checker diagnostic (object-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 550.2 | Die Funktion oder Eigenschaft {name1} existiert nicht im Typ {name2}. | The function or property {name1} does not exist on type {name2}. |
| 550.3 | Die Funktion oder Eigenschaft {name1} wird nicht erwartet. | A function or property {name1} is unexpected. |
| 550.7 | Syntax Error in Parameter Deklaration. | Syntax error in the parameters declaration. |
| 550.8 | Die Deklaration der Variablen muss auf der ersten Ebene erfolgen. | Variable declaration must be in the first level. |
| 550.14 | Unmöglich, {type1} in {type2} zu verwandeln. | Impossible to cast {type1} to {type2}. |
| 550.17 | Die Eigenschaft {name1} ist unerwartet. | The property {name1} is unexpected. |
| 550.21 | {name1} ist nicht erlaubt. | {name1} is not allowed. |
| 550.25 | Doppelte Eigenschaft '{name1}' im Objekt Literal. | Duplicate property '{name1}' in object literal. |
| 550.26 | Nicht deklarierte Eigenschaft '{name1}' verwendet. | Undeclared property '{name1}' used. |
| 550.27 | Das Schlüsselwort '{Name1}()' erwartet einen einzelnen Ausdruck. | Keyword '{name1}()' expects a single expression. |
| 550.28 | Das Schlüsselwort '{Name1}' kann nur innerhalb einer Methode verwendet werden. | Keyword '{name1}' can only be used within a method. |
| 550.29 | Mehrfachzuweisungen in einer Variablendeklaration nicht erlaubt. | Multiple assignments not allowed in variable declaration. |
| 550.30 | Mehrere Ausdrücke in einer Variablendeklaration nicht erlaubt. | Multiple expressions not allowed in variable declaration. |
| 550.31 | Das Mitglied '{name1}' ist nicht ECMA-konform. | The member '{name1}' is not ecma compliant. |

## Deprecated syntax or command (deprecated)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 518.7 | Die Verwendung der Funktion Undefined wird nicht empfohlen. | Using the function Undefined is not advised. |
| 551.1 | Der Befehl '{name1}' ist überholt. | The command '{name1}' is deprecated. |
| 551.2 | Die Typisierungsanweisung '{name1}' ist überholt. Verwenden Sie besser das Schlüsselwort 'var' mit dem entsprechenden Typ. | The typing directive '{name1}' is deprecated. Better use the 'var' keyword with corresponding type. |
| 551.3 | Die Parameter-Typisierungsanweisung '{name1}' ist überholt. Verwenden Sie besser das Schlüsselwort '#DECLARE'. | The parameter typing directive '{name1}' is deprecated. Better use the '#DECLARE' keyword. |
| 551.4 | Die Konstante '{name1}' ist überholt. | The constant '{name1}' is deprecated. |

## Method is password-protected (protected-method)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 518.8 | Diese Methode ist mit einem Kennwort geschützt. | This method is protected by a password. |

## String length or maximum length problem (string-length)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 520.5 | Änderung der maximalen Länge eines alphanumerischen Strings. | Changing the maximum length of a string |
| 527.1 | Die Länge eines Strings kann nicht mehr als 255 Zeichen betragen. | The length of a string cannot be greater than 255 characters. |

## DISTINCT VALUES selector/result type (selector)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 536.3 | DISTINCT VALUES kann nur für indizierte alphanumerische Felder verwendet werden. | DISTINCT VALUES can only be used on indexed Alphanumeric fields. |
| 536.4 | Das Ziel-Array für DISTINCT VALUES muß vom Typ String oder Text sein. | The destination array of DISTINCT VALUES must be of type String or Text. |

## Value out of range or not representable (invalid-value)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 534.9 | Bit Nummer in Bitwise Operator muss zwischen 0 und 31 liegen. | Bit number in bitwise operator must be between 0 and 31. |
| 534.10 | Diese Real Zahl passt nicht in eine Integer. | This real value doesn't fit as an integer. |

## Variable used across method/form scope (declaration-scope)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 520.12 | Diese Variable wird in Methode ^0 verwendet. | This variable is used in the method ^0 |

## Compiler build/environment or packaging error (build-environment)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (de) | English source |
|---|---|---|
| 516.1 | Das temporäre Dokument kann nicht geöffnet werden. | Cannot open a temporary file. |
| 516.2 | Die Ressourcen von 4D Compiler sind beschädigt. | The resources of 4D Compiler are damaged. |
| 516.3 | Speicherüberlauf | Memory overflow |
| 516.4 | Das Zieldokument kann nicht geschrieben werden. | Cannot write into the destination file. |
| 516.5 | Das Zieldokument kann nicht geöffnet werden. | Cannot open the destination file. |
| 516.6 | Die Quell-Struktur kann nicht geöffnet werden. | Cannot open the original database. |
| 516.7 | Die 4D Volume Desktop kann nicht geöffnet werden. | Cannot open the 4D Volume Desktop application. |
| 516.8 | Die Quell-Struktur ist beschädigt. | The original database is damaged. |
| 516.9 | Die Liste der Systemvariablen ist beschädigt. | The list of the System Variables is damaged. |
| 516.10 | Die Quell-Struktur kann nicht gefunden werden. | Cannot find the original database. |
| 516.11 | Das Projekt ist ungültig. | The project is not valid. |
| 516.12 | Eines der Formulare ist zu groß zur Bearbeitung. | One of the forms is too large to be processed. |
| 516.13 | Die Ziel-Struktur ist bereits mit einer anderen Anwendung geöffnet. | The destination database is already open from another application. |
| 516.14 | Das Fehlerdokument (.err) ist bereits von einer anderen Anwendung geöffnet. | The error file must not be open. |
| 516.15 | Das Symboldokument ist bereits von einer anderen Anwendung geöffnet. | The symbol table must not be open. |
| 516.16 | Das Typisierungs-Dokument ist bereits von einer anderen Anwendung geöffnet. | The typing file must not be open. |
| 516.17 | Der Name eines der Dokumente ist zu lang. 4D Compiler schneidet ihn ab. | The name of one of the files is too long. 4D Compiler will truncate it. |
| 516.18 | 4D Compiler version 6 cannot compile 4th Dimension version 3 databases. | 4D Compiler version 6 cannot compile 4th Dimension version 3 databases. |
| 516.19 | 4D Compiler cannot compile a 4D First database. | 4D Compiler cannot compile a 4D First database. |
| 516.20 | 4D Compiler version 6.8 cannot compile 4th Dimension version 6.7 or older databases. | 4D Compiler version 6.8 cannot compile 4th Dimension version 6.7 or older databases. |
| 516.21 | Eine oder mehrere Dateien der 4D Volume Desktop fehlen oder sind beschädigt. | One or several file(s) are missing or damaged. |
| 516.22 | Ihre Struktur ist ungültig. Wahrscheinlich ist eine Komponente beschädigt. | Your database structure is invalid. A component must be damaged. |
| 516.23 | Eine in Ihrer Struktur installierte Komponente ist zu alt. | A component installed in your database is too old. |
| 516.24 | Diese Version von 4D Compiler ist zu alt, um eine installierte Komponente zu öffnen. | The version of 4D Compiler is too old to open a database component. |
| 516.25 | Dies ist keine Unicode Anwendungen und kann daher nicht für 64-Bit Prozessoren kompiliert werden.. | Cannot compile a non unicode database for 64-bit processors. |
| 538.1 | Die Struktur enthält mehr als 32 kb Prozessvariablen: ^0 Bytes. | The database contains more than 32 Kb of process variables : ^0 bytes. |
| 538.2 | Die Struktur enthält mehr als 32 kb Interprozess-Variablen: ^0 Bytes. | The database contains more than 32 Kb of interprocess variables : ^0 bytes. |
| 538.3 | Eine oder mehrere optionale Paramter fehlen beim Aufruf dieses Befehls. | One or more optional parameters are missing in the call to this command. |
| 538.4 | Ein PlugIn Befehl der Datei ^0 wird verwendet, dieses existiert aber nicht für die Ziel-Plattform. | A plug-in command defined in the ^0 file is used, but not defined for one of the target processors. |
| 538.5 | Ein in der Proc.Ext Datei oder der Struktur enthaltenes PlugIn wird verwendet, obwohl für Windows kompiliert wird. | A plug-in command defined in the Proc.ext file or in the structure is used for a compilation aimed at Windows. |
| 538.6 |  *(English fallback)* |  |
| 538.7 | Es konnte keine 4D Volume Desktop Lizenznummer gefunden werden. | No 4D Volume Desktop license number has been found. |
| 539.1 | Einzubindene 4D Volume Desktop | 4D Volume Desktop to merge with |
| 539.2 | DISTRIB *(English fallback)* | DISTRIB |
| 539.3 | Die erzeuge doppelklickbare Anwendung muß in einem Ordner sein. Der Ordner ^0 wird verwendet. | The Database Executable Application must be in a folder. The ^0 folder will be used. |
| 539.4 | Der Ordner für die doppelklickbare Anwendung kann nicht verwendet werden. | The folder for the merged database is not usable. |
| 540.1 | 4D Volume Desktop ist beschädigt. | 4D Volume Desktop is damaged. |
| 540.2 |  *(English fallback)* |  |
| 540.3 | Das Fehlerdokument und die Quell-Struktur haben den gleichen Namen. | The error file and the source database have the same name. |
| 540.4 | Die Symboltabelle und die Quell-Struktur haben den gleichen Namen. | The symbol file and the source database have the same name. |
| 540.5 | Das Typisierungsdokument und die Quell-Struktur haben den gleichen Namen. | The typing file and the source database have the same name. |
| 541.1 | Installieren Sie 4D Volume Desktop neu. | Use another copy of 4D Volume Desktop |
| 541.2 |  *(English fallback)* |  |
| 541.3 | Geben Sie der Fehlerdatei einen anderen Namen. | Rename the error file in the project. |
| 541.4 | Geben Sie der Symboltabelle einen anderen Namen. | Rename the symbol file in the project. |
| 541.5 | Geben Sie dem Typisierungsdokument einen anderen Namen. | Rename the typing file in the project. |
| 543.1 | ASINTPPC.DLL *(English fallback)* | ASINTPPC.DLL |
| 543.2 | ASIPORT.RSR *(English fallback)* | ASIPORT.RSR |
| 544.1 | ASIFONT.FON *(English fallback)* | ASIFONT.FON |
| 544.2 | ASIFONT.MAP *(English fallback)* | ASIFONT.MAP |
| 602.1 |  *(English fallback)* |  |
| 602.2 |  *(English fallback)* |  |
| 602.3 |  *(English fallback)* |  |
| 602.4 |  *(English fallback)* |  |
| 602.5 | 4D Volume Desktop kann nicht gefunden werden. | Impossible to find 4D Volume Desktop |
| 602.6 | Beim Kopieren von 4D Volume Desktop ist ein Fehler aufgetreten. | A problem occured while copying 4D Volume Desktop. |
| 602.7 | Eine Struktur für Windows kann auf MacOS nicht mit 4D Volume Desktop verbunden werden. | You cannot merge a database for Windows on MacOS. |
| 602.8 | Eine Struktur für MacOS kann unter Windows nicht mit 4D Volume Desktop verbunden werden. | You cannot merge a database for MacOS on Windows. |
| 602.9 | Beim Kopieren einer der Dateien von 4D Volume Desktop ist ein Fehler aufgetreten. | A problem occured while copying one of the files of 4D Volume Desktop. |
| 602.10 | Die ausgewählte Version von 4D Volume Desktop ist zu alt. | Your version of 4D Volume Desktop is too old. |
| 603.1 |  *(English fallback)* |  |
| 603.2 |  *(English fallback)* |  |
| 603.3 |  *(English fallback)* |  |
| 603.4 |  *(English fallback)* |  |
| 603.5 | Wählen Sie 4D Volume Desktop neu aus. | Select a 4D Volume Desktop application again. |
| 603.6 | Stellen Sie sicher, das Sie ausreichend freien Platz auf dem Laufwerk haben. Prüfen SIe außerdem, das 4D Volume Desktop nicht beschädigt ist. | Make sure that you have enough room on your hard disk. Also, make sure that your 4D Volume Desktop application is not damaged. |
| 603.7 |  *(English fallback)* |  |
| 603.8 |  *(English fallback)* |  |
| 603.9 | Bitten installieren Sie 4D Volume Desktop neu. | Please reinstall 4D Volume Desktop. |
| 603.10 | Bitte verwenden Sie eine neuere Version von 4D Volume Desktop. | Please use a newer 4D Volume Desktop. |

