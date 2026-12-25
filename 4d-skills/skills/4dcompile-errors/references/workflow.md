# Safe repair workflow

This document is the editing discipline behind the agent skill. The message
catalogue says *what* the error means; this page says how to change code
without collateral damage.

## 1. Start from a compiler diagnostic

Capture the exact wording and location from the real tool:

```sh
# LSP path (see 4dlsp)
tools/4dlsp/tool4d-lsp-stdio validate --workspace Project/ Sources/Methods/Caller.4dm

# Compiler error file (when enabled)
Data/Logs/<project name>_errors.xml
```

Start with a likely root error, often the first reported parser error.
Later diagnostics can be cascades; source order across files alone does not
prove which error caused them.

## 2. Identify the message, not just the symptom

```sh
tools/4dcompile-errors/4dcompile-errors lookup --id 527.5
tools/4dcompile-errors/4dcompile-errors lookup --message "type of the parameter"
```

If the UI shows a localized message and no id, pass that text; the
catalogue contains the English `<source>` and every available localized
`<target>` from the compiler XLIFF. The lookup matches all of them.

The lookup output names a *family* (for example `parameter-type`). Open that
heading in [fix-guides.md](fix-guides.md) and follow its repair steps and
precision guard.

## 3. Read the logical statement

Use the helper rather than a line-only grep:

```sh
tools/4dcompile-errors/4dcompile-errors context Project/Sources/Methods/Caller.4dm 42
```

It treats these as code inside one statement:

```4d
$result:=String:C10($value; \
  "format") // trailing comment
```

The helper reports:

* the statement with comments removed and strings preserved;
* the top-level callee (`String:C10`, not `String`);
* each top-level argument and the line it starts on;
* unbalanced `(`, `[` and `{` counts.

If the reported line is blank or a comment, the helper shows the nearest
statement. Confirm the actual offending token before editing.

## 4. Choose the authoritative side

Type errors between a caller and a callee have two plausible fixes. Choose
from the contract, not from whichever edit is shorter.

```4d
// caller.4dm
var $name : Text
$name:="text"
$ok:=Callee($name)

// Callee.4dm
#DECLARE($in : Integer) -> $ok : Boolean
```

Questions to answer before changing code:

1. What does the callee's name and documentation promise?
2. Do all callers agree on one type?
3. Is the value actually numeric/textual at the source, or is a conversion
   needed at the boundary?
4. If this is a public method, who else calls it (project, components,
   form methods, object methods)?

Then choose:

* **Callee contract is wrong:** change `#DECLARE` and every caller in the
  same change.
* **Caller value is wrong:** convert or declare the caller variable with the
  correct type; leave the callee contract alone.
* **Generic parameter:** update the generic declaration and its concrete
  callers together.
* **Compiler typing method conflicts with `#DECLARE`:** keep `#DECLARE` and
  remove the stale `C_*` prototype; do not keep both.

Never "fix" a type conflict by making both sides `Variant` or `Object`. That
removes the compiler's check and defers the failure to runtime.

## 5. Apply a minimal edit

* Replace only the argument, declaration or token that caused the message.
* Preserve indentation, line breaks, comments and unrelated statements.
* Preserve token suffixes on commands you did not rewrite. If a command must
  be rewritten, remove its old suffix only if the replacement has no
  established token in the project; see
  [4dproject token suffixes](../../4dproject/SKILL.md#token-suffixes).
* Preserve string literals and comments unless a malformed literal or
  comment is itself the diagnosed cause; retain intended content.
* If the correction changes a public method signature, update all callers
  and form/object method bindings.

## 6. Handle multi-line and nested code explicitly

The helper's argument list can help locate the edit, but is not an
authoritative parse of invalid or unfamiliar syntax. For example:

```4d
$status:=SaveRecord( \
  $record; /* first */ \
  True)
```

`4dcompile-errors context` reports argument 1 on line 1 and argument 2 on line 3,
with the comment removed. Confirm the argument and its span in the original
source before editing rather than trusting a line number or matching a
pattern that might also occur in another call.

For an object literal, do not collapse it to one line to fix a missing key.
Remove the duplicate key or correct the property name in place.

## 7. Revalidate in layers

1. Re-run the compiler for the changed file.
2. Re-run the project-level compile/Check Syntax.
3. If the LSP reports zero diagnostics but compiled mode is expected to
   succeed, run the compiled-mode check described in
   [4dlsp](../../4dlsp/SKILL.md#compiled-mode-errors-the-lsp-does-not-catch).
4. Review `git diff`:
   * only the intended tokens changed;
   * no token suffix was invented or dropped;
   * comments, strings and unrelated formatting are untouched;
   * all callers of a changed signature were updated.

## 8. Stop conditions

Do not guess when:

* two callers pass genuinely different types and both are semantically
  correct;
* the fix requires redesigning shared state to satisfy thread-safety;
* the project has a damaged form/method or an internal compiler error that
  persists after a minimal reproduction;
* the diagnostic contradicts a successful runtime result.

In those cases, capture the minimal reproduction and the exact build, and
route to the appropriate skill (`4dform`, `4dbugreport`, `4dlsp`).
