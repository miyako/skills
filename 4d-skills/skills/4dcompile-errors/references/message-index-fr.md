# Compiler message index — fr

Generated from `references/messages.json`. IDs are `<group>.<unit>`. Use `4dcompile-errors lookup --id <id>` for the repair procedure. Texts are the compiler's XLIFF templates; placeholders such as `^0` are filled in by 4D at runtime.

## Syntax error / unexpected token (general-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 519.1 | Erreur de syntaxe | Syntax error |
| 519.14 | Erreur de rétro-compatibilité. Cette méthode a été tokenisée avec une version 4D plus récente. Veuillez ouvrir la méthode et retokeniser (CTRL-Enter) si vous pensez que la ligne est correcte. | Backward Compatibility Syntax Error. This method was tokenized with a newer version of 4D. Please open method and retokenize (CTRL-Enter) if you believe line to be correct. |
| 519.15 | Syntaxe objet invalide. | Object syntax is not valid. |
| 527.9 | Je n'attendais pas l'opérateur ^0. | Did not expect the operator ^0. |
| 560.1 | Erreur de syntaxe | Syntax error |

## Required token missing (missing-token)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 520.1 | Il manque une variable. | Variable expected |
| 520.2 | Il manque une accolade fermante. | Closing curly bracket } expected |
| 520.3 | Il manque un point virgule. | Semicolon ; expected  |
| 520.7 | Il manque un champ. | Field expected |
| 520.8 | Il manque une variable. | Variable expected |
| 520.9 | Il manque une accolade ouvrante. | Opening curly bracket expected |
| 520.10 | Il manque une constante. | Constant number expected |
| 526.1 | Il manque une parenthèse ouvrante. | Opening parenthesis ( expected. |
| 526.2 | Il manque une parenthèse fermante. | Closing parenthesis ) expected. |
| 526.3 | Cette expression contient trop d'indices de chaîne fermants. | Too many closing character reference symbols. |
| 526.4 | Cette expression contient trop d'indices de chaîne ouvrants. | Too many opening character reference symbols. |
| 526.5 | Cette expression contient trop d'accolades ouvrantes ({). | Too many closing curly brackets (}). |
| 526.6 | Cette expression contient trop d'accolades fermantes (}). | Too many opening curly brackets ({). |
| 527.2 | Nombre attendu | Number expected |
| 560.2 | Fin de bloc manquante | Missing trailer |
| 560.7 | Parenthèse manquante | Missing parenthesis |

## Unbalanced block / loop keyword (block-structure)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 560.3 | if sans end if | if without end if |
| 560.4 | Boucle malformée | Malformed loop |
| 560.6 | case of sans end case | case of without end case |
| 560.8 | Try sans End try | Try without End try |

## Expression missing (missing-expression)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 560.5 | Expression manquante | Missing expression |

## Declaration not at the start of the method (declaration-position)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 560.9 | {0} doit être la première ligne exécutable de la méthode. | {0} must be the first executable line of the method. |

## Loop control statement misplaced (loop-statement)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 519.21 | Les instructions 'break' et 'continue' ne sont permises que dans des boucles. | 'break' and 'continue' statements are allowed only within loops. |
| 550.23 | Instruction '{name1}' utilisée en dehors d'une boucle. | '{name1}' statement used outside a loop. |

## Class-only syntax outside a class (class-usage)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 519.18 | Ce type d'instruction ne peut être utilisé que dans une méthode de classe. | A class statement may only be used inside a class method. |

## Expression types are not compatible (expression-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 519.5 | Les types utilisés dans cette expression sont incompatibles. | Incompatible type |
| 527.4 | Les types utilisés dans l'expression sont incompatibles. | The types of the variables used in this expression are not compatible. |

## Operator not valid for this operand type (operator-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 514.1 | Cet opérateur ne peut s'appliquer à ce type de variable. | The type of the variable is not compatible with the operator. |
| 514.2 | Le signe moins ne peut pas être utilisé dans cette expression. | Cannot negate this type of variable. |
| 514.3 | Les deux opérandes ne sont pas comparables. | Cannot compare two variables of those types. |
| 514.4 | Cette affectation provoquerait un conflit de type. | Cannot make an assignment with those types. |
| 514.5 | Le paramètre de SI doit être de type booléen. | The argument of an IF statement must be a boolean. |
| 514.6 | Le paramètre de TANT QUE doit être de type booléen. | The argument of a WHILE statement must be a boolean. |
| 514.7 | Le paramètre de AU CAS OU doit être de type booléen. | The argument of a CASE statement must be a boolean. |
| 514.8 | Le paramètre de TANT QUE doit être de type booléen. | The argument of an UNTIL statement must be a boolean. |
| 514.9 | Le paramètre de POUR doit être de type numérique. | The argument of a FOR statement must be a numerical. |
| 550.20 | Cet opérateur ne peut s'appliquer à ce type de variable. | The type of the variable is not compatible with the operator. |

## Variable or array retyped (retyping)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 519.2 | Utilisation de la variable ^0, de type ^1, comme une variable de type ^2 | Changing the type of the variable ^0 from type ^1 to type ^2 |
| 520.4 | Retypage du tableau ^0 du type ^1 en tableau de type ^2 | Retyping the array ^0 from array of type ^1 to array of type ^2 |
| 520.14 | Retypage de la variable ^0 du type ^1 en type ^2 | Retyping of the variable ^0 from type ^1 to type ^2 |
| 520.16 | Retypage du tableau ^0 du type ^1 en variable de type ^2 | Retyping the array ^0 from array of type ^1 to variable of type ^2 |
| 520.17 | Retypage de la variable ^0 du type ^1 en tableau de type ^2 | Retyping the variable ^0 from type ^1 to an array of type ^2 |
| 520.18 | Retypage du résultat de la fonction ^0 du type ^1 en type ^2 | Retyping the result of the function ^0 from type ^1 to type ^2 |
| 550.6 | Retypage de la variable {name1} de {type1} en {type2}. | Redefinition of variable {name1} from {type1} to {type2}. |
| 550.11 | La déduction de type est ambigue, {name1} sera typée en Variant. | Type cannot be inferred, {name1} will be typed as a Variant. |

## Same name declared twice (redefinition)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 520.19 | Retypage de la variable ^0. | Redefinition of variable ^0. |
| 550.9 | Retypage du paramètre {name1} | Redefinition of the parameter {name1}. |
| 550.10 | Retypage de la variable {name1}. | Redefinition of variable {name1}. |
| 550.22 | '{name1}' est dupliqué. | Duplicate identifier '{name1}'. |

## Variable or parameter not explicitly declared (missing-declaration)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 536.1 | La variable ^0 n'est pas déclarée dans les méthodes de typage (Compiler...). | The variable ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.2 | Le paramètre ^0 n'est pas déclaré dans les méthodes de typage (Compiler...). | The parameter ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.5 | Une variable protégée ou privée n’a pas été explicitement déclarée dans les méthodes de typages (Compiler...). | A protected or private variable has not been explicitly declared in the typing methods (Compiler...). |
| 536.6 | La variable ^0 n'est pas déclarée. | The variable ^0 has not been explicitly declared. |
| 536.7 | Le paramètre ^0 n'est pas déclaré. | The parameter ^0 has not been explicitly declared. |
| 550.1 | La variable locale {name1} n'est pas déclarée. | The local variable {name1} is not declared. |

## Unknown or invalid type (unknown-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 520.11 | Impossible de déterminer le type de ^0 | The type of ^0 is unknown |
| 520.13 | Le type de ^0 n'est pas correct. | The type of ^0 is not valid |
| 527.14 | La déduction de type n'est pas possible | Type cannot be inferred |
| 550.4 | La classe {name1} est inconnue. | The class {name1} is unknown. |

## Invalid or duplicate constant (invalid-constant)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 518.11 | La constante ^0 a été redéfinie. | Constant ^0 redefined |
| 527.3 | Type de constante ^0 inapproprié ici. | Invalid constant type : ^0 |

## Field, table or subtable used where not allowed (field-use)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 527.10 | Je n'attendais pas un champ. | Did not expect a field. |
| 527.11 | Je n'attendais pas une table. | Did not expect a table. |
| 527.12 | Je n'attendais pas un champ sous-table. | Did not expect a subtable. |
| 529.2 | Référence à une table inconnue | Unknown table |
| 529.3 | Référence à un champ inconnu | Unknown field |
| 529.13 | Le champ utilisé dans cette expression provoque un conflit de type. | Incorrect usage of a field |
| 529.14 | Une sous-table ne peut être utilisée ici. | Did not expect a subtable |
| 530.12 | Une sous-table ne peut être utilisée ici. | Did not expect a subtable |
| 534.1 | Une sous-table ne peut être utilisée ici. | Did not expect a subtable. |
| 550.5 | La table {name1} est inconnue. | The table {name1} is unknown. |

## Array misuse or dimension mismatch (array)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 520.6 | Changement du nombre de dimensions d'un tableau | Changing the number of dimensions of an array |
| 520.15 | Déclaration d'un tableau sans indice | Declaring an array without dimensions |
| 524.3 | Un tableau ne peut pas être passé en paramètre. | An array can not be a parameter. |
| 524.4 | Un tableau est toujours une variable globale. | An array must be a global variable. |
| 524.7 | Envoi d'un élément du tableau ^0 à une commande de plug-in attendant un tableau | The expected parameter was an array and not an element of an array. |
| 529.1 | La variable ^0 n'est pas un tableau. | The variable ^0 is not an array. |
| 529.5 | L'indice du tableau n'est pas numérique. | The array index is not a number. |
| 529.6 | L'indice du paramètre générique ${} n'est pas numérique. | The index of the generic parameter ${} is not a number. |
| 529.9 | Utilisation incorrecte des indices de chaînes de caractères | Incorrect usage of string index |
| 534.6 | Tableau avec le mauvais nombre d'indices. | The number of dimensions of the array used in this expression is incorrect. |
| 534.8 | L’utilisation d’un Blob dans cette commande n’est pas possible, le type tableau de Blob n’existe pas. | Cannot use a Blob in this command, the type array of Blob does not exist. |

## Pointer misuse (pointer)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 518.1 | Utilisation de pointeur(s) comme paramètre(s) de COPIER TABLEAU | Pointer in COPY ARRAY |
| 518.2 | Utilisation de pointeur(s) comme paramètre(s) de SELECTION VERS TABLEAU | Pointer in SELECTION TO ARRAY |
| 518.3 | Utilisation de pointeur(s) comme paramètre(s) de ENUMERATION VERS TABLEAU | Pointer in LIST TO ARRAY |
| 518.4 | Utilisation de pointeur(s) comme paramètre(s) de TABLEAU VERS ENUMERATION | Pointer in ARRAY TO LIST |
| 518.5 | Utilisation de pointeur(s) dans une déclaration de tableau | Pointer in an array declaration |
| 518.6 | Utilisation de pointeur(s) comme paramètre(s) de TABLEAU VERS SELECTION | Pointer in ARRAY TO SELECTION |
| 518.10 | Utilisation de pointeur(s) comme paramètre(s) de VALEURS DISTINCTES | Pointer in DISTINCT VALUES |
| 527.8 | La variable déréférencée n'est pas de type pointeur. | Trying to dereference a variable which is not of type Pointer. |
| 529.8 | Erreur dans l'expression sur laquelle se réfère un pointeur | Pointer to an incorrect expression |
| 529.12 | Cette fonction ne renvoie pas un pointeur. | The result of the function is not a pointer. |

## Wrong command or method parameters (command-params)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 524.1 | La commande nécessite au moins un paramètre. | This 4D command requires at least one parameter. |
| 524.2 | La commande ne requiert aucun paramètre. | This 4D command does not require any parameters. |
| 524.8 | Appel incorrect à une fonction | This function has been called as a procedure. |
| 527.13 | L'un des paramètres de COPIER TABLEAU est une variable. | One of the parameters in COPY ARRAY is a variable. |
| 529.10 | Un paramètre ne peut être utilisé dans l'appel de cette méthode. | This command does not expect a parameter. |
| 529.11 | ^0 ne peut pas être envoyé comme paramètre à cette méthode. | ^0 cannot be passed as a parameter to that method. |
| 530.8 | Cette valeur ne peut pas être paramètre de cette méthode. | This value cannot be passed as a parameter to this method or command. |
| 530.10 | Il manque des paramètres à l’appel de la commande du plug-in. | Not enough parameters were passed to this plug-in command. |
| 530.11 | Le nombre de paramètres envoyés à la commande du plug-in est trop grand. | Too many parameters were passed to this plug-in command. |
| 533.4 | Il manque un paramètre à l'appel de la commande du plug-in. | Missing parameter in the plug-in procedure call. |
| 534.3 | Cette méthode reçoit trop de paramètres. | Too many parameters have been passed to this method. |
| 534.5 | Il manque des paramètres. | Missing parameters. |
| 550.12 | La fonction {name1} a reçu trop de paramètres. | The function {name1} received too many parameters. |
| 550.13 | La fonction {name1} manque de paramètres. | The function {name1} has missing parameters. |
| 550.18 | {name1} a reçu trop de paramètres. | {name1} received too many parameters. |
| 550.19 | {name1} manque de paramètres. | {name1} has missing parameters. |

## Callee is not a command or method (call-not-found)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 519.16 | Appel invalide. N'est ni une fonction, ni une commande ni une fonction membre ou une méthode | Invalid call. Not a function, command, member function, or method. |
| 519.17 | Tentative d'appel d'une variable/champs/paramètre {0} comme une fonction ou une méthode. | Trying to call the variable/field/parameter {0} like a function or method. |
| 524.5 | La variable ^0 n'est pas une méthode. | The variable ^0 is not a method. |
| 524.6 | La méthode ^0 n'est pas une variable. | The method ^0 is not a variable. |
| 529.4 | La méthode ^0 est inconnue. | The method ^0 is unknown. |
| 530.4 | Commande 4D inconnue | Unknown 4D command. |

## Caller and callee disagree about a parameter type (parameter-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 519.6 | Utilisation du paramètre ^0, de type ^1, comme une variable de type ^2 | Changing the type of the parameter ^0 from type ^1 to type ^2 |
| 527.5 | Le type du paramètre ^0 déduit dans la méthode est différent de celui utilisé à l'appel. | The type of the parameter ^0 is different in the calling and in the called method. |
| 527.7 | Conflit de type sur le paramètre générique. Le type est peut être déjà déclaré dans une méthode Compiler_. | Generic parameter type conflict. It may already have been  declared in a Compiler_ method with a different type. |
| 527.15 | Conflict type of parameter ^0. Le type est peut être déjà déclaré dans une méthode Compiler_. | Conflict type of parameter ^0. It might already be declared in Compiler_ method. |
| 530.6 | Conflit de type sur un paramètre | Parameter type conflict. |
| 534.4 | Le paramètre $^0 n'a pas de type. | The parameter $^0 could not be typed. |
| 534.7 | La variable ^0 n'a pas de type. | The variable ^0 could not be typed. |
| 550.15 | Au moins un paramètre ne correspond pas au(x) prototype(s) de la fonction "{name1}". | At least one parameter type does not match the prototype(s) of the function "{name1}". |
| 550.16 | Le paramètre {name1} doit être déclaré dans le prototype. | The parameter {name1} should be declared in the prototype. |

## Function result type or usage conflict (function-result)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 519.19 | Un constructeur de classe n'a pas de résultat. | A class constructor have no result. |
| 527.6 | Conflit de type sur la valeur de retour de la méthode. | Function result type conflict |
| 530.1 | Le résultat de la fonction est incompatible avec l'expression. | The result of the function is not compatible with the expression. |
| 530.7 | Conflit de type sur le résultat de la fonction | Function result type conflict. |
| 530.9 | Ce résultat de fonction ne peut pas être paramètre de cette méthode. | The result of this function cannot be passed as a parameter to this method or command. |

## Implicit typing assumption (implicit-cast)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 533.1 | Assume que la valeur sera du texte. | Assumes that the value is an alphanumeric expression. |
| 533.2 | Assume que l'expression utilisée comme indice de chaîne sera un numérique. | Assumes that the string index is numeric. |
| 533.3 | Un indice de tableau doit être entier, entier long ou numérique. | Assumes that the array index is of type real. |

## Name collision between method, variable, form or namespace (name-collision)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 300.1 | *** Erreurs et avertissements généraux *** | *** General errors and warnings *** |
| 300.2 | Le namespace {name} n'est pas unique. | The namespace {name} is not unique. |
| 519.8 | Une méthode et une variable globale portent le même nom : ^0 | A method and a variable have the same name : ^0 |
| 519.9 | Une commande de plug-in et une variable globale portent le même nom : ^0 | A plug-in command and a variable have the same name : ^0 |
| 519.10 | Deux méthodes portent le même nom : ^0 | Two methods have the same name : ^0 |
| 519.11 | Une variable du formulaire ^1 a le même nom qu'une fonction : ^0 | The name of the function ^0 is also the name of a variable in the form ^1. |

## Plug-in command or plug-in definition problem (plugin)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 519.13 | La commande ^0 du plug-in est mal définie. | The plug-in command ^0 does not seem to be correctly defined. |
| 525.1 | La commande ^0 du plug-in est introuvable. | Cannot find the plug-in command ^0. |
| 525.2 | Le base originale ne doit pas être remplacée. | The original file cannot be replaced. |
| 525.3 | Mot de passe Super-Utilisateur : | Designer password: |
| 525.4 | Le plug-in ^0 est introuvable. | Cannot find the plug-in ^0. |
| 525.5 | Le plug-in dont le numéro est ^0 est introuvable. | Cannot find the plug-in whose number is ^0. |
| 525.6 | La commande ^0 du plug-in n'est pas dans le dossier MAC4DX. | The plug-in command ^0 is not in the MAC4DX folder. |
| 525.7 | La commande ^0 du plug-in n'est pas dans le dossier WIN4DX. | The plug-in command ^0 is not in the WIN4DX folder. |
| 525.8 | La commande ^0 du plug-in est introuvable. Souhaitez vous localiser un autre plug-in? | Cannot find the plug-in command ^0. Do you want to localize another plug-in? |
| 525.9 | Impossible de trouver le plug-in ^0. Souhaitez vous le localiser? | Cannot find the plug-in ^0. Do you want to localize the plug-in? |
| 525.10 | Impossible de trouver le plug-in dont le numéro est ^0. Souhaitez vous le localiser? | Cannot find the plug-in whose number is ^0. Do you want to localize the plug-in? |
| 530.2 | La commande ^0 du plug-in est mal définie. | The plug-in command ^0 does not seem to be correctly defined. |

## Thread-safety restriction (thread-safe)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 529.19 | La variable interprocess '^0' ne peut pas être utilisée dans une méthode déclarée thread-safe. | Cannot use interprocess variable '^0' from a method declared as thread-safe. |
| 529.20 | Un plug-in ne peut pas être appelé dans une méthode declarée thread-safe. | Cannot call this plugin's method from a method declared as thread-safe. |
| 529.21 | Le SQL ne peut pas être utilisé dans une méthode déclarée thread-safe. | Cannot use SQL from a method declared as thread-safe. |
| 529.22 | La commande '^0' n'est pas thread-safe et ne peut donc pas être appelée depuis une méthode déclarée thread-safe. | Cannot call command '^0' from a method declared as thread-safe. |
| 529.23 | La méthode '^0' qui n'est pas thread-safe ne peut pas être appelée par une méthode déclarée thread-safe. | Cannot call non-thread-safe method '^0' from a method declared as thread-safe. |
| 529.24 | Un trigger qui n'est pas thread-safe sur ^0 ne peut pas être appelé par une méthode déclarée thread-safe. | Cannot call non-thread-safe trigger on ^0 from a method declared as thread-safe. |
| 529.25 | Une variable interprocess '^0' ne peut pas être utilisée à partir de code SQL dans une méthode déclarée "thread-safe". | Cannot use interprocess variable '^0' from SQL code inside method declared thread-safe. |
| 529.26 | La méthode '^0' non "thread-safe" ne peut pas être appelé à partir de code SQL dans une méthode déclarée "thread-safe".. | Cannot call non-thread-safe method '^0' from SQL code inside method declared thread-safe. |
| 529.27 | La méthode '^0' doit être thread-safe pour cet usage. | Method '^0' must be thread-safe for this usage. |

## Component compilation / unicode / duplicate method (component)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 529.15 | Le composant '^1' doit être compilé (méthode '^0') | The component '^1' must be compiled (method '^0') |
| 529.16 | Le composant '^1' et la base hôte doivent fonctionner dans le même mode unicode  (méthode '^0') | The component '^1' and the host database must be in the same unicode mode (method '^0') |
| 529.17 | La méthode ‘^0’ masque la méthode avec le même nom dans le composant ‘^1’. | The method ‘^0’ overrides a method with the same name in component ‘^1’. |
| 529.18 | La méthode ‘^0’ du composant ‘^1’ est aussi définie dans le composant ‘^2’. | The method ‘^0’ from component ‘^1’ is also defined in component ‘^2’. |

## Form-related compiler diagnostic (form)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 518.9 | Le formulaire ^0 contient un bouton avec action sans nom | An automatic action button does not have a name in form ^0. |
| 519.12 | Conflit de type sur la variable ^0 dans le formulaire ^1 | Retyping the variable ^0 in the form ^1 |
| 534.2 | Le formulaire ^0 est endommagé. | The form ^0 is damaged. |

## Method, local variable or expression is too large/complex (method-size)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 519.7 | La méthode dépasse 32 Ko. | This method exceeds 32 K. |
| 528.1 | La méthode contient plus de 32 Ko de variables locales : ^0 octets | Total size of local variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.2 | La base contient plus de 32 Ko de variables globales : ^0 octets | Total size of process variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.3 | La méthode dépasse 32 Ko. | Method size exceeds 32 Kb. |
| 528.6 | La base contient plus de 32 Ko  de variables interprocess : ^0 octets | Total size of interprocess variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 529.7 | L'expression est trop complexe. | Expression is too complex. |
| 530.5 | La méthode est trop complexe. | Method is too complex. |

## Internal compiler error or damaged method (internal)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 528.4 | Erreur interne n°  | Internal error #  |
| 528.5 | Cette méthode ne peut être compilée : elle contient une erreur. | The method could not be compiled because it contains an error. |
| 528.7 | ^0:<Private Method #^1> | ^0:<Private Method #^1> |
| 530.3 | La méthode originale est endommagée. | The original method is damaged. |

## Object syntax checker diagnostic (object-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 550.2 | La fonction ou propriété {name1} n'existe pas avec le type {name2}. | The function or property {name1} does not exist on type {name2}. |
| 550.3 | La fonction ou propriété {name1} n'est pas attendu. | A function or property {name1} is unexpected. |
| 550.7 | Erreur de syntaxe dans la déclaration des paramètres. | Syntax error in the parameters declaration. |
| 550.8 | Déclaration de variable doit être au premier niveau. | Variable declaration must be in the first level. |
| 550.14 | Impossible de convertir {type1} en {type2}. | Impossible to cast {type1} to {type2}. |
| 550.17 | La propriété {name1} n'est pas attendu. | The property {name1} is unexpected. |
| 550.21 | {name1} n'est pas authorisée. | {name1} is not allowed. |
| 550.25 | La propriété '{name1}' est dupliquée dans l'objet littéral. | Duplicate property '{name1}' in object literal. |
| 550.26 | Propriété non déclarée '{name1}' utilisée. | Undeclared property '{name1}' used. |
| 550.27 | L'instruction '{name1}()' requiert une seule expression. | Keyword '{name1}()' expects a single expression. |
| 550.28 | Le mot-clé '{name1}' ne peut être utilisé que dans une méthode. | Keyword '{name1}' can only be used within a method. |
| 550.29 | Les affectations multiples ne sont pas autorisées dans la déclaration de variable. | Multiple assignments not allowed in variable declaration. |
| 550.30 | Les expressions multiples ne sont pas autorisées dans la déclaration de variable. | Multiple expressions not allowed in variable declaration. |
| 550.31 | Le membre '{name1}' n'est pas conforme à la norme ECMA. | The member '{name1}' is not ecma compliant. |

## Deprecated syntax or command (deprecated)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 518.7 | Utilisation de la fonction indefinie | Using the function Undefined is not advised. |
| 551.1 | La commande '{name1}' est obsolète. | The command '{name1}' is deprecated. |
| 551.2 | La directive de typage '{name1}' est obsolète. Il est préférable d'utiliser le mot-clé 'var' avec le type correspondant. | The typing directive '{name1}' is deprecated. Better use the 'var' keyword with corresponding type. |
| 551.3 | La directive de typage des paramètres '{name1}' est obsolète. Il est préférable d'utiliser le mot-clé '#DECLARE'. | The parameter typing directive '{name1}' is deprecated. Better use the '#DECLARE' keyword. |
| 551.4 | La constante '{name1}' est obsolète. | The constant '{name1}' is deprecated. |

## Method is password-protected (protected-method)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 518.8 | Cette méthode est protégée par un mot de passe | This method is protected by a password. |

## String length or maximum length problem (string-length)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 520.5 | Changement de la longueur maximale d'une chaîne de caractères | Changing the maximum length of a string |
| 527.1 | La taille d'une chaîne de caractères doit être comprise entre 1 et 255. | The length of a string cannot be greater than 255 characters. |

## DISTINCT VALUES selector/result type (selector)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 536.3 | Seul un champ de type Alpha peut être utilisé avec la commande VALEURS DISTINCTES. | DISTINCT VALUES can only be used on indexed Alphanumeric fields. |
| 536.4 | La destination de la commande VALEURS DISTINCTES est obligatoirement un tableau de type Texte ou Alpha. | The destination array of DISTINCT VALUES must be of type String or Text. |

## Value out of range or not representable (invalid-value)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 534.9 | Le numéro de bit doit être entre 0 et 31. | Bit number in bitwise operator must be between 0 and 31. |
| 534.10 | Cette valeur numérique ne peut s'exprimer sous forme d'entier. | This real value doesn't fit as an integer. |

## Variable used across method/form scope (declaration-scope)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 520.12 | Cette variable est utilisée dans la méthode ^0. | This variable is used in the method ^0 |

## Compiler build/environment or packaging error (build-environment)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (fr) | English source |
|---|---|---|
| 516.1 | Impossible d'ouvrir un fichier temporaire | Cannot open a temporary file. |
| 516.2 | Les ressources de 4D Compiler sont endommagées. | The resources of 4D Compiler are damaged. |
| 516.3 | La mémoire est saturée. | Memory overflow |
| 516.4 | Impossible d'écrire dans la base destination | Cannot write into the destination file. |
| 516.5 | Impossible d'ouvrir la base destination | Cannot open the destination file. |
| 516.6 | Impossible d'ouvrir la base à compiler | Cannot open the original database. |
| 516.7 | Impossible d'ouvrir 4D Volume Desktop | Cannot open the 4D Volume Desktop application. |
| 516.8 | La base à compiler est endommagée. | The original database is damaged. |
| 516.9 | La liste des variables Système est endommagée. | The list of the System Variables is damaged. |
| 516.10 | La base à compiler est introuvable. | Cannot find the original database. |
| 516.11 | Une partie du projet est incorrect. | The project is not valid. |
| 516.12 | Un des formulaires est trop grand pour être analysé. | One of the forms is too large to be processed. |
| 516.13 | La base destination est déjà ouverte par une autre application. | The destination database is already open from another application. |
| 516.14 | Le fichier des erreurs est déjà ouvert par une autre application. | The error file must not be open. |
| 516.15 | Le fichier des symboles est déjà ouvert par une autre application. | The symbol table must not be open. |
| 516.16 | Le fichier de typage est déjà ouvert par une autre application. | The typing file must not be open. |
| 516.17 | Le nom d'un des fichiers est trop long. 4D Compiler va le tronquer. | The name of one of the files is too long. 4D Compiler will truncate it. |
| 516.18 | La version 6 du compilateur ne peut pas compiler des bases créées en version 5. | 4D Compiler version 6 cannot compile 4th Dimension version 3 databases. |
| 516.19 | 4D Compiler ne peut compiler des bases 4D First. | 4D Compiler cannot compile a 4D First database. |
| 516.20 | 4D Compiler version 6.8 ne peut compiler des bases 4D version 6.7.x ou plus anciennes. | 4D Compiler version 6.8 cannot compile 4th Dimension version 6.7 or older databases. |
| 516.21 | Un ou plusieurs fichier(s) sont manquant ou endommagés. | One or several file(s) are missing or damaged. |
| 516.22 | La structure de la base est invalide. Un composant est abimé. | Your database structure is invalid. A component must be damaged. |
| 516.23 | Un composant installé dans la base est trop ancien. | A component installed in your database is too old. |
| 516.24 | La version de 4D Compiler est trop ancienne pour ouvrir un composant de la base. | The version of 4D Compiler is too old to open a database component. |
| 516.25 | Impossible de compiler les bases non unicode pour les processeurs 64 bits. | Cannot compile a non unicode database for 64-bit processors. |
| 538.1 | La base contient plus de 32 Ko de variables globales : ^0 octets. | The database contains more than 32 Kb of process variables : ^0 bytes. |
| 538.2 | La base contient plus de 32 Ko de variables interprocess : ^0 octets. | The database contains more than 32 Kb of interprocess variables : ^0 bytes. |
| 538.3 | Il manque peut-être un ou plusieurs paramètres. | One or more optional parameters are missing in the call to this command. |
| 538.4 | Une commande du fichier ^0 est utilisée, mais n'est pas définie pour l'un des processeurs choisi. | A plug-in command defined in the ^0 file is used, but not defined for one of the target processors. |
| 538.5 | Une commande de plug-in définie dans la stucture ou dans le fichier Routines externes est utilisée pour une compilation Windows. | A plug-in command defined in the Proc.ext file or in the structure is used for a compilation aimed at Windows. |
| 538.6 |  *(English fallback)* |  |
| 538.7 | Aucun numéro de licence ne peut etre intégré dans 4D Volume Desktop.  | No 4D Volume Desktop license number has been found. |
| 539.1 | Localisez 4D Volume Desktop | 4D Volume Desktop to merge with |
| 539.2 | DISTRIB *(English fallback)* | DISTRIB |
| 539.3 | L'application exécutable doit être copiée dans un répertoire. Le répertoire ^0 va être créé. | The Database Executable Application must be in a folder. The ^0 folder will be used. |
| 539.4 | Ce répertoire n'est pas utilisable. | The folder for the merged database is not usable. |
| 540.1 | 4D Volume Desktop est endommagé. | 4D Volume Desktop is damaged. |
| 540.2 |  *(English fallback)* |  |
| 540.3 | Le fichier d’erreurs et le fichier de structure ont le même nom. | The error file and the source database have the same name. |
| 540.4 | Le fichier de symboles et le fichier de structure ont le même nom. | The symbol file and the source database have the same name. |
| 540.5 | Le fichier de typage et le fichier de structure ont le même nom. | The typing file and the source database have the same name. |
| 541.1 | Utilisez une autre copie de 4D Volume Desktop. | Use another copy of 4D Volume Desktop |
| 541.2 |  *(English fallback)* |  |
| 541.3 | Renommer le fichier d’erreurs dans le projet. | Rename the error file in the project. |
| 541.4 | Renommer le fichier de symboles dans le projet. | Rename the symbol file in the project. |
| 541.5 | Renommer le fichier de typage dans le projet. | Rename the typing file in the project. |
| 543.1 | ASINTPPC.DLL *(English fallback)* | ASINTPPC.DLL |
| 543.2 | ASIPORT.RSR *(English fallback)* | ASIPORT.RSR |
| 544.1 | ASIFONT.FON *(English fallback)* | ASIFONT.FON |
| 544.2 | ASIFONT.MAP *(English fallback)* | ASIFONT.MAP |
| 602.1 |  *(English fallback)* |  |
| 602.2 |  *(English fallback)* |  |
| 602.3 |  *(English fallback)* |  |
| 602.4 |  *(English fallback)* |  |
| 602.5 | Impossible de trouver 4D Volume Desktop | Impossible to find 4D Volume Desktop |
| 602.6 | Il y a eu un problème pendant la copie de 4D Volume Desktop. | A problem occured while copying 4D Volume Desktop. |
| 602.7 | On ne peut pas créer d'exécutable pour Windows sur MacOS. | You cannot merge a database for Windows on MacOS. |
| 602.8 | On ne peut pas créer d'exécutable pour MacOS sur Windows. | You cannot merge a database for MacOS on Windows. |
| 602.9 | Il y a eu un problème pendant la copie d'un des fichiers de 4D Volume Desktop. | A problem occured while copying one of the files of 4D Volume Desktop. |
| 602.10 | Votre version de 4D Volume Desktop est trop ancienne. | Your version of 4D Volume Desktop is too old. |
| 603.1 |  *(English fallback)* |  |
| 603.2 |  *(English fallback)* |  |
| 603.3 |  *(English fallback)* |  |
| 603.4 |  *(English fallback)* |  |
| 603.5 | Sélectionnez l'application 4D Volume Desktop. | Select a 4D Volume Desktop application again. |
| 603.6 | Verifiez qu'il y a assez de place sur le disque ou qu'il n'est pas endommagé. | Make sure that you have enough room on your hard disk. Also, make sure that your 4D Volume Desktop application is not damaged. |
| 603.7 |  *(English fallback)* |  |
| 603.8 |  *(English fallback)* |  |
| 603.9 | 4D Volume Desktop n'est pas bien installé, réinstallez-le. | Please reinstall 4D Volume Desktop. |
| 603.10 | Utilisez une version de 4D Volume Desktop plus à jour. | Please use a newer 4D Volume Desktop. |

