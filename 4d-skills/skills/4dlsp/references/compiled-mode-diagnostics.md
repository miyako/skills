# Compiled-mode diagnostics

Both `validate` and `check-syntax` are interpreter-grade. They do not
run the compiled-mode type checker, and code that only the compiler
rejects passes with 0 diagnostics. Verified on 4D 21 R5 (build 100189):
a scratch method containing

```4d
$m:=$c.filter(Formula(Position("B"; This)>0))
```

reported 0 diagnostics from both commands, yet failed the real compiler
with *"The result of the function is not compatible with the
expression"* and *"This value cannot be passed as a parameter to this
method or command"* -- `This` has no declared type inside an inline
formula, so it cannot be passed to `Position`'s Text parameters. The
documented collection-callback contract avoids the construct: the
formula receives `$1` as an envelope object (`$1.value` is the element)
and trailing member-function parameters as `$2`, `$3`, ...:

```4d
$m:=$c.filter(Formula($1.result:=($1.value=$2)); "B@")  // prefix match via @
```

The same under-reporting shows against the **IDE Check Syntax** (the one
that writes `Data/Logs/<project>_errors.xml`): measured on 21.2 LTS
(build 100695), `check-syntax` and `validate` both reported 0 diagnostics
for code the IDE check flagged --

* `If (Not(CONFIRM(...)))`, `If (DIALOG("Form")=1)` and `Not(OK)` --
  `CONFIRM` and `DIALOG` return nothing and `OK` is a Longint
  (`skills/4dlang/references/pitfalls.md`, the `CONFIRM(...)` row).
* `throw("text")` -- the first parameter is an Integer (pitfalls,
  `throw` row).
* an interprocess variable used without an explicit declaration
  (`<>TestErrLog:=New collection()`) -- declare it once (`var <>TestErrLog :
  Collection` passes both checkers); declaring it in **two** methods is a
  redefinition (warning 520.19). Declaring it in each method that touches
  it is not the fix -- avoid the shared variable, or keep declarations in a
  single compiler declarations method.
* a local variable used in a **form method or object method** without a
  `var` declaration -- form/object methods have no implicit locals, and
  the IDE check / `Compile project` flag each use while `check-syntax`
  reports 0 diagnostics (21.2 LTS 100695). Declare
  every local explicitly, including loop variables and temporaries.
* the same in **project methods** on 21 R5 (100233): an undeclared
  `For each` loop variable (one *The variable $ROW has not been explicitly
  declared* error per use) and a process variable assigned without a
  `var` line (`vticketNo:=$number`) both passed `check-syntax` and failed
  `Compile project`.

After an IDE Check Syntax (or before delivering), read
`Data/Logs/<project>_errors.xml` as well: the LSP diagnostics alone can
under-report.

For code that must survive a compiled build, compile in 4D Developer
and read the compiler error file instead of trusting LSP diagnostics:

1. In a disposable copy, enable it in
   `Project/Sources/settings.4DSettings`, merging with existing settings
   instead of replacing them:

   ```xml
   <com.4d>
       <compiler>
           <options error_file="true"/>
       </compiler>
   </com.4d>
   ```

2. Compile; errors land in `Data/Logs/<project name>_errors.xml` with
   one `<Method name="...">` block per failing method.

A cheap smoke test without the GUI: open the project headlessly in
compiled mode (`tool4d --opening-mode=compiled`); it only starts when
the compiled build is loadable.

## Compiling headless with `Compile project` (measured, 21.2 LTS 100695)

The `Compile project` command runs the full compiled-mode type checker
from a startup method — no GUI, no error-file setting. The recipe is
`skills/4dcli/SKILL.md`, "Compile Check" (tool4d, `--dataless`). On failure
`$status.errors` is a collection of objects whose property set varies (no
`.file` for project methods): dump each with `JSON Stringify($err)` instead
of field access.

On one 21.2 LTS (100695) project tool4d intercepted the compiler's progress
`MESSAGE` and aborted the method even under `MESSAGES OFF`; there, drive it
with the **full 4D binary** (`4D --headless`) instead. With the full
binary, write the verdict to a new file in the private scratch copy
(`File(...).setText(JSON Stringify($status; *))`) — it does not reliably
wire `LOG EVENT` to stdout. In that run `QUIT 4D` hung (unlike under
tool4d) and the instance kept the data file locked, blocking other runs
against that file. Record and verify the PID started by this run; if it
does not exit, follow `4dcli` shared-desktop safeguards and stop only that
owned process, never by project-path or process-name matching. A full pass
takes a few minutes. The gate can catch defects that
`validate`/`check-syntax` pass: `throw("text")`, `CONFIRM(...)#1` and
similar compiled-mode type errors all report 0 diagnostics from the LSP
but fail `Compile project` with タイプが一致しません. Validate the gate
itself with a negative control in a separate disposable copy (reintroduce a
known-bad line, expect `success: false`) before trusting clean results.
