# Command Cookbook

These are command shapes verified in a completed macOS arm64 4D 21.3 LTS trial. Use them as a starting point, then confirm the current tool paths and flags in `4dcli`, `4dlsp` and `4dtools`. Replace the placeholders in every command.

```sh
# Resolve the tools through the owning skills; do not guess these paths.
TOOL4D="/absolute/path/to/tool4d"
LSP_STDIO="/absolute/path/to/tool4d-lsp-stdio"
PROJECT="Project/App.4DProject"
PROJECT_DIR="Project/"
```

Use an isolated project and separate data copy as the working directory.
Verify that output paths, including `/PACKAGE/compile.json` and the
acceptance data file, are new before running; the examples do not protect
existing files from the startup methods.

## Syntax diagnostics

```sh
"$LSP_STDIO" check-syntax --workspace "$PROJECT_DIR" --dataless true --skip-onstartup true
```

Require the tool to report zero diagnostics. Save the exact command and output, not only a final "ok".

## Whole-project compile

```sh
"$TOOL4D" --project "$PROJECT" --startup-method=COMPILE_Check --dataless --skip-onstartup
```

`COMPILE_Check` is an application convention, not a built-in 4D method. The challenge demos define it to call `Compile project` and write the result. A working example:

```4d
MESSAGES OFF
var $result : Object
$result:=Compile project(New object("targets"; New collection("arm64_macOS_lib"; "x86_64_generic")))
File("/PACKAGE/compile.json").setText(JSON Stringify($result; *))
QUIT 4D
```

Inspect the compile result for zero errors and zero warnings. Exit code alone is not enough evidence of a clean compile.

## Runtime acceptance on fresh data

```sh
"$TOOL4D" --project "$PROJECT" \
  --startup-method=TEST_Run \
  --data "$PWD/Data/AcceptanceTest.4DD" \
  --create-data --skip-onstartup
```

`TEST_Run` is also an application convention. It should exercise the brief's acceptance path, invalid input, persistence and report checks, then write a machine-readable result. Check that result; do not infer success from process termination.

## What this does not prove

A syntax pass, compile result and headless acceptance suite do not prove that the desktop window renders. The default first window must be launched and inspected separately. Use the required screenshot naming from [evidence naming](evidence-naming.md), and keep the runtime capture distinct from a Form Editor preview.

If a command fails, fix the failing gate before adding more features. If a flag or tool path is uncertain, revisit the owning 4D skill rather than guessing; an unrecorded command is not evidence.
