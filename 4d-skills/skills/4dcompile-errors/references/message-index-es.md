# Compiler message index — es

Generated from `references/messages.json`. IDs are `<group>.<unit>`. Use `4dcompile-errors lookup --id <id>` for the repair procedure. Texts are the compiler's XLIFF templates; placeholders such as `^0` are filled in by 4D at runtime.

## Syntax error / unexpected token (general-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 519.1 | Error de sintaxis | Syntax error |
| 519.14 | Error de sintaxis de compatibilidad con versiones anteriores. Este método fue dividido con una nueva versión de 4D. Por favor abra el método y retokenize (CTRL-Enter) si usted cree que la línea correcta. | Backward Compatibility Syntax Error. This method was tokenized with a newer version of 4D. Please open method and retokenize (CTRL-Enter) if you believe line to be correct. |
| 519.15 | Sintaxis de objeto no es válida. | Object syntax is not valid. |
| 527.9 | No se esperaba el operador ^0. | Did not expect the operator ^0. |
| 560.1 | Error sintáctico | Syntax error |

## Required token missing (missing-token)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 520.1 | Falta una variable | Variable expected |
| 520.2 | Falta una llave de cierre (}) | Closing curly bracket } expected |
| 520.3 | Falta un punto y coma (;) | Semicolon ; expected  |
| 520.7 | Falta un campo | Field expected |
| 520.8 | Falta una variable | Variable expected |
| 520.9 | Falta una llave de apertura ({) | Opening curly bracket expected |
| 520.10 | Falta una constante | Constant number expected |
| 526.1 | Falta un paréntesis de apertura | Opening parenthesis ( expected. |
| 526.2 | Falta un paréntesis de cierre | Closing parenthesis ) expected. |
| 526.3 | Demasiados caracteres de cierre para los índices de cadena | Too many closing character reference symbols. |
| 526.4 | Demasiados caracteres de apertura para los índices de cadena | Too many opening character reference symbols. |
| 526.5 | Demasiadas llaves de cierre (}). | Too many closing curly brackets (}). |
| 526.6 | Demasiadas llaves de apertura ({). | Too many opening curly brackets ({). |
| 527.2 | Falta un número | Number expected |
| 560.2 | Falta el final del bloque | Missing trailer |
| 560.7 | Falta paréntesis | Missing parenthesis |

## Unbalanced block / loop keyword (block-structure)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 560.3 | if sin end if | if without end if |
| 560.4 | Bucle mal formado | Malformed loop |
| 560.6 | case of sin end case | case of without end case |
| 560.8 | Try sin End try | Try without End try |

## Expression missing (missing-expression)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 560.5 | Falta expresión | Missing expression |

## Declaration not at the start of the method (declaration-position)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 560.9 | {0} debe ser la primera línea ejecutable del método. | {0} must be the first executable line of the method. |

## Loop control statement misplaced (loop-statement)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 519.21 | Las instrucciones 'break' y 'continue' solo se permiten en bucles. | 'break' and 'continue' statements are allowed only within loops. |
| 550.23 | Instrucción '{name1}' utilizada fuera de un bucle. | '{name1}' statement used outside a loop. |

## Class-only syntax outside a class (class-usage)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 519.18 | Este tipo de instrucción solo se puede utilizar en un método de clase. | A class statement may only be used inside a class method. |

## Expression types are not compatible (expression-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 519.5 | Los tipos utilizados en esta expresión son incompatibles | Incompatible type |
| 527.4 | Los tipos de las variables utilizadas en esta expresión son incompatibles. | The types of the variables used in this expression are not compatible. |

## Operator not valid for this operand type (operator-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 514.1 | El tipo de variable no es compatible con el operador | The type of the variable is not compatible with the operator. |
| 514.2 | No se puede transformar en negativo este tipo de variable | Cannot negate this type of variable. |
| 514.3 | No se pueden comparar dos variables de estos tipos | Cannot compare two variables of those types. |
| 514.4 | No se puede efectuar una asignación con estos tipos | Cannot make an assignment with those types. |
| 514.5 | El paramétro de una cláusula IF debe ser un booleano  | The argument of an IF statement must be a boolean. |
| 514.6 | El argumento de una sentencia WHILE debe ser un valor booleano  | The argument of a WHILE statement must be a boolean. |
| 514.7 | El argumento de una sentencia CASE debe ser un valor booleano  | The argument of a CASE statement must be a boolean. |
| 514.8 | El argumento de una sentencia UNTIL que debe ser un valor booleano  | The argument of an UNTIL statement must be a boolean. |
| 514.9 | El parámetro de un FOR debe ser de tipo numérico  | The argument of a FOR statement must be a numerical. |
| 550.20 | El tipo de la variable no es compatible con el operador. | The type of the variable is not compatible with the operator. |

## Variable or array retyped (retyping)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 519.2 | Utilización de la variable ^0 de tipo ^1 como una variable de tipo ^2 | Changing the type of the variable ^0 from type ^1 to type ^2 |
| 520.4 | Cambiando el array ^0 del tipo ^1 al tipo ^2 | Retyping the array ^0 from array of type ^1 to array of type ^2 |
| 520.14 | Cambiando la variable ^0 del tipo^1 al tipo ^2 | Retyping of the variable ^0 from type ^1 to type ^2 |
| 520.16 | Cambiando el array ^0 de tipo ^1 a una variable de tipo ^2 | Retyping the array ^0 from array of type ^1 to variable of type ^2 |
| 520.17 | Cambiando la variable ^0 de tipo ^1 a un array de tipo ^2 | Retyping the variable ^0 from type ^1 to an array of type ^2 |
| 520.18 | Cambiando el resultado de la función ^0 del tipo ^1 al tipo ^2 | Retyping the result of the function ^0 from type ^1 to type ^2 |
| 550.6 | Redefinición de la variable {name1} de {type1} a {type2}. | Redefinition of variable {name1} from {type1} to {type2}. |
| 550.11 | La deducción de tipo es ambigua, {name1} se escribirá como Variant. | Type cannot be inferred, {name1} will be typed as a Variant. |

## Same name declared twice (redefinition)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 520.19 | Redefinición de la variable ^0. | Redefinition of variable ^0. |
| 550.9 | Redefinición del parámetro {name1}. | Redefinition of the parameter {name1}. |
| 550.10 | Redefinición de la variable {name1}. | Redefinition of variable {name1}. |
| 550.22 | '{name1}' está duplicado. | Duplicate identifier '{name1}'. |

## Variable or parameter not explicitly declared (missing-declaration)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 536.1 | La variable ^0 no se ha declarado explícitamente en los métodos de compilación (Compiler...). | The variable ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.2 | El parámetro ^0 no se ha declarado explícitamente en los métodos de compilación (Compiler...). | The parameter ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.5 | Una variable protegida o privada no ha sido declarada explícitamente en los métodos de compilación (Compiler...). | A protected or private variable has not been explicitly declared in the typing methods (Compiler...). |
| 536.6 | La variable ^0 no se ha declarado. | The variable ^0 has not been explicitly declared. |
| 536.7 | El parámetro ^0 no se ha declarado. | The parameter ^0 has not been explicitly declared. |
| 550.1 | La variable local {name1} no se declara. | The local variable {name1} is not declared. |

## Unknown or invalid type (unknown-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 520.11 | Imposible determinar el tipo de ^0 | The type of ^0 is unknown |
| 520.13 | El tipo de ^0 es incorrecto | The type of ^0 is not valid |
| 527.14 | No se puede inferir el tipo | Type cannot be inferred |
| 550.4 | La clase {name1} es desconocida. | The class {name1} is unknown. |

## Invalid or duplicate constant (invalid-constant)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 518.11 | La constante ^0 ha sido redefinida. | Constant ^0 redefined |
| 527.3 | Tipo de constante incorrecto : ^0 | Invalid constant type : ^0 |

## Field, table or subtable used where not allowed (field-use)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 527.10 | No se esperaba un campo. | Did not expect a field. |
| 527.11 | No se esperaba una tabla. | Did not expect a table. |
| 527.12 | No se esperaba una subtabla. | Did not expect a subtable. |
| 529.2 | Tabla desconocida | Unknown table |
| 529.3 | Campo desconocido | Unknown field |
| 529.13 | Incorrecto uso de un campo | Incorrect usage of a field |
| 529.14 | No se esperaba una subtabla. | Did not expect a subtable |
| 530.12 | No se esperaba una subtabla. | Did not expect a subtable |
| 534.1 | No se esperaba una subtabla. | Did not expect a subtable. |
| 550.5 | La tabla {name1} es desconocida. | The table {name1} is unknown. |

## Array misuse or dimension mismatch (array)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 520.6 | Cambiando el número de dimensiones de un array | Changing the number of dimensions of an array |
| 520.15 | Declarando un array sin dimensiones | Declaring an array without dimensions |
| 524.3 | Un array no puede ser un parámetro. | An array can not be a parameter. |
| 524.4 | Un array debe ser una variable global. | An array must be a global variable. |
| 524.7 | El parámetro esperado era un array y no un elemento de un array. | The expected parameter was an array and not an element of an array. |
| 529.1 | La variable ^0 no es un array. | The variable ^0 is not an array. |
| 529.5 | El índice del array no es numérico. | The array index is not a number. |
| 529.6 | El índice del parámetro genérico ${} no es numérico. | The index of the generic parameter ${} is not a number. |
| 529.9 | Uso incorrecto de los índices de cadena | Incorrect usage of string index |
| 534.6 | El número de dimensiones del array utilizado en esta expresión es incorrecto. | The number of dimensions of the array used in this expression is incorrect. |
| 534.8 | No se puede usar un Blob en este comando, el tipo “array Blob” no existe. | Cannot use a Blob in this command, the type array of Blob does not exist. |

## Pointer misuse (pointer)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 518.1 | Uso de puntero(s) como parámetro(s) de COPY ARRAY | Pointer in COPY ARRAY |
| 518.2 | Uso de puntero(s) como parámetro(s) de  SELECTION TO ARRAY | Pointer in SELECTION TO ARRAY |
| 518.3 | Uso de puntero(s) como parámetro(s) de LIST TO ARRAY | Pointer in LIST TO ARRAY |
| 518.4 | Uso de puntero(s) como parámetro(s) de ARRAY TO LIST | Pointer in ARRAY TO LIST |
| 518.5 | Uso de puntero(s) en una declaración de array | Pointer in an array declaration |
| 518.6 | Uso de puntero(s) como parámetro(s) de ARRAY TO SELECTION | Pointer in ARRAY TO SELECTION |
| 518.10 | Uso de puntero(s) como parámetro(s) de DISTINCT VALUES | Pointer in DISTINCT VALUES |
| 527.8 | Intentando dereferenciar una variable que no es de tipo puntero. | Trying to dereference a variable which is not of type Pointer. |
| 529.8 | La expresión referenciada por el puntero es incorrecta. | Pointer to an incorrect expression |
| 529.12 | El resultado de la función no es un puntero. | The result of the function is not a pointer. |

## Wrong command or method parameters (command-params)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 524.1 | Este comando requiere al menos un parámetro. | This 4D command requires at least one parameter. |
| 524.2 | Este comando no requiere ningún parámetro. | This 4D command does not require any parameters. |
| 524.8 | Esta función se ha llamado como procedimiento. | This function has been called as a procedure. |
| 527.13 | Uno de los parámetros de COPY ARRAY es una variable. | One of the parameters in COPY ARRAY is a variable. |
| 529.10 | Este método no espera un parámetro. | This command does not expect a parameter. |
| 529.11 | ^0 no puede pasarse como parámetro a este método. | ^0 cannot be passed as a parameter to that method. |
| 530.8 | Este valor no puede pasarse como un parámetro a este método o comando. | This value cannot be passed as a parameter to this method or command. |
| 530.10 | Faltan parámetros a este comando de plug-in. | Not enough parameters were passed to this plug-in command. |
| 530.11 | Se pasaron demasiados parámetros a este  comando de plug-in. | Too many parameters were passed to this plug-in command. |
| 533.4 | Falta un parámetro en la llamada al comando de plug-in. | Missing parameter in the plug-in procedure call. |
| 534.3 | Se han pasado demasiados parámetros a este método. | Too many parameters have been passed to this method. |
| 534.5 | Faltan parámetros. | Missing parameters. |
| 550.12 | La función {name1} recibió demasiados parámetros. | The function {name1} received too many parameters. |
| 550.13 | A la función {name1} le faltan parámetros. | The function {name1} has missing parameters. |
| 550.18 | {name1} ha recibido demasiados parámetros. | {name1} received too many parameters. |
| 550.19 | {name1} tiene parámetros faltantes. | {name1} has missing parameters. |

## Callee is not a command or method (call-not-found)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 519.16 | Llamada no válida. No  es una función, comando, función miembro o método. | Invalid call. Not a function, command, member function, or method. |
| 519.17 | Tratando de llamar a variable/campo/parámetro {0} como una función o método. | Trying to call the variable/field/parameter {0} like a function or method. |
| 524.5 | La variable ^0 no es un método. | The variable ^0 is not a method. |
| 524.6 | El método ^0 no es una variable. | The method ^0 is not a variable. |
| 529.4 | El método ^0 es desconocido. | The method ^0 is unknown. |
| 530.4 | Comando 4D desconocido. | Unknown 4D command. |

## Caller and callee disagree about a parameter type (parameter-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 519.6 | Utilización del parámetro ^0 de tipo ^1 como una variable de tipo ^2 | Changing the type of the parameter ^0 from type ^1 to type ^2 |
| 527.5 | El tipo del parámetro ^0 es diferente en el método y en la llamada. | The type of the parameter ^0 is different in the calling and in the called method. |
| 527.7 | Conflicto de tipo en el parámetro genérico. Es posible que ya se haya declarado en un método Compiler_ con un tipo diferente. | Generic parameter type conflict. It may already have been  declared in a Compiler_ method with a different type. |
| 527.15 | Conflicto de tipo en el parámetro ^0. Es posible que el tipo ya esté declarado en un método Compiler_. | Conflict type of parameter ^0. It might already be declared in Compiler_ method. |
| 530.6 | Conflicto de tipo de parámetro. | Parameter type conflict. |
| 534.4 | No se puede definir el tipo del parámetro $^0  | The parameter $^0 could not be typed. |
| 534.7 | No se puede definir el tipo de la variable ^0. | The variable ^0 could not be typed. |
| 550.15 | Al menos un tipo de parámetro no coincide con los prototipos de la función "{name1}". | At least one parameter type does not match the prototype(s) of the function "{name1}". |
| 550.16 | El parámetro {name1} debe declararse en el prototipo. | The parameter {name1} should be declared in the prototype. |

## Function result type or usage conflict (function-result)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 519.19 | Un constructor de clase no tiene resultados. | A class constructor have no result. |
| 527.6 | Conflicto de tipo para el resultado de la función | Function result type conflict |
| 530.1 | El resultado de la función no es compatible con la expresión. | The result of the function is not compatible with the expression. |
| 530.7 | Conflicto de tipo sobre el resultado de la función | Function result type conflict. |
| 530.9 | El resultado de esta función no puede pasarse como un parámetro a este método o comando. | The result of this function cannot be passed as a parameter to this method or command. |

## Implicit typing assumption (implicit-cast)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 533.1 | Asume que el valor será texto. | Assumes that the value is an alphanumeric expression. |
| 533.2 | El puntero utilizado en este método debe referirse a un entero, un entero largo o un real. | Assumes that the string index is numeric. |
| 533.3 | Un índice de array debe ser un entero, un entero largo o un real. | Assumes that the array index is of type real. |

## Name collision between method, variable, form or namespace (name-collision)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 300.1 | *** Errores y advertencias generales *** | *** General errors and warnings *** |
| 300.2 | El espacio de nombres {name} no es único. | The namespace {name} is not unique. |
| 519.8 | Un método y una variable tienen el mismo nombre: ^0 | A method and a variable have the same name : ^0 |
| 519.9 | Un comando de plug-in y una variable tienen el mismo nombre: ^0 | A plug-in command and a variable have the same name : ^0 |
| 519.10 | Dos métodos tienen el mismo nombre: ^0 | Two methods have the same name : ^0 |
| 519.11 | Una función y una variable del formulario ^1  tienen el mismo nombre: ^0  | The name of the function ^0 is also the name of a variable in the form ^1. |

## Plug-in command or plug-in definition problem (plugin)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 519.13 | El comando de plug-in ^0 no está correctamente definido. | The plug-in command ^0 does not seem to be correctly defined. |
| 525.1 | No se puede encontrar el comando de plug-in ^0. | Cannot find the plug-in command ^0. |
| 525.2 | No se puede reemplazar la base original. | The original file cannot be replaced. |
| 525.3 | Contraseña del Diseñador: | Designer password: |
| 525.4 | No se puede encontrar el plug-in ^0. | Cannot find the plug-in ^0. |
| 525.5 | No se puede encontrar el plug-in cuyo número es ^0. | Cannot find the plug-in whose number is ^0. |
| 525.6 | El plug-in ^0 no está en la carpeta MAC4DX. | The plug-in command ^0 is not in the MAC4DX folder. |
| 525.7 | El plug-in ^0 no está en la carpeta WIN4DX. | The plug-in command ^0 is not in the WIN4DX folder. |
| 525.8 | No se puede encontrar el comando de plug-in ^0. ¿Quiere seleccionar otro plug-in? | Cannot find the plug-in command ^0. Do you want to localize another plug-in? |
| 525.9 | No se puede encontrar el plug-in ^0. ¿Quiere localizar el plug-in? | Cannot find the plug-in ^0. Do you want to localize the plug-in? |
| 525.10 | No se puede encontrar el plug-in cuyo número es ^0. ¿Quiere localizar el plug-in? | Cannot find the plug-in whose number is ^0. Do you want to localize the plug-in? |
| 530.2 | El comando de plug-in ^0 no está correctamente definido. | The plug-in command ^0 does not seem to be correctly defined. |

## Thread-safety restriction (thread-safe)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 529.19 | No se puede usar una variable interproceso en un método declarado como hilo seguro. | Cannot use interprocess variable '^0' from a method declared as thread-safe. |
| 529.20 | No se puede llamar un plugin desde un método declarado como hilo seguro. | Cannot call this plugin's method from a method declared as thread-safe. |
| 529.21 | No se puede usar SQL desde un método declarado como hilo seguro. | Cannot use SQL from a method declared as thread-safe. |
| 529.22 | No se puede llamar el comando '^0' desde un método declarado como hilo seguro. | Cannot call command '^0' from a method declared as thread-safe. |
| 529.23 | El método '^0' no es hilo seguro y por eso no se puede llamar desde un método declarado como hilo seguro. | Cannot call non-thread-safe method '^0' from a method declared as thread-safe. |
| 529.24 | El trigger para ^0 no es hilo seguro y por eso no se puede llamar desde un método declarado como hilo seguro. | Cannot call non-thread-safe trigger on ^0 from a method declared as thread-safe. |
| 529.25 | No puede utilizar una variable interproceso '^0' en el código SQL dentro de un método declarado como hilo seguro. | Cannot use interprocess variable '^0' from SQL code inside method declared thread-safe. |
| 529.26 | No se puede llamar al método '^0' que no es de hilo seguro en código SQL dentro de un método declarado como hilo seguro. | Cannot call non-thread-safe method '^0' from SQL code inside method declared thread-safe. |
| 529.27 | El método '^0' debe ser de hilo seguro para subprocesos para este propósito. | Method '^0' must be thread-safe for this usage. |

## Component compilation / unicode / duplicate method (component)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 529.15 | El componente '^1' debe estar compilado (método '^0') | The component '^1' must be compiled (method '^0') |
| 529.16 | El componente '^1' y la base de destino deben tener la misma codificación Unicode (método '^0') | The component '^1' and the host database must be in the same unicode mode (method '^0') |
| 529.17 | El método ‘^0’ está neutralizando un método de mismo nombre en el componente ‘^1’. | The method ‘^0’ overrides a method with the same name in component ‘^1’. |
| 529.18 | El método ‘^0’ del componente ‘^1’ existe también en el componente ‘^2’. | The method ‘^0’ from component ‘^1’ is also defined in component ‘^2’. |

## Form-related compiler diagnostic (form)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 518.9 | Un botón con acción automática no tiene nombre en el formulario ^0 | An automatic action button does not have a name in form ^0. |
| 519.12 | Conflicto de tipos para la variable ^0 en el formulario ^1 | Retyping the variable ^0 in the form ^1 |
| 534.2 | El formulario ^0 está dañado. | The form ^0 is damaged. |

## Method, local variable or expression is too large/complex (method-size)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 519.7 | Este método excede 32 KB. | This method exceeds 32 K. |
| 528.1 | El tamaño total de las variables locales excede 32 KB, es actualmente de : ^0 bytes. | Total size of local variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.2 | El tamaño total de las variables de proceso excede 32 KB, es actualmente: ^0 bytes. | Total size of process variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.3 | El tamaño del método excede 32 KB. | Method size exceeds 32 Kb. |
| 528.6 | El tamaño total de las variables interproceso excede 32 KB, es actualmente de: ^0 bytes. | Total size of interprocess variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 529.7 | La expresión es demasiado compleja. | Expression is too complex. |
| 530.5 | El método es demasiado complejo. | Method is too complex. |

## Internal compiler error or damaged method (internal)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 528.4 | Error interno nº  | Internal error #  |
| 528.5 | El método no se puede compilar porque contiene un error. | The method could not be compiled because it contains an error. |
| 528.7 | ^0:<Método Privado #^1> | ^0:<Private Method #^1> |
| 530.3 | El método original está dañado. | The original method is damaged. |

## Object syntax checker diagnostic (object-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 550.2 | La función o propiedad {name1} no es compatible con el tipo {name2}. | The function or property {name1} does not exist on type {name2}. |
| 550.3 | No se espera la función o propiedad {name1}. | A function or property {name1} is unexpected. |
| 550.7 | Error de sintaxis en la declaración de los parámetros. | Syntax error in the parameters declaration. |
| 550.8 | La declaración de variables debe estar en el primer nivel. | Variable declaration must be in the first level. |
| 550.14 | Imposible convertir {type1} en {type2}. | Impossible to cast {type1} to {type2}. |
| 550.17 | La propiedad {name1} es inesperada. | The property {name1} is unexpected. |
| 550.21 | {name1} no está permitido. | {name1} is not allowed. |
| 550.25 | La propiedad '{name1}' se duplica en el objeto literal. | Duplicate property '{name1}' in object literal. |
| 550.26 | Propiedad no declarada '{name1}' utilizada. | Undeclared property '{name1}' used. |
| 550.27 | La instrucción '{name1}()' solo requiere una expresión. | Keyword '{name1}()' expects a single expression. |
| 550.28 | La palabra clave '{name1}' solo se puede usar dentro de un método. | Keyword '{name1}' can only be used within a method. |
| 550.29 | No se permiten varias asignaciones en la declaración de variables. | Multiple assignments not allowed in variable declaration. |
| 550.30 | No se permiten varias expresiones en la declaración de variables. | Multiple expressions not allowed in variable declaration. |
| 550.31 | El miembro '{name1}' no es compatible con la norma ECMA. | The member '{name1}' is not ecma compliant. |

## Deprecated syntax or command (deprecated)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 518.7 | No se recomienda utilizar la función Undefined. | Using the function Undefined is not advised. |
| 551.1 | El comando '{name1}' es obsoleto. | The command '{name1}' is deprecated. |
| 551.2 | La directiva de escritura '{name1}' es obsoleta. Es mejor utilizar la palabra clave 'var' con el tipo correspondiente. | The typing directive '{name1}' is deprecated. Better use the 'var' keyword with corresponding type. |
| 551.3 | La directiva de tipado de parámetros '{name1}' es obsoleta. Es mejor utilizar la palabra clave '#DECLARE'. | The parameter typing directive '{name1}' is deprecated. Better use the '#DECLARE' keyword. |
| 551.4 | La constante '{name1}' es obsoleta. | The constant '{name1}' is deprecated. |

## Method is password-protected (protected-method)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 518.8 | Este método está protegido por una contraseña. | This method is protected by a password. |

## String length or maximum length problem (string-length)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 520.5 | Cambiando la longitud máxima de una cadena de caracteres | Changing the maximum length of a string |
| 527.1 | La longitud de una cadena no puede ser superior a 255 caracteres. | The length of a string cannot be greater than 255 characters. |

## DISTINCT VALUES selector/result type (selector)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 536.3 | El comando DISTINCT VALUES solo puede usarse con campos alfanuméricos. | DISTINCT VALUES can only be used on indexed Alphanumeric fields. |
| 536.4 | El array de destino de DISTINCT VALUES debe ser de tipo Alfa o Texto. | The destination array of DISTINCT VALUES must be of type String or Text. |

## Value out of range or not representable (invalid-value)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 534.9 | El número de bits en el operador bitwise debe estar entre 0 y 31. | Bit number in bitwise operator must be between 0 and 31. |
| 534.10 | Este valor real no se toma como entero. | This real value doesn't fit as an integer. |

## Variable used across method/form scope (declaration-scope)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 520.12 | Esta variable se usa en el método ^0 | This variable is used in the method ^0 |

## Compiler build/environment or packaging error (build-environment)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (es) | English source |
|---|---|---|
| 516.1 | No se puede abrir un archivo temporal. | Cannot open a temporary file. |
| 516.2 | Los recursos de 4D Compiler están dañados. | The resources of 4D Compiler are damaged. |
| 516.3 | Memoria saturada | Memory overflow |
| 516.4 | No se puede escribir en el archivo de destino. | Cannot write into the destination file. |
| 516.5 | No se puede abrir el archivo de destino. | Cannot open the destination file. |
| 516.6 | No se puede abrir la base de datos a compilar. | Cannot open the original database. |
| 516.7 | No se puede abrir la aplicación 4D Volume Desktop. | Cannot open the 4D Volume Desktop application. |
| 516.8 | La base de datos a compilar está dañada. | The original database is damaged. |
| 516.9 | La lista de las variables del Sistema está dañada. | The list of the System Variables is damaged. |
| 516.10 | No se puede encontrar la base de datos a compilar. | Cannot find the original database. |
| 516.11 | El proyecto no es correcto. | The project is not valid. |
| 516.12 | Uno de los formularios es demasiado grande para ser analizado. | One of the forms is too large to be processed. |
| 516.13 | La base de datos de destino ya está abierta por otra aplicación. | The destination database is already open from another application. |
| 516.14 | El archivo de errores ya está abierto por otra aplicación. | The error file must not be open. |
| 516.15 | La tabla de símbolos ya está abierta en otra aplicación. | The symbol table must not be open. |
| 516.16 | El archivo de tipos ya está abierto en otra aplicación. | The typing file must not be open. |
| 516.17 | Uno de los archivos tiene un nombre demasiado largo. 4D Compiler lo reducirá. | The name of one of the files is too long. 4D Compiler will truncate it. |
| 516.18 | 4D Compiler versión 6 no puede compilar bases de datos en 4th Dimension versión 3. | 4D Compiler version 6 cannot compile 4th Dimension version 3 databases. |
| 516.19 | 4D Compiler no puede compilar bases de datos 4D First. | 4D Compiler cannot compile a 4D First database. |
| 516.20 | 4D Compiler versión 6.8 no puede compilar base de datos en 4th Dimension versión 6.7 o anteriores. | 4D Compiler version 6.8 cannot compile 4th Dimension version 6.7 or older databases. |
| 516.21 | Uno o varios archivo(s) faltan o están dañados. | One or several file(s) are missing or damaged. |
| 516.22 | La estructura de su base de datos es incorrecta. Un componente debe estar dañado. | Your database structure is invalid. A component must be damaged. |
| 516.23 | Un componente instalado en su base de datos es demasiado antiguo. | A component installed in your database is too old. |
| 516.24 | La versión de 4D Compiler es demasiado antigua para abrir un componente de la base de datos. | The version of 4D Compiler is too old to open a database component. |
| 516.25 | No se puede compilar una base no unicode para 64 bits. | Cannot compile a non unicode database for 64-bit processors. |
| 538.1 | La base de datos contiene más de 32 KB de variables de proceso : ^0 bytes. | The database contains more than 32 Kb of process variables : ^0 bytes. |
| 538.2 | La base de datos contiene más de 32 KB de variables interproceso : ^0 bytes. | The database contains more than 32 Kb of interprocess variables : ^0 bytes. |
| 538.3 | Faltan uno o más parámetros opcionales en la llamada a este comando. | One or more optional parameters are missing in the call to this command. |
| 538.4 | Se usa un comando del archivo ^0, pero no tiene definición para uno de los procesadores elegidos. | A plug-in command defined in the ^0 file is used, but not defined for one of the target processors. |
| 538.5 | Un comando definido en el archivo Proc.ext o en la estructura se usa para una compilación  Windows. | A plug-in command defined in the Proc.ext file or in the structure is used for a compilation aimed at Windows. |
| 538.6 |  *(English fallback)* |  |
| 538.7 | No se ha encontrado un número de licencia 4D Volume Desktop. | No 4D Volume Desktop license number has been found. |
| 539.1 | 4D Volume Desktop a integrar | 4D Volume Desktop to merge with |
| 539.2 | DISTRIB *(English fallback)* | DISTRIB |
| 539.3 | La aplicación ejecutable debe copiarse en una carpeta. Se usará la carpeta ^0. | The Database Executable Application must be in a folder. The ^0 folder will be used. |
| 539.4 | No se puede utilizar esta carpeta. | The folder for the merged database is not usable. |
| 540.1 | 4D Volume Desktop está dañado. | 4D Volume Desktop is damaged. |
| 540.2 |  *(English fallback)* |  |
| 540.3 | El archivo de errores y el archivo de estructura tienen el mismo nombre. | The error file and the source database have the same name. |
| 540.4 | El archivo de símbolos y el archivo de estructura tienen el mismo nombre. | The symbol file and the source database have the same name. |
| 540.5 | El archivo de tipos y el archivo de estructura tienen el mismo nombre. | The typing file and the source database have the same name. |
| 541.1 | Utilice otra copia de 4D Volume Desktop | Use another copy of 4D Volume Desktop |
| 541.2 |  *(English fallback)* |  |
| 541.3 | Renombre el archivo de errores en el proyecto. | Rename the error file in the project. |
| 541.4 | Renombre el archivo de símbolos en el proyecto. | Rename the symbol file in the project. |
| 541.5 | Renombre el archivo de tipos en el proyecto. | Rename the typing file in the project. |
| 543.1 | ASINTPPC.DLL *(English fallback)* | ASINTPPC.DLL |
| 543.2 | ASIPORT.RSR *(English fallback)* | ASIPORT.RSR |
| 544.1 | ASIFONT.FON *(English fallback)* | ASIFONT.FON |
| 544.2 | ASIFONT.MAP *(English fallback)* | ASIFONT.MAP |
| 602.1 |  *(English fallback)* |  |
| 602.2 |  *(English fallback)* |  |
| 602.3 |  *(English fallback)* |  |
| 602.4 |  *(English fallback)* |  |
| 602.5 | Imposible encontrar 4D Volume Desktop | Impossible to find 4D Volume Desktop |
| 602.6 | Ocurrió un problema mientras se copiaba 4D Volume Desktop. | A problem occured while copying 4D Volume Desktop. |
| 602.7 | No se puede crear un ejecutable para Windows en MacOS. | You cannot merge a database for Windows on MacOS. |
| 602.8 | No se puede crear un ejecutable para MacOS en Windows. | You cannot merge a database for MacOS on Windows. |
| 602.9 | Ocurrió un problema mientras se copiaba uno de los archivos de 4D Volume Desktop. | A problem occured while copying one of the files of 4D Volume Desktop. |
| 602.10 | Su versión de 4D Volume Desktop es demasiado antigua. | Your version of 4D Volume Desktop is too old. |
| 603.1 |  *(English fallback)* |  |
| 603.2 |  *(English fallback)* |  |
| 603.3 |  *(English fallback)* |  |
| 603.4 |  *(English fallback)* |  |
| 603.5 | Seleccione 4D Volume Desktop de nuevo. | Select a 4D Volume Desktop application again. |
| 603.6 | Asegúrese de tener suficiente espacio en su disco duro. También de que su aplicación 4D Volume Desktop no está dañada. | Make sure that you have enough room on your hard disk. Also, make sure that your 4D Volume Desktop application is not damaged. |
| 603.7 |  *(English fallback)* |  |
| 603.8 |  *(English fallback)* |  |
| 603.9 | Por favor reinstale 4D Volume Desktop. | Please reinstall 4D Volume Desktop. |
| 603.10 | Su versión de 4D Volume Desktop es demasiado antigua. | Please use a newer 4D Volume Desktop. |

