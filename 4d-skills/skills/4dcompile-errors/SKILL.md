---
name: 4dcompile-errors
description: >
  Diagnose and repair 4D compiler and Check Syntax diagnostics from their
  exact message templates (message ids such as 527.5, 520.14 or 550.2)
  in every available UI localization. Covers parser and delimiter errors, declarations and retyping, caller/
  callee parameter and result conflicts, command argument errors, object
  syntax, deprecation warnings, method and variable size limits, and build/
  environment errors. Includes a read-only message lookup tool, a statement
  context helper for comments, suffixes and multi-line calls, and complete
  fix procedures that make the smallest safe change rather than a blanket
  rewrite.
---

# 4D Compiler Error Repair

## Scope

Use this skill when a `.4dm` file (project method, form method, object
method or class) produces a 4D compiler or Check Syntax diagnostic, and you
need to identify the cause and repair it safely.

The catalogue is built from the 4D Compiler XLIFF message templates of
4D 21 R5 (build 100234 in the source environment). Each entry carries the
English source text, the localized target text and a stable id:
`<group>.<unit>`, for example `527.5`.

This skill owns **compile-time and syntax-check diagnostics**. It does not
replace:

| Task | Owning skill |
|---|---|
| Run the real compiler / LSP and parse its diagnostics | [4dlsp](../4dlsp/SKILL.md) |
| Find the correct command, class member, signature or example | [4dlang](../4dlang/SKILL.md) |
| Rewrite `C_*` / deprecated `_o_` declarations and commands | [4dmodernise](../4dmodernise/SKILL.md) |
| Fix form JSON structure and object bindings | [4dform](../4dform/SKILL.md) |
| Reproduce a suspected 4D bug and report it | [4dbugreport](../4dbugreport/SKILL.md) |
| Run compiled mode or runtime tests | [4dcli](../4dcli/SKILL.md) |

A compiler message is evidence, not a diagnosis. The reported line is often
one line after the cause, and one syntax error can generate many cascades.

## Route Table

| The diagnostic mentions | Open |
|---|---|
| Syntax error, missing token, delimiters, block/loop keywords, declaration position | [Fix guides: syntax and structure](references/fix-guides.md) |
| Type of a variable/parameter, assignment, comparison, operands, retyping | [Fix guides: types and declarations](references/fix-guides.md) |
| `The type of the parameter ... is different`, argument count, function result, unknown method/command | [Fix guides: calls and parameters](references/fix-guides.md) |
| `The function or property ... does not exist`, class/member/prototype errors | [Fix guides: object syntax](references/fix-guides.md) |
| 32 Kb limits, expression too complex, internal error, damaged method | [Fix guides: compiler limits and internal errors](references/fix-guides.md) |
| Missing variable/parameter declaration, redefinition, undefined type | [Fix guides: declarations](references/fix-guides.md) |
| A known numeric id (e.g. `520.14`) | [Message index](references/message-index.md), then the matching section of [fix-guides](references/fix-guides.md) |
| A localized message text in cs, de, es, fr, ja or pt | [Localized message index](#localized-message-indexes), then the matching section of [fix-guides](references/fix-guides.md) |
| Thread-safety, component, plug-in, form or build/packaging diagnostic | [Fix guides: build and environment](references/fix-guides.md) |
| Exact statement around a reported line, comments, suffixes, multi-line call | [Statement context helper](#statement-context) |
| Step-by-step safe edit protocol | [Repair workflow](references/workflow.md) |

The fix guides are generated from the same family definitions as the
lookup tool. Use the section whose heading names the family from the lookup
output. Preserve this repository's safety clarifications when regenerating
the guides.

### Localized message indexes

The compiler XLIFF ships in every installed UI language. The catalogue keeps
every available `<target>` and the lookup tool matches text in any of them
(placeholders may be filled in). The available indexes are:

* [cs](references/message-index-cs.md)
* [de](references/message-index-de.md)
* [es](references/message-index-es.md)
* [fr](references/message-index-fr.md)
* [ja](references/message-index-ja.md)
* [pt](references/message-index-pt.md)

[English](references/message-index.md) is the canonical source wording. If a
language is missing a translation, its index shows the English fallback for
that entry.

## Tool

The skill uses the read-only Rust CLI `4dcompile-errors`, maintained in its
own repository, [`miyako/4d-compile-errors-cli`](https://github.com/miyako/4d-compile-errors-cli).
That repository owns the Rust source, the message catalogue and the release
tooling. This skills repository consumes the prebuilt release assets; it does
not build the CLI or re-sign its binaries. The macOS and Windows assets are
signed (and macOS is notarized); the Linux assets are unsigned.

The binary embeds the message catalogue and family definitions, so the
`lookup` and `context` commands do not need the 4D installation or network
access once provisioned.

```sh
TOOL=tools/4dcompile-errors/4dcompile-errors
$TOOL lookup --id 527.5
$TOOL lookup --message "type of the parameter"
$TOOL context Project/Sources/Methods/Caller.4dm 12 --json
$TOOL --help
```

Provision it with [4dtools](../4dtools/SKILL.md#4dcompile-errors-provisioning).
Do not download a different architecture or substitute a local build for
the released asset. On macOS, do not modify the signed binary after
extraction. On Windows, use the Authenticode-signed release ZIP. The Linux
x64 and arm64 archives are unsigned.

`build-catalogue` and the other maintenance commands live in the CLI
repository, not here. Keep this skill's Markdown reference pages in this
repository; use the CLI repository's `--index-dir` option when regenerating
them.

## Core Procedure

1. **Capture the real diagnostic.** Run the project's compiler or
   `tool4d-lsp-stdio` as described in [4dlsp](../4dlsp/SKILL.md), and keep
   the exact message, error id and line number. Do not infer an error from a
   code pattern alone.
2. **Look up the template.**
   ```sh
   tools/4dcompile-errors/4dcompile-errors lookup --id 527.5
   ```
   or pass the text when the id is unavailable:
   ```sh
   tools/4dcompile-errors/4dcompile-errors lookup --message "type of the parameter"
   ```
   The tool is read-only and works with English and every available
   localization in the catalogue (`cs`, `de`, `en`, `es`, `fr`, `ja`, `pt`).
   Use `--lang de` to show one translation, or omit it to show all.
3. **Read the whole statement.** The reported line is not necessarily the
   broken line. Show the logical statement with comments removed, strings
   kept and a top-level argument split:
   ```sh
   tools/4dcompile-errors/4dcompile-errors context Project/Sources/Methods/Caller.4dm 12
   ```
4. **Classify before editing.** Decide whether this is a parser/structure
   error, a declaration/type error, a caller/callee contract mismatch, or an
   environment/build error. Fix only the first real error; recompile before
   touching subsequent diagnostics.
5. **Apply the smallest complete fix.** Follow the family's repair steps and
   precision guard. If a signature changes, update the callee declaration
   and **every** caller in the same change.
6. **Revalidate.** Re-run the compiler on the affected file, then the
   project (and compiled mode when the LSP under-reports). A clean
   `validate` does not prove the compiled-mode type checker is clean; see
   [compiled-mode limitations](../4dlsp/SKILL.md#compiled-mode-errors-the-lsp-does-not-catch).

## Statement Context

`4dcompile-errors context FILE LINE` is a read-only lexical helper. It does
not use regex line slicing. It handles:

* `//` and `/* ... */` comments, including comments between arguments;
* string literals that contain `;`, parentheses, `//` or quotes;
* backslash continuations and calls wrapped across lines;
* token suffixes (`String:C10`, `True:K1:2`) as part of the command name;
* nested calls, object literals and method chains.

It prints the logical statement with comments removed, the top-level call
callee, each argument with its line, and whether delimiters are unbalanced.
It is a lexical aid, not a 4D parser or an authoritative edit map. Check the
original source and offending token before editing, especially on malformed
or unfamiliar syntax.

## Rule: Keep Token Suffixes Intact

Command and constant token suffixes are not types and are not interchangeable
with the plain name. Preserve `:Cnnn` / `:Knn:nn` on code you are not
rewriting. When rewriting a statement, follow the token-suffix rules in
[4dproject](../4dproject/SKILL.md#token-suffixes): never invent or guess a
token number. `var`, `#DECLARE`, `Function`, `Class` and `property` never take
tokens.

## Rule: Caller/Callee Type Conflict

For `The type of the parameter ^0 is different ...`, a direct fix is to align
the two declarations, but the safer question is **which side is the
contract**:

```4d
// caller
Callee("text")

// callee
#DECLARE($in : Integer)
```

If Integer is the real contract, convert or correct the caller argument. If
Text is the contract, change the callee declaration and every caller. Do not
make one side `Variant`, and do not change only one call site when there are
several. Use `4dcompile-errors context` to inspect calls wrapped across lines and
with comments; use `4dlang` to verify command parameters.

## Coverage

The catalogue contains every entry in these compiler-resource groups:

| Group | Meaning |
|---|---|
| 300 | General errors and warnings (namespace collision) |
| 514 | Operators and control expressions |
| 516, 538, 539–541 | Compiler environment and 4D Volume Desktop packaging |
| 518 | Pointers, constants, protected methods, form diagnostics |
| 519 | General compilation diagnostics |
| 520 | Declarations and tokens |
| 524 | Command parameters |
| 525 | Plug-in resolution |
| 526 | Parenthesis and brace balance |
| 527 | Types and expressions |
| 528 | Method/variable size limits and internal errors |
| 529 | Arrays, methods, components, thread safety |
| 530 | Command/function argument diagnostics |
| 533, 534 | Implicit typing and parameter typing |
| 536 | Explicit declarations |
| 550, 551 | Object syntax checker and deprecation warnings |
| 560 | Parser diagnostics |
| 602, 603 | 4D Volume Desktop errors and remedies |

Resource groups for menus, progress text, token tables, packaging UI and
file-name prompts are intentionally not treated as diagnostics. Check
[message-index.md](references/message-index.md) for the complete list;
`4dcompile-errors build-catalogue --resources <Resources directory>` rebuilds `messages.json` from the compiler XLIFF
if a newer 4D build changes the wording.

## Safe Editing Rules

* **One root error at a time.** Fix a parser/structure error first; later
  errors are often consequences.
* **Never blanket-change types.** Replacing a variable with `Variant` or
  `Object` hides errors and moves failure to runtime.
* **Never global-rename from a single message.** A local variable and a
  public method with the same name have different blast radii.
* **Never truncate data to satisfy a length limit.** Change the declared
  length or the data flow after understanding the loss.
* **Preserve comments and string content** unless evidence shows a malformed
  comment or string is the actual cause; do not change intended text just
  to silence a diagnostic.
* **Keep formatting.** Fix only the affected argument, declaration or token.
* **Ask when the contract is genuinely ambiguous** (for example, two callers
  pass different types and both use their own value correctly); do not guess
  which caller's value is authoritative.

## Verification Gate

A repair is complete only when:

1. The specific diagnostic no longer appears.
2. The compiler reports no new errors in the affected method.
3. The project's normal validation path (LSP, IDE Check Syntax, or compiled
   mode as appropriate) is clean for the changed files.
4. If a public declaration changed, all callers were compiled.
5. `git diff` contains only the intended semantic change and preserves
   token suffixes and unrelated formatting.
