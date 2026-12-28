## 4dcompile-errors
Diagnose and repair 4D compiler and Check Syntax diagnostics from their exact message templates (message ids such as 527.5, 520.14 or 550.2) in every available UI localization. Covers parser and delimiter errors, declarations and retyping, caller/ callee parameter and result conflicts, command argument errors, object syntax, deprecation warnings, method and variable size limits, and build/ environment errors.
Rules (extracted):
- The binary embeds the message catalogue and family definitions, so the `lookup` and `context` commands do not need the 4D installation or network access once provisioned.
- 1. **Capture the real diagnostic.** Run the project's compiler or `tool4d-lsp-stdio` as described in [4dlsp](../4dlsp/SKILL.md), and keep the exact message, error id and line number. Do not infer an error from a code pattern alone.
- Never blanket-change types.** Replacing a variable with `Variant` or `Object` hides errors and moves failure to runtime.
- Never global-rename from a single message.** A local variable and a public method with the same name have different blast radii.
- Never truncate data to satisfy a length limit.** Change the declared length or the data flow after understanding the loss.
Routes (extracted):
- The diagnostic mentions -> Open
- Syntax error, missing token, delimiters, block/loop keywords, declaration position -> Fix guides: syntax and structure
- Type of a variable/parameter, assignment, comparison, operands, retyping -> Fix guides: types and declarations
- `The type of the parameter ... is different`, argument count, function result, unknown method/command -> Fix guides: calls and parameters
- `The function or property ... does not exist`, class/member/prototype errors -> Fix guides: object syntax
More: read_section("4dcompile-errors", id). Sections: scope, route-table, tool, core-procedure, statement-context, rule-keep-token-suffixes-intact, rule-caller-callee-type-conflict, coverage, safe-editing-rules, verification-gate. Reference files: references/fix-guides.md, references/message-index-cs.md, references/message-index-de.md, references/message-index-es.md, references/message-index-fr.md, references/message-index-ja.md, references/message-index-pt.md, references/message-index.md, references/workflow.md
