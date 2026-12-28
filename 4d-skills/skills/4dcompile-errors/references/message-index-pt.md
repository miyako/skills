# Compiler message index — pt

Generated from `references/messages.json`. IDs are `<group>.<unit>`. Use `4dcompile-errors lookup --id <id>` for the repair procedure. Texts are the compiler's XLIFF templates; placeholders such as `^0` are filled in by 4D at runtime.

## Syntax error / unexpected token (general-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 519.1 | Erro de sintaxe | Syntax error |
| 519.14 | Erro de sintaxe de compatibilidade com versões anteriores. Este método foi indexado com uma versão mais recente do 4D. Por favor, abra o método e retokenize (CTRL-Enter) se você acredita ser correto. | Backward Compatibility Syntax Error. This method was tokenized with a newer version of 4D. Please open method and retokenize (CTRL-Enter) if you believe line to be correct. |
| 519.15 | Sintaxe de objeto não é válida. | Object syntax is not valid. |
| 527.9 | Não se esperava o operador ^0. | Did not expect the operator ^0. |
| 560.1 | Erro sintático | Syntax error |

## Required token missing (missing-token)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 520.1 | Falta uma variável | Variable expected |
| 520.2 | Falta fechar chaves (}) | Closing curly bracket } expected |
| 520.3 | Falta um ponto e vírgula (;) | Semicolon ; expected  |
| 520.7 | Falta um campo | Field expected |
| 520.8 | Falta uma variável | Variable expected |
| 520.9 | Falta abrir chaves ({) | Opening curly bracket expected |
| 520.10 | Falta uma constante | Constant number expected |
| 526.1 | Falta abrir um parêntese | Opening parenthesis ( expected. |
| 526.2 | Falta fechar um parêntese | Closing parenthesis ) expected. |
| 526.3 | Muitos caracteres de fechamento para os índices de cadeia | Too many closing character reference symbols. |
| 526.4 | Muitos caracteres de abertura para os índices de cadeia | Too many opening character reference symbols. |
| 526.5 | Muitas chaves de fechamento (}). | Too many closing curly brackets (}). |
| 526.6 | Muitas chaves de abertura ({). | Too many opening curly brackets ({). |
| 527.2 | Falta um número | Number expected |
| 560.2 | O fim do bloco está faltando. | Missing trailer |
| 560.7 | Parênteses perdidos | Missing parenthesis |

## Unbalanced block / loop keyword (block-structure)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 560.3 | if sen end if | if without end if |
| 560.4 | Loop malformado | Malformed loop |
| 560.6 | case of sem end case | case of without end case |
| 560.8 | Try sem End try | Try without End try |

## Expression missing (missing-expression)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 560.5 | Expressão ausente | Missing expression |

## Declaration not at the start of the method (declaration-position)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 560.9 | {0} deve ser a primeira linha executável do método. | {0} must be the first executable line of the method. |

## Loop control statement misplaced (loop-statement)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 519.21 | As instruções 'break' e 'continue' só são permitidas em loops. | 'break' and 'continue' statements are allowed only within loops. |
| 550.23 | Instrução '{name1}' usada fora de um loop. | '{name1}' statement used outside a loop. |

## Class-only syntax outside a class (class-usage)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 519.18 | Este tipo de instrução só pode ser usado em um método de classe. | A class statement may only be used inside a class method. |

## Expression types are not compatible (expression-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 519.5 | Os tipos utilizados nesta expressão são incompatíveis | Incompatible type |
| 527.4 | Os tipos das variáveis utilizadas nesta expressão são incompatíveis. | The types of the variables used in this expression are not compatible. |

## Operator not valid for this operand type (operator-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 514.1 | O tipo de variável não é compatível com o operador. | The type of the variable is not compatible with the operator. |
| 514.2 | Não é possível transformar em negativo este tipo de variável. | Cannot negate this type of variable. |
| 514.3 | Não é possível comparar duas variáveis destes tipos. | Cannot compare two variables of those types. |
| 514.4 | Não é possível efetuar uma atribuição com estes tipos. | Cannot make an assignment with those types. |
| 514.5 | O parâmetro de uma cláusula IF deve ser um booleano. | The argument of an IF statement must be a boolean. |
| 514.6 | O argumento de uma instrução WHILE deve ser um valor booleano. | The argument of a WHILE statement must be a boolean. |
| 514.7 | O argumento de uma instrução CASE deve ser um valor booleano. | The argument of a CASE statement must be a boolean. |
| 514.8 | O argumento de uma instrução UNTIL deve ser um valor booleano. | The argument of an UNTIL statement must be a boolean. |
| 514.9 | O parâmetro de um FOR deve ser do tipo numérico. | The argument of a FOR statement must be a numerical. |
| 550.20 | O tipo da variável não é compatível com o operador. | The type of the variable is not compatible with the operator. |

## Variable or array retyped (retyping)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 519.2 | Utilização da variável ^0 de tipo ^1 como uma variável de tipo ^2 | Changing the type of the variable ^0 from type ^1 to type ^2 |
| 520.4 | Alterando o array ^0 do tipo ^1 ao tipo ^2 | Retyping the array ^0 from array of type ^1 to array of type ^2 |
| 520.14 | Alterando a variável ^0 do tipo ^1 ao tipo ^2 | Retyping of the variable ^0 from type ^1 to type ^2 |
| 520.16 | Alterando o array ^0 de tipo ^1 a uma variável de tipo ^2 | Retyping the array ^0 from array of type ^1 to variable of type ^2 |
| 520.17 | Alterando a variável ^0 de tipo ^1 a um array de tipo ^2 | Retyping the variable ^0 from type ^1 to an array of type ^2 |
| 520.18 | Alterando o resultado da função ^0 de tipo ^1 ao tipo ^2 | Retyping the result of the function ^0 from type ^1 to type ^2 |
| 550.6 | Redefinição da variável {name1} de {type1} para {type2}. | Redefinition of variable {name1} from {type1} to {type2}. |
| 550.11 | O tipo não pode ser inferido, {name1} será digitado como um Variant. | Type cannot be inferred, {name1} will be typed as a Variant. |

## Same name declared twice (redefinition)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 520.19 | Redefinição da variável ^0. | Redefinition of variable ^0. |
| 550.9 | Redefinição do parâmetro {name1}. | Redefinition of the parameter {name1}. |
| 550.10 | Redefinição da variável {name1}. | Redefinition of variable {name1}. |
| 550.22 | '{name1}' está duplicado. | Duplicate identifier '{name1}'. |

## Variable or parameter not explicitly declared (missing-declaration)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 536.1 | A variável ^0 não foi declarada explicitamente nos métodos de compilação (Compiler...). | The variable ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.2 | O parâmetro ^0 não foi declarado explicitamente nos métodos de compilação (Compiler...). | The parameter ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.5 | Uma variável protegida ou privada não foi declarada explicitamente nos métodos de compilação (Compiler...). | A protected or private variable has not been explicitly declared in the typing methods (Compiler...). |
| 536.6 | A variável ^0 não é declarada. | The variable ^0 has not been explicitly declared. |
| 536.7 | O parâmetro ^0 não é declarado. | The parameter ^0 has not been explicitly declared. |
| 550.1 | A variável local {name1} não é declarada. | The local variable {name1} is not declared. |

## Unknown or invalid type (unknown-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 520.11 | Impossível determinar o tipo de ^0 | The type of ^0 is unknown |
| 520.13 | O tipo de ^0 é incorreto | The type of ^0 is not valid |
| 527.14 | O tipo não pode ser inferido | Type cannot be inferred |
| 550.4 | A classe {name1} é desconhecida. | The class {name1} is unknown. |

## Invalid or duplicate constant (invalid-constant)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 518.11 | A constante ^0 foi redefinida. | Constant ^0 redefined |
| 527.3 | Tipo de constante incorreto : ^0 | Invalid constant type : ^0 |

## Field, table or subtable used where not allowed (field-use)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 527.10 | Não se esperava um campo. | Did not expect a field. |
| 527.11 | Não se esperava uma tabela. | Did not expect a table. |
| 527.12 | Não se esperava uma sub-tabela. | Did not expect a subtable. |
| 529.2 | Tabela desconhecida | Unknown table |
| 529.3 | Campo desconhecido | Unknown field |
| 529.13 | Uso incorreto de um campo | Incorrect usage of a field |
| 529.14 | Não se esperava uma sub-tabela. | Did not expect a subtable |
| 530.12 | Não se esperava uma sub-tabela. | Did not expect a subtable |
| 534.1 | Não se esperava uma sub-tabela. | Did not expect a subtable. |
| 550.5 | A tabela {name1} é desconhecida. | The table {name1} is unknown. |

## Array misuse or dimension mismatch (array)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 520.6 | Mudando o número de dimensões de um array | Changing the number of dimensions of an array |
| 520.15 | Declarando um array sem dimensões | Declaring an array without dimensions |
| 524.3 | Um array não pode ser um parâmetro. | An array can not be a parameter. |
| 524.4 | Um array deve ser uma variável global. | An array must be a global variable. |
| 524.7 | O parâmetro esperado era um array e não um elemento de um array. | The expected parameter was an array and not an element of an array. |
| 529.1 | A variável ^0 não é um array. | The variable ^0 is not an array. |
| 529.5 | O índice do array não é numérico. | The array index is not a number. |
| 529.6 | O índice do parâmetro genérico ${} não é numérico. | The index of the generic parameter ${} is not a number. |
| 529.9 | Uso incorreto dos índices de cadeia | Incorrect usage of string index |
| 534.6 | O número de dimensões do array utilizado nesta expressão é incorreto. | The number of dimensions of the array used in this expression is incorrect. |
| 534.8 | Não é possível usar um Blob neste comando, o tipo “array Blob” não existe. | Cannot use a Blob in this command, the type array of Blob does not exist. |

## Pointer misuse (pointer)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 518.1 | Uso de ponteiro(s) como parâmetro(s) de COPY ARRAY | Pointer in COPY ARRAY |
| 518.2 | Uso de ponteiro(s) como parâmetro(s) de  SELECTION TO ARRAY | Pointer in SELECTION TO ARRAY |
| 518.3 | Uso de ponteiro(s) como parâmetro(s) de LIST TO ARRAY | Pointer in LIST TO ARRAY |
| 518.4 | Uso de ponteiro(s) como parâmetro(s) de ARRAY TO LIST | Pointer in ARRAY TO LIST |
| 518.5 | Uso de ponteiro(s) em uma declaração de array | Pointer in an array declaration |
| 518.6 | Uso de ponteiro(s) como parâmetro(s) de ARRAY TO SELECTION | Pointer in ARRAY TO SELECTION |
| 518.10 | Uso de ponteiro(s) como parâmetro(s) de DISTINCT VALUES | Pointer in DISTINCT VALUES |
| 527.8 | Tentando dereferenciar uma variável que não é de tipo ponteiro. | Trying to dereference a variable which is not of type Pointer. |
| 529.8 | A expressão referenciada pelo ponteiro é incorreta. | Pointer to an incorrect expression |
| 529.12 | O resultado da função não é um ponteiro. | The result of the function is not a pointer. |

## Wrong command or method parameters (command-params)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 524.1 | Este comando requer ao menos um parâmetro. | This 4D command requires at least one parameter. |
| 524.2 | Este comando não requer nenhum parâmetro. | This 4D command does not require any parameters. |
| 524.8 | Esta função foi chamada como um procedimiento. | This function has been called as a procedure. |
| 527.13 | Um dos parâmetros de COPY ARRAY é uma variável. | One of the parameters in COPY ARRAY is a variable. |
| 529.10 | Este método não espera um parâmetro. | This command does not expect a parameter. |
| 529.11 | ^0 não pode ser passado como parâmetro a este método. | ^0 cannot be passed as a parameter to that method. |
| 530.8 | Este valor não pode ser passado como um parâmetro a este método ou comando. | This value cannot be passed as a parameter to this method or command. |
| 530.10 | Faltam parâmetros a este comando de plug-in. | Not enough parameters were passed to this plug-in command. |
| 530.11 | Foram passados muitos parâmetros a este comando de plug-in. | Too many parameters were passed to this plug-in command. |
| 533.4 | Falta um parâmetro na chamada ao comando de plug-in. | Missing parameter in the plug-in procedure call. |
| 534.3 | Foram passados muitos parâmetros a este método. | Too many parameters have been passed to this method. |
| 534.5 | Faltam parâmetros. | Missing parameters. |
| 550.12 | A função {name1} recebeu muitos parâmetros. | The function {name1} received too many parameters. |
| 550.13 | A função {name1} tem parâmetros ausentes. | The function {name1} has missing parameters. |
| 550.18 | {name1} recebeu muitos parâmetros. | {name1} received too many parameters. |
| 550.19 | {name1} tem parâmetros ausentes. | {name1} has missing parameters. |

## Callee is not a command or method (call-not-found)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 519.16 | Chamada inválida. Não uma função, comando, função de membro ou método. | Invalid call. Not a function, command, member function, or method. |
| 519.17 | Tentando chamar a variável/campo/parâmetro {0} como uma função ou método. | Trying to call the variable/field/parameter {0} like a function or method. |
| 524.5 | A variável ^0 não é um método. | The variable ^0 is not a method. |
| 524.6 | O método ^0 não é uma variável. | The method ^0 is not a variable. |
| 529.4 | O método ^0 é desconhecido. | The method ^0 is unknown. |
| 530.4 | Comando 4D desconocido. | Unknown 4D command. |

## Caller and callee disagree about a parameter type (parameter-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 519.6 | Utilização do parâmetro ^0 de tipo ^1 como uma variável de tipo ^2 | Changing the type of the parameter ^0 from type ^1 to type ^2 |
| 527.5 | O tipo de parâmetro ^0 é diferente no método e na chamada. | The type of the parameter ^0 is different in the calling and in the called method. |
| 527.7 | Conflito de tipo de parâmetro genérico. Ele já pode ter sido declarado em um método Compiler_ com um tipo diferente. | Generic parameter type conflict. It may already have been  declared in a Compiler_ method with a different type. |
| 527.15 | Conflito de tipo no parâmetro ^0. O tipo já pode ser declarado em um método Compiler_. | Conflict type of parameter ^0. It might already be declared in Compiler_ method. |
| 530.6 | Conflito de tipo de parâmetro. | Parameter type conflict. |
| 534.4 | Não é possível definir o tipo do parâmetro $^0  | The parameter $^0 could not be typed. |
| 534.7 | Não é possível definir o tipo da variável ^0. | The variable ^0 could not be typed. |
| 550.15 | Pelo menos um tipo de parâmetro não corresponde ao(s) protótipo(s) da função "{name1}". | At least one parameter type does not match the prototype(s) of the function "{name1}". |
| 550.16 | O parâmetro {name1} deve ser declarado no protótipo. | The parameter {name1} should be declared in the prototype. |

## Function result type or usage conflict (function-result)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 519.19 | Um construtor de classe não tem resultados. | A class constructor have no result. |
| 527.6 | Conflito de tipo para o resultado da função | Function result type conflict |
| 530.1 | O resultado da função não é compatível com a expressão. | The result of the function is not compatible with the expression. |
| 530.7 | Conflito de tipo sobre o resultado da função | Function result type conflict. |
| 530.9 | O resultado desta função não pode ser passado como um parâmetro a este método ou comando. | The result of this function cannot be passed as a parameter to this method or command. |

## Implicit typing assumption (implicit-cast)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 533.1 | Pressupõe que o valor será texto. | Assumes that the value is an alphanumeric expression. |
| 533.2 | O ponteiro utilizado neste método deve se referir a um inteiro, um inteiro longo ou um real. | Assumes that the string index is numeric. |
| 533.3 | Um índice de array deve ser um inteiro, um inteiro longo ou um real. | Assumes that the array index is of type real. |

## Name collision between method, variable, form or namespace (name-collision)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 300.1 | *** Erros e advertências gerais *** | *** General errors and warnings *** |
| 300.2 | O namespace {name} não é exclusivo. | The namespace {name} is not unique. |
| 519.8 | Um método e uma variável tem o mesmo nome: ^0 | A method and a variable have the same name : ^0 |
| 519.9 | Um comando de plug-in e uma variável tem o mesmo nome: ^0 | A plug-in command and a variable have the same name : ^0 |
| 519.10 | Dois métodos tem o mesmo nome: ^0 | Two methods have the same name : ^0 |
| 519.11 | Uma função e uma variável do formulário ^1  tem o mesmo nome: ^0  | The name of the function ^0 is also the name of a variable in the form ^1. |

## Plug-in command or plug-in definition problem (plugin)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 519.13 | O comando de plug-in ^0 não está definido corretamente. | The plug-in command ^0 does not seem to be correctly defined. |
| 525.1 | Não é possível encontrar o comando de plug-in ^0. | Cannot find the plug-in command ^0. |
| 525.2 | Não é possível substituir o banco original. | The original file cannot be replaced. |
| 525.3 | Senha do Desenhista: | Designer password: |
| 525.4 | Não é possível encontrar o plug-in ^0. | Cannot find the plug-in ^0. |
| 525.5 | Não é possível encontrar o plug-in cujo número é ^0. | Cannot find the plug-in whose number is ^0. |
| 525.6 | O plug-in ^0 não está na pasta MAC4DX. | The plug-in command ^0 is not in the MAC4DX folder. |
| 525.7 | O plug-in ^0 não está na pasta WIN4DX. | The plug-in command ^0 is not in the WIN4DX folder. |
| 525.8 | Não é possível encontrar o comando de plug-in ^0. Deseja selecionar outro plug-in? | Cannot find the plug-in command ^0. Do you want to localize another plug-in? |
| 525.9 | Não é possível encontrar o plug-in ^0. Deseja localizar o plug-in? | Cannot find the plug-in ^0. Do you want to localize the plug-in? |
| 525.10 | Não é possível encontrar o plug-in cujo número é ^0. Deseja localizar o plug-in? | Cannot find the plug-in whose number is ^0. Do you want to localize the plug-in? |
| 530.2 | O comando de plug-in ^0 não está definido corretamente. | The plug-in command ^0 does not seem to be correctly defined. |

## Thread-safety restriction (thread-safe)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 529.19 | Não é possível usar uma variável interprocesso em um método declarado como thread-safe. | Cannot use interprocess variable '^0' from a method declared as thread-safe. |
| 529.20 | Não é possível chamar um plugin desde um método declarado como thread-safe. | Cannot call this plugin's method from a method declared as thread-safe. |
| 529.21 | Não é possível usar SQL desde um método declarado como thread-safe. | Cannot use SQL from a method declared as thread-safe. |
| 529.22 | Não é possível chamar o comando '^0' desde um método declarado como thread-safe. | Cannot call command '^0' from a method declared as thread-safe. |
| 529.23 | O método '^0' não é thread-safe e por isso não pode ser chamado desde um método declarado como thread-safe. | Cannot call non-thread-safe method '^0' from a method declared as thread-safe. |
| 529.24 | O trigger para ^0 não é thread-safe e por isso não pode ser chamado desde um método declarado como thread-safe. | Cannot call non-thread-safe trigger on ^0 from a method declared as thread-safe. |
| 529.25 | Não é possível usar a variável interprocesso '^0' no código SQL dentro um método declarado thread-safe. | Cannot use interprocess variable '^0' from SQL code inside method declared thread-safe. |
| 529.26 | Não é possível chamar ao método  '^0' que não é thread-safe no código SQL dentro método declarado thread-safe. | Cannot call non-thread-safe method '^0' from SQL code inside method declared thread-safe. |
| 529.27 | O método '^0' deve ser thread-safe para thread para essa finalidade. | Method '^0' must be thread-safe for this usage. |

## Component compilation / unicode / duplicate method (component)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 529.15 | O componente '^1' deve estar compilado (método '^0') | The component '^1' must be compiled (method '^0') |
| 529.16 | O componente '^1' e o banco de destino devem ter a mesma codificação Unicode (método '^0') | The component '^1' and the host database must be in the same unicode mode (method '^0') |
| 529.17 | O método ‘^0’ está neutralizando um método de mesmo nome no componente ‘^1’. | The method ‘^0’ overrides a method with the same name in component ‘^1’. |
| 529.18 | O método ‘^0’ do componente ‘^1’ existe também no componente ‘^2’. | The method ‘^0’ from component ‘^1’ is also defined in component ‘^2’. |

## Form-related compiler diagnostic (form)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 518.9 | Um botão com ação automática não tem nome no formulário ^0 | An automatic action button does not have a name in form ^0. |
| 519.12 | Conflito de tipos para a variável ^0 no formulário ^1 | Retyping the variable ^0 in the form ^1 |
| 534.2 | O formulário ^0 está danificado. | The form ^0 is damaged. |

## Method, local variable or expression is too large/complex (method-size)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 519.7 | Este método excede 32 KB. | This method exceeds 32 K. |
| 528.1 | O tamanho total das variáveis locais excede 32 KB, é atualmente de : ^0 bytes. | Total size of local variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.2 | O tamanho total das variáveis de processo excede 32 KB, é atualmente: ^0 bytes. | Total size of process variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.3 | O tamanho do método excede 32 KB. | Method size exceeds 32 Kb. |
| 528.6 | O tamanho total das variáveis interprocesso excede 32 KB, é atualmente de: ^0 bytes. | Total size of interprocess variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 529.7 | A expressão é muito complexa. | Expression is too complex. |
| 530.5 | O método é muito complexo. | Method is too complex. |

## Internal compiler error or damaged method (internal)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 528.4 | Erro interno nº  | Internal error #  |
| 528.5 | O método não pode ser compilado porque contém um erro. | The method could not be compiled because it contains an error. |
| 528.7 | ^0:<Método Privado #^1> | ^0:<Private Method #^1> |
| 530.3 | O método original está danificado. | The original method is damaged. |

## Object syntax checker diagnostic (object-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 550.2 | A função ou propriedade {name1} é incompatível com o tipo {name2}. | The function or property {name1} does not exist on type {name2}. |
| 550.3 | A função ou propriedade {name1} não é esperada. | A function or property {name1} is unexpected. |
| 550.7 | Erro de sintaxe na declaração dos parâmetros. | Syntax error in the parameters declaration. |
| 550.8 | A declaração variável deve estar no primeiro nível. | Variable declaration must be in the first level. |
| 550.14 | Não é possível converter {type1} em {type2}. | Impossible to cast {type1} to {type2}. |
| 550.17 | A propriedade {name1} é inesperada. | The property {name1} is unexpected. |
| 550.21 | {name1} não é permitido. | {name1} is not allowed. |
| 550.25 | A propriedade '{name1}' é duplicada no objeto literal. | Duplicate property '{name1}' in object literal. |
| 550.26 | Propriedade não declarada '{name1}' usada. | Undeclared property '{name1}' used. |
| 550.27 | A instrução '{name1}()' requer apenas uma expressão. | Keyword '{name1}()' expects a single expression. |
| 550.28 | A palavra-chave '{name1}' só pode ser usada dentro de um método. | Keyword '{name1}' can only be used within a method. |
| 550.29 | Várias atribuições não permitidas na declaração de variável. | Multiple assignments not allowed in variable declaration. |
| 550.30 | Várias expressões não permitidas na declaração de variável. | Multiple expressions not allowed in variable declaration. |
| 550.31 | The member '{name1}' is not ecma compliant. *(English fallback)* | The member '{name1}' is not ecma compliant. |

## Deprecated syntax or command (deprecated)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 518.7 | Não é recomendável utilizar a função Undefined. | Using the function Undefined is not advised. |
| 551.1 | O comando '{name1}' está obsoleto. | The command '{name1}' is deprecated. |
| 551.2 | A diretiva de gravação '{name1}' foi preterida. É melhor usar a palavra-chave 'var' com o tipo correspondente. | The typing directive '{name1}' is deprecated. Better use the 'var' keyword with corresponding type. |
| 551.3 | A diretiva de digitação de parâmetro '{name1}' foi preterida. É melhor usar a palavra-chave '#DECLARE'. | The parameter typing directive '{name1}' is deprecated. Better use the '#DECLARE' keyword. |
| 551.4 | A constante '{name1}' está obsoleta. | The constant '{name1}' is deprecated. |

## Method is password-protected (protected-method)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 518.8 | Este método está protegido por uma senha. | This method is protected by a password. |

## String length or maximum length problem (string-length)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 520.5 | Alterando o comprimento máximo de uma cadeia de caracteres | Changing the maximum length of a string |
| 527.1 | O comprimento de uma cadeia não pode ser superior a 255 caracteres. | The length of a string cannot be greater than 255 characters. |

## DISTINCT VALUES selector/result type (selector)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 536.3 | O comando DISTINCT VALUES só pode ser usado com campos alfanuméricos. | DISTINCT VALUES can only be used on indexed Alphanumeric fields. |
| 536.4 | O array de destino de DISTINCT VALUES deve ser de tipo Alfa ou Texto. | The destination array of DISTINCT VALUES must be of type String or Text. |

## Value out of range or not representable (invalid-value)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 534.9 | O número de bits no operador bitwise deve ser entre 0 e 31. | Bit number in bitwise operator must be between 0 and 31. |
| 534.10 | Este valor real não é tomado como um inteiro. | This real value doesn't fit as an integer. |

## Variable used across method/form scope (declaration-scope)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 520.12 | Esta variável é usada no método ^0 | This variable is used in the method ^0 |

## Compiler build/environment or packaging error (build-environment)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (pt) | English source |
|---|---|---|
| 516.1 | Não é possível abrir um arquivo temporário. | Cannot open a temporary file. |
| 516.2 | Os recursos de 4D Compiler estão danificados. | The resources of 4D Compiler are damaged. |
| 516.3 | Memória saturada | Memory overflow |
| 516.4 | Não é possível escrever no arquivo de destino. | Cannot write into the destination file. |
| 516.5 | Não é possível abrir o arquivo de destino. | Cannot open the destination file. |
| 516.6 | Não é possível abrir o banco de dados a compilar. | Cannot open the original database. |
| 516.7 | Não é possível abrir a aplicação 4D Volume Desktop. | Cannot open the 4D Volume Desktop application. |
| 516.8 | O banco de dados a compilar está danificado. | The original database is damaged. |
| 516.9 | A lista das variáveis de sistema está danificada. | The list of the System Variables is damaged. |
| 516.10 | Não é possível encontrar o banco de dados a compilar. | Cannot find the original database. |
| 516.11 | O projeto não é válido. | The project is not valid. |
| 516.12 | Um dos formulários é muito grande para ser processado. | One of the forms is too large to be processed. |
| 516.13 | O banco de dados de destino já está aberto por outra aplicação. | The destination database is already open from another application. |
| 516.14 | O arquivo de erros já está aberto por outra aplicação. | The error file must not be open. |
| 516.15 | A tabela de símbolos já está aberta em outra aplicação. | The symbol table must not be open. |
| 516.16 | O arquivo de tipos já está aberto em outra aplicação. | The typing file must not be open. |
| 516.17 | Um dos arquivo tem um nome muito longo. 4D Compiler o reduzirá. | The name of one of the files is too long. 4D Compiler will truncate it. |
| 516.18 | 4D Compiler versão 6 não pode compilar bancos de dados em 4th Dimension versão 3. | 4D Compiler version 6 cannot compile 4th Dimension version 3 databases. |
| 516.19 | 4D Compiler não pode compilar bancos de dados 4D First. | 4D Compiler cannot compile a 4D First database. |
| 516.20 | 4D Compiler versão 6.8 não pode compilar banco de dados em 4th Dimension versão 6.7 ou anteriores. | 4D Compiler version 6.8 cannot compile 4th Dimension version 6.7 or older databases. |
| 516.21 | Um ou vários arquivo(s) faltam ou estão danificados. | One or several file(s) are missing or damaged. |
| 516.22 | A estrutura do seu banco de dados é incorreta. Um componente deve estar danificado. | Your database structure is invalid. A component must be damaged. |
| 516.23 | Um componente instalado em seu banco de dados é muito velho. | A component installed in your database is too old. |
| 516.24 | A versão de 4D Compiler é muito velha para abrir um componente do banco de dados. | The version of 4D Compiler is too old to open a database component. |
| 516.25 | Não é possível compilar um banco não unicode para 64 bits. | Cannot compile a non unicode database for 64-bit processors. |
| 538.1 | O banco de dados contém mais de 32 KB de variáveis de proceso : ^0 bytes. | The database contains more than 32 Kb of process variables : ^0 bytes. |
| 538.2 | O banco de dados contém mais de 32 KB de variáveis interproceso : ^0 bytes. | The database contains more than 32 Kb of interprocess variables : ^0 bytes. |
| 538.3 | Faltam um ou mais parâmetros opcionais na chamada a este comando. | One or more optional parameters are missing in the call to this command. |
| 538.4 | É usado um comando do arquivo ^0, mas não tem definição para um dos processadores escolhidos. | A plug-in command defined in the ^0 file is used, but not defined for one of the target processors. |
| 538.5 | Um comando definido no arquivo Proc.ext ou na estrutura é usado para uma compilação Windows. | A plug-in command defined in the Proc.ext file or in the structure is used for a compilation aimed at Windows. |
| 538.6 |  *(English fallback)* |  |
| 538.7 | Não foi encontrado um número de licença 4D Volume Desktop. | No 4D Volume Desktop license number has been found. |
| 539.1 | 4D Volume Desktop a integrar | 4D Volume Desktop to merge with |
| 539.2 | DISTRIB *(English fallback)* | DISTRIB |
| 539.3 | A aplicação executável deve ser cópiada em uma pasta. Será usada a pasta ^0. | The Database Executable Application must be in a folder. The ^0 folder will be used. |
| 539.4 | Não é possível utilizar esta pasta. | The folder for the merged database is not usable. |
| 540.1 | 4D Volume Desktop está danificado. | 4D Volume Desktop is damaged. |
| 540.2 |  *(English fallback)* |  |
| 540.3 | O arquivo de erros e o arquivo de estrutura tem o mesmo nome. | The error file and the source database have the same name. |
| 540.4 | O arquivo de símbolos e o arquivo de estrutura tem o mesmo nome. | The symbol file and the source database have the same name. |
| 540.5 | O arquivo de tipos e o arquivo de estrutura tem o mesmo nome. | The typing file and the source database have the same name. |
| 541.1 | Utilize outra cópia de 4D Volume Desktop | Use another copy of 4D Volume Desktop |
| 541.2 |  *(English fallback)* |  |
| 541.3 | Renomeie o arquivo de erros no projeto. | Rename the error file in the project. |
| 541.4 | Renomeie o arquivo de símbolos no projeto. | Rename the symbol file in the project. |
| 541.5 | Renomeie o arquivo de tipos no projeto. | Rename the typing file in the project. |
| 543.1 | ASINTPPC.DLL *(English fallback)* | ASINTPPC.DLL |
| 543.2 | ASIPORT.RSR *(English fallback)* | ASIPORT.RSR |
| 544.1 | ASIFONT.FON *(English fallback)* | ASIFONT.FON |
| 544.2 | ASIFONT.MAP *(English fallback)* | ASIFONT.MAP |
| 602.1 |  *(English fallback)* |  |
| 602.2 |  *(English fallback)* |  |
| 602.3 |  *(English fallback)* |  |
| 602.4 |  *(English fallback)* |  |
| 602.5 | Impossível encontrar 4D Volume Desktop | Impossible to find 4D Volume Desktop |
| 602.6 | Ocorreu um problema enquanto se copiava 4D Volume Desktop. | A problem occured while copying 4D Volume Desktop. |
| 602.7 | Não é possível criar um exectuável para Windows en MacOS. | You cannot merge a database for Windows on MacOS. |
| 602.8 | Não é possível criar um executável para MacOS em Windows. | You cannot merge a database for MacOS on Windows. |
| 602.9 | Ocorreu um problema enquanto se copiava um dos arquivos de 4D Volume Desktop. | A problem occured while copying one of the files of 4D Volume Desktop. |
| 602.10 | Sua versão de 4D Volume Desktop é muito velha. | Your version of 4D Volume Desktop is too old. |
| 603.1 |  *(English fallback)* |  |
| 603.2 |  *(English fallback)* |  |
| 603.3 |  *(English fallback)* |  |
| 603.4 |  *(English fallback)* |  |
| 603.5 | Selecione 4D Volume Desktop de novo. | Select a 4D Volume Desktop application again. |
| 603.6 | Assegure-se de ter suficiente espaço em disco rígido. Também de que sua aplicação 4D Volume Desktop não está danificada. | Make sure that you have enough room on your hard disk. Also, make sure that your 4D Volume Desktop application is not damaged. |
| 603.7 |  *(English fallback)* |  |
| 603.8 |  *(English fallback)* |  |
| 603.9 | Por favor, reinstale 4D Volume Desktop. | Please reinstall 4D Volume Desktop. |
| 603.10 | Sua versão de 4D Volume Desktop é muito antiga. | Please use a newer 4D Volume Desktop. |

