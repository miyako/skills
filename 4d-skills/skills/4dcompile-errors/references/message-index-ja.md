# Compiler message index — ja

Generated from `references/messages.json`. IDs are `<group>.<unit>`. Use `4dcompile-errors lookup --id <id>` for the repair procedure. Texts are the compiler's XLIFF templates; placeholders such as `^0` are filled in by 4D at runtime.

## Syntax error / unexpected token (general-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 519.1 | シンタックスエラー | Syntax error |
| 519.14 | 下位互換性シンタックスエラーです。このメソッドはより新しいバージョンの4Dでトークナイズドされました。この行が正しいのであれば、メソッドを開いて再トークナイズド(CTRL-Enter)してください。 | Backward Compatibility Syntax Error. This method was tokenized with a newer version of 4D. Please open method and retokenize (CTRL-Enter) if you believe line to be correct. |
| 519.15 | オブジェクトシンタックスが無効です。 | Object syntax is not valid. |
| 527.9 | 演算子 ^0 は不要です。 | Did not expect the operator ^0. |
| 560.1 | シンタックスエラー | Syntax error |

## Required token missing (missing-token)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 520.1 | 変数が必要です。 | Variable expected |
| 520.2 | 閉じる“}”が必要です。 | Closing curly bracket } expected |
| 520.3 | セミコロン“;”が必要です。 | Semicolon ; expected  |
| 520.7 | フィールドが必要です。 | Field expected |
| 520.8 | 変数が必要です。 | Variable expected |
| 520.9 | 開く“{”が必要です。 | Opening curly bracket expected |
| 520.10 | 定数番号が必要です。 | Constant number expected |
| 526.1 | 開く ( が必要です。 | Opening parenthesis ( expected. |
| 526.2 | 閉じる ) が必要です。 | Closing parenthesis ) expected. |
| 526.3 | 閉じる文字参照記号 ]] が多すぎます。 | Too many closing character reference symbols. |
| 526.4 | 開く文字参照記号 [[ が多すぎます。 | Too many opening character reference symbols. |
| 526.5 | 閉じる } が多すぎます。  | Too many closing curly brackets (}). |
| 526.6 | 開く { が多すぎます。 | Too many opening curly brackets ({). |
| 527.2 | 数値が必要です。 | Number expected |
| 560.2 | トレーラーがありません | Missing trailer |
| 560.7 | カッコがありません | Missing parenthesis |

## Unbalanced block / loop keyword (block-structure)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 560.3 | If (End if なし) | if without end if |
| 560.4 | 不正なループです | Malformed loop |
| 560.6 | Case of (End case なし) | case of without end case |
| 560.8 | Try (End try なし) | Try without End try |

## Expression missing (missing-expression)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 560.5 | 式がありません | Missing expression |

## Declaration not at the start of the method (declaration-position)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 560.9 | {0}がメソッドの最初の実行可能行でなければなりません。 | {0} must be the first executable line of the method. |

## Loop control statement misplaced (loop-statement)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 519.21 | 'break'および'continue'ステートメントはループ内でのみ使用することができます。 | 'break' and 'continue' statements are allowed only within loops. |
| 550.23 | '{name1}'ステートメントのループの外での使用 | '{name1}' statement used outside a loop. |

## Class-only syntax outside a class (class-usage)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 519.18 | クラス宣言は、クラスメソッドの内部でのみ使用可能です。 | A class statement may only be used inside a class method. |

## Expression types are not compatible (expression-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 519.5 | タイプが一致しません。 | Incompatible type |
| 527.4 | この式で使用されている変数のタイプに互換性がありません。 | The types of the variables used in this expression are not compatible. |

## Operator not valid for this operand type (operator-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 514.1 | 演算と変数のタイプが一致しません。 | The type of the variable is not compatible with the operator. |
| 514.2 | この変数タイプにマイナス (-) 符号をつけることはできません。 | Cannot negate this type of variable. |
| 514.3 | 変数のタイプが異なるため比較できません。 | Cannot compare two variables of those types. |
| 514.4 | 変数のタイプが異なるため代入できません。 | Cannot make an assignment with those types. |
| 514.5 | Ifステートメントの判定結果はブール型でなければなりません。 | The argument of an IF statement must be a boolean. |
| 514.6 | WHILEステートメントの判定結果はブール型でなければなりません。 | The argument of a WHILE statement must be a boolean. |
| 514.7 | CASEステートメントの判定結果はブール型でなければなりません。 | The argument of a CASE statement must be a boolean. |
| 514.8 | UNTILステートメントの判定結果はブール型でなければなりません。 | The argument of an UNTIL statement must be a boolean. |
| 514.9 | FORステートメントの引数は数値型でなければなりません。 | The argument of a FOR statement must be a numerical. |
| 550.20 | 変数の型が演算子と互換性がありません。 | The type of the variable is not compatible with the operator. |

## Variable or array retyped (retyping)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 519.2 | 変数“^0”のタイプは ^1 から ^2 に変更できません。 | Changing the type of the variable ^0 from type ^1 to type ^2 |
| 520.4 | 配列 ^0 のタイプを ^1 から ^2 に変更できません。 | Retyping the array ^0 from array of type ^1 to array of type ^2 |
| 520.14 | 変数 ^0 のタイプを ^1 から ^2 に変更できません。 | Retyping of the variable ^0 from type ^1 to type ^2 |
| 520.16 | 配列 ^0 は ^1 タイプの配列から ^2 タイプの変数に変更できません。 | Retyping the array ^0 from array of type ^1 to variable of type ^2 |
| 520.17 | 変数 ^0 は ^1 タイプから ^2 タイプの配列に変更できません。 | Retyping the variable ^0 from type ^1 to an array of type ^2 |
| 520.18 | 関数 ^0 の戻り値は、^1 タイプから ^2 タイプに変更できません。 | Retyping the result of the function ^0 from type ^1 to type ^2 |
| 550.6 | {name1} 変数が{type1}から{type2}へと再定義されています。 | Redefinition of variable {name1} from {type1} to {type2}. |
| 550.11 | 型を推定できません、{name1}はバリアント型に指定されます。 | Type cannot be inferred, {name1} will be typed as a Variant. |

## Same name declared twice (redefinition)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 520.19 | 変数 ^0 の再定義 | Redefinition of variable ^0. |
| 550.9 | 引数{name1}の再定義 | Redefinition of the parameter {name1}. |
| 550.10 | 変数{name1}の再定義 | Redefinition of variable {name1}. |
| 550.22 | 重複した識別子 '{name1}' | Duplicate identifier '{name1}'. |

## Variable or parameter not explicitly declared (missing-declaration)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 536.1 | 変数 ^0 がメソッド (Compiler...) の中で明確に定義されていません。 | The variable ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.2 | パラメーター ^0 がメソッド (Compiler...) の中で明確に定義されていません。 | The parameter ^0 has not been explicitly declared in the typing methods (Compiler...). |
| 536.5 | ProtectedまたはPrivateの変数が、Compilerメソッドで明示的に定義されていません。 | A protected or private variable has not been explicitly declared in the typing methods (Compiler...). |
| 536.6 | 変数 ^0 が明示的に定義されていません。 | The variable ^0 has not been explicitly declared. |
| 536.7 | パラメーター ^0 が明示的に定義されていません。 | The parameter ^0 has not been explicitly declared. |
| 550.1 | ローカル変数{name1} が宣言されていません。 | The local variable {name1} is not declared. |

## Unknown or invalid type (unknown-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 520.11 | ^0 のタイプが不明です。 | The type of ^0 is unknown |
| 520.13 | ^0 のタイプが無効です。 | The type of ^0 is not valid |
| 527.14 | 型を推定することができません | Type cannot be inferred |
| 550.4 | {name1} クラスは未知のクラスです。 | The class {name1} is unknown. |

## Invalid or duplicate constant (invalid-constant)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 518.11 | 定数 ^0 が再定義されています。 | Constant ^0 redefined |
| 527.3 | 定数のタイプが無効です：^0 | Invalid constant type : ^0 |

## Field, table or subtable used where not allowed (field-use)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 527.10 | フィールドは不要です。 | Did not expect a field. |
| 527.11 | テーブルは不要です。 | Did not expect a table. |
| 527.12 | サブテーブルは不要です。 | Did not expect a subtable. |
| 529.2 | 不明なテーブルです。 | Unknown table |
| 529.3 | 不明なフィールドです。 | Unknown field |
| 529.13 | フィールドの使い方に誤りがあります。 | Incorrect usage of a field |
| 529.14 | サブテーブルは必要ではありません。 | Did not expect a subtable |
| 530.12 | サブテーブルは必要ありません。 | Did not expect a subtable |
| 534.1 | サブテーブルは必要ありません。 | Did not expect a subtable. |
| 550.5 | {name1} テーブルは未知のテーブルです。 | The table {name1} is unknown. |

## Array misuse or dimension mismatch (array)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 520.6 | 配列の次元数は変更できません。 | Changing the number of dimensions of an array |
| 520.15 | 配列定義コマンドに次元数がありません。 | Declaring an array without dimensions |
| 524.3 | 配列をパラメーターにすることはできません。 | An array can not be a parameter. |
| 524.4 | 配列はグローバル変数でなければなりません。 | An array must be a global variable. |
| 524.7 | パラメーターには配列要素ではなく、配列を指定してください。 | The expected parameter was an array and not an element of an array. |
| 529.1 | 変数 ^0 は配列ではありません。 | The variable ^0 is not an array. |
| 529.5 | 配列のインデックスが数値ではありません。 | The array index is not a number. |
| 529.6 | 汎用引数 ${} のインデックスが数値ではありません。 | The index of the generic parameter ${} is not a number. |
| 529.9 | 文字列インデックスの使い方に誤りがあります。 | Incorrect usage of string index |
| 534.6 | この式で使われている配列の次元数が正しくありません。 | The number of dimensions of the array used in this expression is incorrect. |
| 534.8 | このコマンドでBLOBは使えません、BLOB型の配列は存在しません。 | Cannot use a Blob in this command, the type array of Blob does not exist. |

## Pointer misuse (pointer)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 518.1 | COPY ARRAYコマンド中にポインターが存在します。 | Pointer in COPY ARRAY |
| 518.2 | SELECTION TO ARRAYコマンド中にポインターが存在します。 | Pointer in SELECTION TO ARRAY |
| 518.3 | LIST TO ARRAYコマンド中にポインターが存在します。 | Pointer in LIST TO ARRAY |
| 518.4 | ARRAY TO LISTコマンド中にポインターが存在します。 | Pointer in ARRAY TO LIST |
| 518.5 | 配列定義コマンド中にポインターが存在します。 | Pointer in an array declaration |
| 518.6 | ARRAY TO SELECTIONコマンド中にポインターが存在します。 | Pointer in ARRAY TO SELECTION |
| 518.10 | DISTINCT VALUESコマンド中にポインターが存在します。 | Pointer in DISTINCT VALUES |
| 527.8 | ポインター型ではない変数を逆参照しようとしています。 | Trying to dereference a variable which is not of type Pointer. |
| 529.8 | ポインターが間違った式をさしています。 | Pointer to an incorrect expression |
| 529.12 | 関数の結果はポインターではありません。 | The result of the function is not a pointer. |

## Wrong command or method parameters (command-params)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 524.1 | この4Dコマンドには最低でもひとつのパラメーターが必要です。 | This 4D command requires at least one parameter. |
| 524.2 | この4Dコマンドにはパラメーターは不要です。 | This 4D command does not require any parameters. |
| 524.8 | この関数はメソッドとして呼ばれています。 | This function has been called as a procedure. |
| 527.13 | COPY ARRAYコマンドのパラメーターの内のひとつが変数です。 | One of the parameters in COPY ARRAY is a variable. |
| 529.10 | このコマンドにパラメーターは不要です。 | This command does not expect a parameter. |
| 529.11 | ^0 はパラメーターとしてそのメソッドに渡せません。 | ^0 cannot be passed as a parameter to that method. |
| 530.8 | この値をこのメソッドやコマンドにパラメーターとして渡すことはできません。 | This value cannot be passed as a parameter to this method or command. |
| 530.10 | このプラグインコマンドに対するパラメーターが足りません。 | Not enough parameters were passed to this plug-in command. |
| 530.11 | このプラグインコマンドに対するパラメーターが多すぎます。 | Too many parameters were passed to this plug-in command. |
| 533.4 | プラグインの呼び出しで、失われたパラメーターがあります。 | Missing parameter in the plug-in procedure call. |
| 534.3 | このメソッドに渡されるパラメーターが多すぎます。 | Too many parameters have been passed to this method. |
| 534.5 | パラメーターが失われています。 | Missing parameters. |
| 550.12 | {name1}関数が引き受けた引数が多すぎます。 | The function {name1} received too many parameters. |
| 550.13 | {name1}関数の引数が足りません。 | The function {name1} has missing parameters. |
| 550.18 | {name1}が受け取った引数が多すぎます。 | {name1} received too many parameters. |
| 550.19 | {name1}は引数が足りません。 | {name1} has missing parameters. |

## Callee is not a command or method (call-not-found)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 519.16 | 無効な呼び出しです。関数、コマンド、メンバー関数、メソッドのいずれでもありません。 | Invalid call. Not a function, command, member function, or method. |
| 519.17 | 変数/フィールド/引数{0}を関数あるいはメソッドのように呼び出そうとしています。 | Trying to call the variable/field/parameter {0} like a function or method. |
| 524.5 | 変数 ^0 はメソッドではありません。 | The variable ^0 is not a method. |
| 524.6 | メソッド ^0 は変数ではありません。 | The method ^0 is not a variable. |
| 529.4 | メソッド ^0 が不明です。 | The method ^0 is unknown. |
| 530.4 | 不明な4Dコマンドです。 | Unknown 4D command. |

## Caller and callee disagree about a parameter type (parameter-type)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 519.6 | パラメーター“^0”のタイプは ^1 から ^2 に変更できません。 | Changing the type of the parameter ^0 from type ^1 to type ^2 |
| 527.5 | パラメーター ^0 のタイプが呼ぶ側のメソッドと呼ばれる側のメソッドで一致していません。 | The type of the parameter ^0 is different in the calling and in the called method. |
| 527.7 | 汎用パラメーターのタイプが矛盾しています。Compiler_メソッド内で既に異なる型として宣言されている可能性があります。 | Generic parameter type conflict. It may already have been  declared in a Compiler_ method with a different type. |
| 527.15 | 引数 ^0 の型コンフリクト。Compiler_メソッド内にて既に宣言されているかもしれません。 | Conflict type of parameter ^0. It might already be declared in Compiler_ method. |
| 530.6 | パラメーターのタイプが矛盾しています。 | Parameter type conflict. |
| 534.4 | パラメーター $^0 のタイプを指定できませんでした。 | The parameter $^0 could not be typed. |
| 534.7 | 変数 ^0 のタイプを指定できませんでした。 | The variable ^0 could not be typed. |
| 550.15 | 少なくとも1つの引数の型が、"{name1}"関数のプロトタイプと合致しません。 | At least one parameter type does not match the prototype(s) of the function "{name1}". |
| 550.16 | {name1}引数はプロトタイプの中で宣言されている必要があります。 | The parameter {name1} should be declared in the prototype. |

## Function result type or usage conflict (function-result)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 519.19 | クラスコンストラクターに戻り値がありません。 | A class constructor have no result. |
| 527.6 | 関数の戻り値のタイプが矛盾しています。 | Function result type conflict |
| 530.1 | 関数の結果が式と一致しません。 | The result of the function is not compatible with the expression. |
| 530.7 | 関数の戻り値のタイプが矛盾しています。 | Function result type conflict. |
| 530.9 | この関数の戻り値をこのメソッドやコマンドにパラメーターとして渡すことはできません。 | The result of this function cannot be passed as a parameter to this method or command. |

## Implicit typing assumption (implicit-cast)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 533.1 | 値が文字式であると仮定して処理します。 | Assumes that the value is an alphanumeric expression. |
| 533.2 | 文字列のインデックスが数値であると仮定して処理します。 | Assumes that the string index is numeric. |
| 533.3 | 配列のインデックスが実数タイプであると仮定して処理します。 | Assumes that the array index is of type real. |

## Name collision between method, variable, form or namespace (name-collision)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 300.1 | *** 一般的なエラーと警告 *** | *** General errors and warnings *** |
| 300.2 | {name}という名前空間には重複があります | The namespace {name} is not unique. |
| 519.8 | メソッドと変数が同じ名前です：^0 | A method and a variable have the same name : ^0 |
| 519.9 | プラグインコマンドと変数が同じ名前です：^0 | A plug-in command and a variable have the same name : ^0 |
| 519.10 | 同じ名前のメソッドが複数あります：^0 | Two methods have the same name : ^0 |
| 519.11 | 関数“^0”の名前がフォーム“^1”の変数と同じ名前です。 | The name of the function ^0 is also the name of a variable in the form ^1. |

## Plug-in command or plug-in definition problem (plugin)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 519.13 | プラグインコマンド ^0 は正しく定義されていないようです。 | The plug-in command ^0 does not seem to be correctly defined. |
| 525.1 | プラグインコマンド ^0 がみつかりません。 | Cannot find the plug-in command ^0. |
| 525.2 | オリジナルファイルを置き換えることはできません。 | The original file cannot be replaced. |
| 525.3 | Designer のパスワード: | Designer password: |
| 525.4 | プラグイン ^0 が見つかりません。 | Cannot find the plug-in ^0. |
| 525.5 | 番号 ^0 のプラグインが見つかりません。 | Cannot find the plug-in whose number is ^0. |
| 525.6 | プラグインコマンド ^0 がMac4DXフォルダーの中にありません。 | The plug-in command ^0 is not in the MAC4DX folder. |
| 525.7 | プラグインコマンド ^0 がWin4DXフォルダーの中にありません。 | The plug-in command ^0 is not in the WIN4DX folder. |
| 525.8 | プラグインコマンド ^0 が見つかりません。他のプラグインをローカライズしますか? | Cannot find the plug-in command ^0. Do you want to localize another plug-in? |
| 525.9 | プラグイン ^0 が見つかりません。このプラグインをローカライズしますか? | Cannot find the plug-in ^0. Do you want to localize the plug-in? |
| 525.10 | 番号 ^0 のプラグインが見つかりません。プラグインをローカライズしますか? | Cannot find the plug-in whose number is ^0. Do you want to localize the plug-in? |
| 530.2 | プラグインコマンド ^0 は正しく定義されていないようです。 | The plug-in command ^0 does not seem to be correctly defined. |

## Thread-safety restriction (thread-safe)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 529.19 | スレッドセーフとして宣言されているメソッドではインタープロセス変数'^0'を使用できません。 | Cannot use interprocess variable '^0' from a method declared as thread-safe. |
| 529.20 | スレッドセーフとして宣言されているメソッドからはこのプラグインのメソッドを呼び出せません。 | Cannot call this plugin's method from a method declared as thread-safe. |
| 529.21 | スレッドセーフとして宣言されているメソッドからSQLを使用できません。 | Cannot use SQL from a method declared as thread-safe. |
| 529.22 | スレッドセーフとして宣言されているメソッドのコマンド'^0'を呼び出せません。 | Cannot call command '^0' from a method declared as thread-safe. |
| 529.23 | スレッドセーフとして宣言されているメソッドのノンスレッドセーフメソッド'^0'は呼び出せません。 | Cannot call non-thread-safe method '^0' from a method declared as thread-safe. |
| 529.24 | スレッドセーフとして宣言されているメソッドのノンスレッドセーフトリガー^0は呼び出せません。 | Cannot call non-thread-safe trigger on ^0 from a method declared as thread-safe. |
| 529.25 | スレッドセーフとして宣言されているメソッド内部のSQLコードにおいてインタープロセス変数'^0'は使用できません。 | Cannot use interprocess variable '^0' from SQL code inside method declared thread-safe. |
| 529.26 | スレッドセーフとして宣言されているメソッド内部のSQLコードにおいてスレッドセーフでないメソッド'^0'は呼び出せません。 | Cannot call non-thread-safe method '^0' from SQL code inside method declared thread-safe. |
| 529.27 | メソッド'^0'はこの使い方ではスレッドセーフである必要があります。 | Method '^0' must be thread-safe for this usage. |

## Component compilation / unicode / duplicate method (component)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 529.15 | コンポーネント '^1' はコンパイルされていなければなりません。(メソッド '^0') | The component '^1' must be compiled (method '^0') |
| 529.16 | コンポーネント '^1' とホストデータベースは同じUnicodeモードでなければなりません。 (メソッド '^0') | The component '^1' and the host database must be in the same unicode mode (method '^0') |
| 529.17 | メソッド '^0' は、コンポーネント '^1' の同じ名前を持つメソッドを上書きします。 | The method ‘^0’ overrides a method with the same name in component ‘^1’. |
| 529.18 | コンポーネント '^1' のメソッド '^0' が、コンポーネント '^2' でも定義されています。 | The method ‘^0’ from component ‘^1’ is also defined in component ‘^2’. |

## Form-related compiler diagnostic (form)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 518.9 | フォーム“^0”の自動アクションボタンに名前がありません。 | An automatic action button does not have a name in form ^0. |
| 519.12 | フォーム“^1”の変数“^0”のタイプは変更できません。 | Retyping the variable ^0 in the form ^1 |
| 534.2 | フォーム ^0 が壊れています。 | The form ^0 is damaged. |

## Method, local variable or expression is too large/complex (method-size)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 519.7 | このメソッドは32KBを超えています。 | This method exceeds 32 K. |
| 528.1 | ローカル変数の合計サイズが32KBを超えました。現在のサイズ：^0 バイト | Total size of local variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.2 | プロセス変数の合計サイズが32KBを超えました。現在のサイズ：^0 バイト | Total size of process variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 528.3 | メソッドのサイズが32KBを超えました。 | Method size exceeds 32 Kb. |
| 528.6 | インタープロセス変数の合計サイズが32KBを超えました。現在のサイズ：^0 バイト | Total size of interprocess variables exceeds 32 Kb, it is currently : ^0 bytes. |
| 529.7 | 式が複雑すぎます。 | Expression is too complex. |
| 530.5 | メソッドが複雑すぎます。 | Method is too complex. |

## Internal compiler error or damaged method (internal)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 528.4 | 内部エラー：#  | Internal error #  |
| 528.5 | エラーを含んでいるため、このメソッドをコンパイルできません。 | The method could not be compiled because it contains an error. |
| 528.7 | ^0:<Private メソッド #^1> | ^0:<Private Method #^1> |
| 530.3 | オリジナルのメソッドが壊れています。 | The original method is damaged. |

## Object syntax checker diagnostic (object-syntax)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 550.2 | {name1} 関数またはプロパティが{name2} 型に存在しません。 | The function or property {name1} does not exist on type {name2}. |
| 550.3 | {name1} 関数またはプロパティは想定されていません。 | A function or property {name1} is unexpected. |
| 550.7 | 引数の宣言にエラーがあります。 | Syntax error in the parameters declaration. |
| 550.8 | 変数宣言は最初のレベルで行わなければなりません。 | Variable declaration must be in the first level. |
| 550.14 | {type1}型を{type2}型にキャストすることは不可能です。 | Impossible to cast {type1} to {type2}. |
| 550.17 | {name1}プロパティは想定されていません。 | The property {name1} is unexpected. |
| 550.21 | {name1}は許可されていません | {name1} is not allowed. |
| 550.25 | オブジェクトリテラル内での重複したプロパティ'{name1}'があります。 | Duplicate property '{name1}' in object literal. |
| 550.26 | 宣言されていないプロパティ'{name1}'が使われています。 | Undeclared property '{name1}' used. |
| 550.27 | キーワード '{name1}()' には単一の式が想定されています。 | Keyword '{name1}()' expects a single expression. |
| 550.28 | '{name1}'キーワードはメソッド内でしか使用できません。 | Keyword '{name1}' can only be used within a method. |
| 550.29 | 変数宣言では複数の代入は許可されていません。 | Multiple assignments not allowed in variable declaration. |
| 550.30 | 変数宣言では複数の式は許可されていません。 | Multiple expressions not allowed in variable declaration. |
| 550.31 | '{name1}'というメンバーがecmaに準拠していません。 | The member '{name1}' is not ecma compliant. |

## Deprecated syntax or command (deprecated)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 518.7 | Undefined関数は使用しないでください。 | Using the function Undefined is not advised. |
| 551.1 | '{name1}'コマンドは廃止予定(非推奨)です。 | The command '{name1}' is deprecated. |
| 551.2 | '{name1}'の型指定指示子は廃止予定(非推奨)です。'var'キーワードで使用したい型を指定することが推奨されます。 | The typing directive '{name1}' is deprecated. Better use the 'var' keyword with corresponding type. |
| 551.3 | '{name1}'の引数型指定指示子は廃止予定(非推奨)です。'#DECLARE'キーワードの使用が推奨されます。 | The parameter typing directive '{name1}' is deprecated. Better use the '#DECLARE' keyword. |
| 551.4 | '{name1}'定数は廃止予定(非推奨)です。 | The constant '{name1}' is deprecated. |

## Method is password-protected (protected-method)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 518.8 | このメソッドはパスワードで保護されています。 | This method is protected by a password. |

## String length or maximum length problem (string-length)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 520.5 | 文字列の最大長は変更できません。 | Changing the maximum length of a string |
| 527.1 | 文字列の長さは255文字までです。 | The length of a string cannot be greater than 255 characters. |

## DISTINCT VALUES selector/result type (selector)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 536.3 | DISTINCT VALUESコマンドは、インデックス付きの文字フィールドに対してのみ使用できます。 | DISTINCT VALUES can only be used on indexed Alphanumeric fields. |
| 536.4 | DISTINCT VALUESコマンドの配列への使用は、文字またはテキストタイプにのみ使用できます。 | The destination array of DISTINCT VALUES must be of type String or Text. |

## Value out of range or not representable (invalid-value)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 534.9 | ビットワイズ演算子内のビット番号は0から31の間でなければなりません。 | Bit number in bitwise operator must be between 0 and 31. |
| 534.10 | この実数値は整数値としては当てはまりません。 | This real value doesn't fit as an integer. |

## Variable used across method/form scope (declaration-scope)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 520.12 | この変数はメソッド ^0 で使用されています。 | This variable is used in the method ^0 |

## Compiler build/environment or packaging error (build-environment)

See [fix-guides.md](fix-guides.md) for the repair procedure.

| ID | Message (ja) | English source |
|---|---|---|
| 516.1 | テンポラリファイルを開くことができません。 | Cannot open a temporary file. |
| 516.2 | 4D Compilerのリソースが壊れています。 | The resources of 4D Compiler are damaged. |
| 516.3 | メモリオーバーフロー | Memory overflow |
| 516.4 | 出力ファイルに書き込めません。 | Cannot write into the destination file. |
| 516.5 | 出力ファイルを開けません。 | Cannot open the destination file. |
| 516.6 | オリジナルデータベースを開けません。 | Cannot open the original database. |
| 516.7 | 4D Volume Desktopアプリケーションを開けません。 | Cannot open the 4D Volume Desktop application. |
| 516.8 | オリジナルデータベースが壊れています。 | The original database is damaged. |
| 516.9 | システム変数リストが壊れています。 | The list of the System Variables is damaged. |
| 516.10 | オリジナルデータベースが見つかりません。 | Cannot find the original database. |
| 516.11 | このプロジェクトは無効です。 | The project is not valid. |
| 516.12 | フォームの内のひとつが大きすぎて処理できません。 | One of the forms is too large to be processed. |
| 516.13 | このデータベースは既に他のアプリケーションで開かれています。 | The destination database is already open from another application. |
| 516.14 | エラーファイルは開かれていてはいけません。 | The error file must not be open. |
| 516.15 | シンボルテーブルファイルは開かれていてはいけません。 | The symbol table must not be open. |
| 516.16 | タイプファイルは開かれていてはいけません。 | The typing file must not be open. |
| 516.17 | ファイル名に長すぎるものがあるので、調節します。. | The name of one of the files is too long. 4D Compiler will truncate it. |
| 516.18 | 4D Compiler v6では4th Dimension v3のデータベースをコンパイルすることはできません。 | 4D Compiler version 6 cannot compile 4th Dimension version 3 databases. |
| 516.19 | 4D Compilerでは4D Firstのデータベースをコンパイルすることはできません。 | 4D Compiler cannot compile a 4D First database. |
| 516.20 | 4D Compiler バージョン6.8では4th Dimension バージョン6.7以前のデータベースをコンパイルできません。. | 4D Compiler version 6.8 cannot compile 4th Dimension version 6.7 or older databases. |
| 516.21 | 一つもしくはいくつかのファイルが足りないか壊れています。 | One or several file(s) are missing or damaged. |
| 516.22 | データベースストラクチャーが不正です。コンポーネントがダメージを受けています。. | Your database structure is invalid. A component must be damaged. |
| 516.23 | データベースにインストールされているコンポーネントが古すぎます。 | A component installed in your database is too old. |
| 516.24 | データベースコンポーネントを開くには、 4D Compilerのバージョンが古すぎます。 | The version of 4D Compiler is too old to open a database component. |
| 516.25 | 非Unicodeデータベースを64-bitプロセッサー用にコンパイルすることはできません。 | Cannot compile a non unicode database for 64-bit processors. |
| 538.1 | データベースに32 Kb以上のプロセス変数があります：^0 バイト | The database contains more than 32 Kb of process variables : ^0 bytes. |
| 538.2 | データベースに32 Kb以上のインタープロセス変数があります：^0 バイト | The database contains more than 32 Kb of interprocess variables : ^0 bytes. |
| 538.3 | このコマンドの呼び出し時に１つ以上のパラメーターが失われています。 | One or more optional parameters are missing in the call to this command. |
| 538.4 | ^0 ファイルで定義されているプラグインコマンドが使われていますが、ターゲットプロセッサーの内で定義されていないものがあります。 | A plug-in command defined in the ^0 file is used, but not defined for one of the target processors. |
| 538.5 | Proc.extファイルかストラクチャーファイルで定義されているプラグインコマンドはWindowsをターゲットとしたコンパイルに使われています。 | A plug-in command defined in the Proc.ext file or in the structure is used for a compilation aimed at Windows. |
| 538.6 |  *(English fallback)* |  |
| 538.7 | 4D Volume Desktopのライセンス番号が見つかりませんでした。 | No 4D Volume Desktop license number has been found. |
| 539.1 | 組み込む4D Volume Desktopを選択 | 4D Volume Desktop to merge with |
| 539.2 | DISTRIB *(English fallback)* | DISTRIB |
| 539.3 | 実行可能形式アプリケーションはひとつのフォルダー内にまとまっていなければなりません。^0 フォルダーを使用します。 | The Database Executable Application must be in a folder. The ^0 folder will be used. |
| 539.4 | 組み込みデータベース用のフォルダーを使用できません。 | The folder for the merged database is not usable. |
| 540.1 | 4D Volume Desktop が壊れています。 | 4D Volume Desktop is damaged. |
| 540.2 |  *(English fallback)* |  |
| 540.3 | エラーファイルとソースデータベースの名前が同じです。 | The error file and the source database have the same name. |
| 540.4 | シンボルファイルとソースデータベースの名前が同じです。 | The symbol file and the source database have the same name. |
| 540.5 | タイプファイルとソースデータベースの名前が同じです。 | The typing file and the source database have the same name. |
| 541.1 | 他の4D Volume Desktopを使用してください。 | Use another copy of 4D Volume Desktop |
| 541.2 |  *(English fallback)* |  |
| 541.3 | プロジェクトのエラーファイル名を変更してください。 | Rename the error file in the project. |
| 541.4 | プロジェクトのシンボルファイル名を変更してください。 | Rename the symbol file in the project. |
| 541.5 | プロジェクトのタイプファイル名を変更してください。 | Rename the typing file in the project. |
| 543.1 | ASINTPPC.DLL *(English fallback)* | ASINTPPC.DLL |
| 543.2 | ASIPORT.RSR *(English fallback)* | ASIPORT.RSR |
| 544.1 | ASIFONT.FON *(English fallback)* | ASIFONT.FON |
| 544.2 | ASIFONT.MAP *(English fallback)* | ASIFONT.MAP |
| 602.1 |  *(English fallback)* |  |
| 602.2 |  *(English fallback)* |  |
| 602.3 |  *(English fallback)* |  |
| 602.4 |  *(English fallback)* |  |
| 602.5 | 4D Volume Desktop が見つかりません。 | Impossible to find 4D Volume Desktop |
| 602.6 | 4D Volume Desktop をコピー中に問題が発生しました。 | A problem occured while copying 4D Volume Desktop. |
| 602.7 | MacOS上ではWindows用のデータベースを組み込むことはできません。 | You cannot merge a database for Windows on MacOS. |
| 602.8 | Windows上ではMacOS用のデータベースを組み込むことができません。 | You cannot merge a database for MacOS on Windows. |
| 602.9 | 4D Volume Desktopのファイルの内のひとつをコピー中にエラーが発生しました。 | A problem occured while copying one of the files of 4D Volume Desktop. |
| 602.10 | 4D Volume Desktopのバージョンが古すぎます。 | Your version of 4D Volume Desktop is too old. |
| 603.1 |  *(English fallback)* |  |
| 603.2 |  *(English fallback)* |  |
| 603.3 |  *(English fallback)* |  |
| 603.4 |  *(English fallback)* |  |
| 603.5 | もう一度、4D Volume Desktopアプリケーションを選択してください。 | Select a 4D Volume Desktop application again. |
| 603.6 | ハードディスクに十分な空き領域があるか確認してください。また、4D Volume Desktopアプリケーションが壊れていないかも確認してください。. | Make sure that you have enough room on your hard disk. Also, make sure that your 4D Volume Desktop application is not damaged. |
| 603.7 |  *(English fallback)* |  |
| 603.8 |  *(English fallback)* |  |
| 603.9 | 4D Volume Desktopを再インストールしてください。 | Please reinstall 4D Volume Desktop. |
| 603.10 | 新しいバージョンの4D Volume Desktopを使用してください。 | Please use a newer 4D Volume Desktop. |

