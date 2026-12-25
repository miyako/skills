---
name: 4dlsp
description: >
  Validate and explore 4D source code (.4dm files) using tool4d-lsp-stdio.
  One-shot validation via CLI, or persistent MCP server for completions,
  hover, goto-definition, and more. Look up correct 4D command and OOP
  class member syntax via the 4dlang skill before writing code.
---

# 4D LSP

## Scope

This skill validates 4D source code (`.4dm` files) using the 4D compiler
via `tool4d-lsp-stdio`.

Use this skill after generating or modifying `.4dm` files. The validation
gives feedback from the real 4D engine -- do not rely on
pattern matching or guesswork to verify 4D code. Note that the LSP does
not run the compiled-mode type checker; see "Compiled-mode errors the
LSP does not catch" below.

For form or object methods, also use [4dform's done-gate](../4dform/SKILL.md#definition-of-done)
to check form schema and event wiring; use the [4dcli task router](../4dcli/SKILL.md#task-router)
for compilation and runtime behavior. A syntax check alone cannot establish
that an object method is bound or invoked.

## When to use

- Before writing an unfamiliar 4D command, to look up its correct syntax
  and a compiler-verified example (see "Command lookup" below)
- After generating a new `.4dm` method or class
- After modifying existing `.4dm` code

## When to skip

- Reading code for understanding (no writes)
- Trivial changes: renaming files, moving methods, updating comments only

## Tool location

Prefer `tools/4dlsp/tool4d-lsp-stdio` over any system-installed copy. If
`tools/4dlsp/tool4d-lsp-stdio` does not exist, provision it first by reading
`skills/4dtools/SKILL.md`.

```sh
test -x tools/4dlsp/tool4d-lsp-stdio
```

On Windows, check for `tools\4dlsp\tool4d-lsp-stdio.exe`.

## Prerequisites

Before every LSP start, check the target project's
`Project/Sources/dependencies.json` (relative to that project's root, not
necessarily the repository root). If it declares dependencies that need
staging, follow [4dcomponents](../4dcomponents/SKILL.md) first. Restart an
existing LSP session after staging so it loads the components.

`tool4d-lsp-stdio` requires **tool4d** (the headless 4D runtime). It
searches for tool4d automatically in this order:

1. `--tool` argument or `TOOL4D_PATH` environment variable
2. System PATH
3. VS Code 4D Analyzer extension storage
   - macOS: `~/Library/Application Support/Code/User/globalStorage/4d.4d-analyzer/tool4d/`
   - Windows: `%APPDATA%/Code/User/globalStorage/4d.4d-analyzer/tool4d/`
   - Linux: `~/.config/Code/User/globalStorage/4d.4d-analyzer/tool4d/`
4. Conventional application locations
   - macOS: `/Applications/4D*.app` and `~/Applications/4D*.app`
   - Windows: `%ProgramFiles%\4D\<version>\tool4d\`
   - Linux: `/opt/4d/`, `/opt/4D*/`, `/usr/local/bin/`

Discovery takes the first hit in that order, not the newest build, and
gives no warning: on a 21 R5 project with 4D 21 R5 installed, it silently
chose the 4D Analyzer extension's 21 R4 copy. An older build reports false
errors on newer syntax (21 R4 flagged the 21 R5 fourth parameter of
`OBJECT SET RGB COLORS`; 21 R5 reported nothing), so before fixing such a
diagnostic, check which tool4d the run used.

**Pin the build; do not rely on discovery.** Use a tool4d at least as new
as the project's `compatibilityVersion`: for every run, pass `--tool` (or
set `TOOL4D_PATH` in the same shell command) with the tool4d of the release
the project targets, and read the first stderr line, which names the build
used:

```sh
tools/4dlsp/tool4d-lsp-stdio check-syntax --workspace Project \
  --tool "/Applications/4D 21 R5 (100189)/tool4d.app/Contents/MacOS/tool4d"
# tool4d-lsp-stdio: using ... tool4d at <path>   <- check the version in this path
```

An `export TOOL4D_PATH=...` does not survive into the next command when each
command runs in a fresh shell; see "Pointing `4dlsp` at it" in
`skills/4dcli/SKILL.md`.

A clean result proves nothing until the checker has reported a deliberate
error once (negative control) on the same build.

The reverse also holds: a reported error does not always prove the file is
broken. On 21.2 LTS build 21.100691, one-shot `validate` repeatedly reported
`Syntax error` for a method that ran successfully to completion under the
same `tool4d`, with line numbers that drifted between runs (flagging
different `var` declaration lines each time) while the identical declaration
pattern in other methods of the same project validated clean. When a
diagnostic contradicts a successful runtime run, re-check by running the
method (or a copy of it under a different name) before rewriting correct
code.

Discovery finds a tool4d installed by the 4D Analyzer VS Code extension
without configuration, but that copy may be older than the project (see
above). A tool4d inside an installer folder is not matched by the
`/Applications/4D*.app` pattern and won't be found without `--tool`.
Installer folders carry the build number
(`--tool "/Applications/4D 21 R5 (100189)/tool4d.app/Contents/MacOS/tool4d"`);
see "Binary Paths" in `skills/4dcli/SKILL.md`. On macOS the path is the
**binary inside the bundle** (`.../tool4d.app/Contents/MacOS/tool4d`):
pointing at `tool4d.app` fails with "tool4d path is not a file".

## Command lookup (before writing code)

Before writing or fixing a call to an unfamiliar 4D command or OOP class
member, look it up with the `4dlang` skill (`skills/4dlang/SKILL.md`)
instead of guessing at its syntax from training data. It wraps
deterministic, offline references over compiler-verified 4D command and
class IRs and returns real overload signatures plus a `tool4d`-verified
example. This is a **lookup aid for getting syntax right the first time**
-- it is not a substitute for `validate`/`check-syntax` below. Always
still validate the code you write; do not treat a lookup result alone as
proof the code compiles.

## Validate command

Use the `validate` subcommand to check `.4dm` files in a single call:

```sh
tools/4dlsp/tool4d-lsp-stdio validate --workspace Project/ Sources/Methods/myMethod.4dm
```

Or point directly at the `.4DProject` file. A relative `--project` needs
`--workspace` as well (otherwise: `a relative --project path requires
--workspace`); file arguments are relative to the workspace:

```sh
tools/4dlsp/tool4d-lsp-stdio validate \
  --workspace Project/ \
  --project Project/MyApp.4DProject \
  Sources/Methods/myMethod.4dm
```

**The `.4DProject` file must sit at `Project/<Name>.4DProject`, beside
`Project/Sources/`.** If it is left inside `Project/Sources/` (or otherwise
unresolvable), `validate` and `check-syntax` still exit `0` and report
**0 diagnostics — including for deliberately broken files** (observed on
21.2 LTS build 100695: a garbage-syntax file validated clean until the
project file was moved to `Project/`, then reported `Syntax error` at the
expected line). Run a negative control through the same batch before
trusting a clean result; if the control also comes back clean, fix the
project path, not the code.

### Multiple files

Pass multiple file paths to validate them all in one session:

```sh
tools/4dlsp/tool4d-lsp-stdio validate --workspace Project/ \
  Sources/Methods/method1.4dm \
  Sources/Methods/method2.4dm \
  Sources/Classes/MyClass.4dm
```

This starts tool4d once and validates all files before shutting down.

### Output format

Human-readable output (default):

```
Sources/Methods/myMethod.4dm:6:1: error: Unknown command: ALRT
Sources/Methods/myMethod.4dm:10:5: warning: Variable not declared
```

Format: `file:line:col: severity: message`

JSON output with `--json`:

```sh
tools/4dlsp/tool4d-lsp-stdio validate --json --workspace Project/ Sources/Methods/myMethod.4dm
```

### Exit codes

Documented: `0` for no errors (warnings allowed), `1` for one or more
errors. Observed: `validate` and `check-syntax` exit `0` with errors
present, so gate on the parsed output, not the exit code (see "Important
notes").

### Interpreting results

- **error** -- code will not compile. Must fix before reporting success.
- **warning** -- code compiles but may have issues. Report to user but
  do not block on warnings.
- **info** / **hint** -- informational. Ignore unless relevant to the task.
- A bare **"Syntax error"** on a line that calls a command usually means
  the command name does not exist (observed: `Get localized document path`;
  the real name is `Localized document path`). Look the name up with
  `4dlang` rather than rewriting the line.
- **"Undeclared property 'x' used"** in an object or form method of a
  form with a `formClass`: `Form` is typed by that class, so declare the
  property in the class (`property quotas : Object`). Details:
  `skills/4dform/references/form-concepts.md` ("Property Declarations and
  Compiler Warnings").
- **Entity-class warnings in `--dataless` mode are model-not-loaded
  noise, not defects.** Without the data model, the validator does not
  know the entity base class, so every inherited member read on a
  `<Dataclass>Entity.4dm` file -- `$this.save()`, `.drop()`, `.getKey()` --
  reports `warning: The function or property save does not exist on type
  cs.ChildrenEntity. (550.2)`, and form-object dataSources referencing
  entity attributes report `Undeclared property`. The class header
  (`Class extends Entity`) and the catalog are only loaded with the real
  model, so validate those files in a run with `--dataless` **false**
  (or treat these two warning families as expected noise and require a
  negative control -- rerun a known-good file to confirm the noise
  baseline -- before believing any warning). Measured on 21.2 LTS
  (100691).

## Check-syntax command (project-wide)

`validate` requires a specific list of files. Use the `check-syntax`
subcommand instead when you want a project-wide compile-check pass
without knowing or listing every `.4dm` file yourself -- e.g. after a
refactor that may have touched files you didn't explicitly edit, or when
asked "does the whole project still compile?".

`check-syntax` wraps the LSP's `experimental/checkSyntax` request (a
project-wide check), as opposed to `validate`, which pulls diagnostics
per file via `textDocument/diagnostic`. It accepts the same
`--tool`/`--project`/`--workspace`/`--port`/`--startup-timeout`/
`--shutdown-timeout`/`--skip-onstartup`/`--dataless`/`--log-level`/
`--json` flags as `validate`.

`--dataless` and `--skip-onstartup` take a value; a bare flag is rejected:

```sh
tools/4dlsp/tool4d-lsp-stdio check-syntax --workspace Project/ --dataless true --skip-onstartup true
```

`[FILES]...` is **optional** for `check-syntax` (unlike `validate`,
where it's required):

```sh
# Project-wide check, no files needed:
tools/4dlsp/tool4d-lsp-stdio check-syntax --workspace Project/

# Anchor on specific file(s) you just edited:
tools/4dlsp/tool4d-lsp-stdio check-syntax --workspace Project/ \
  Sources/Methods/myMethod.4dm
```

- If files are given, each is opened via `didOpen` first (so the server
  has at least one known/open document as a valid anchor URI).
- If omitted, the tool automatically picks the first `.4dm` file found
  under `Sources/` (falling back to the project root if no `Sources/`
  directory exists) and opens that as the anchor document.
  > **Anchor failure mode** (tool4d 21.2 LTS build 100694, macOS):
  > when `--workspace` points at a repository root that has no `Sources/`
  > directory of its own, the fallback can anchor on an unrelated `.4dm`
  > file -- for example a skill asset inside an `.agents` submodule
  > -- and the session fails with `failed to fill whole buffer`. Point
  > `--workspace` at the `Project/` folder, or pass an explicit file, in
  > such layouts.
- Exactly **one** `experimental/checkSyntax` request is sent (not one
  per file), anchored at the first opened document. Per the 4D Analyzer
  VS Code extension's own usage of this request, the anchor document is
  arbitrary -- the response is project-wide regardless of which
  document was passed.

### Output format

Non-JSON output mirrors `validate`'s per-file `got N diagnostic(s) for
<path>` logging style, plus a `previously opened: true/false` note per
file in the report -- useful because the response may include
diagnostics for files that were never explicitly `didOpen`'d by this
process.

`--json` output normalizes the upstream `WorkspaceDiagnosticReport`
shape to match `validate --json`'s contract exactly:

```json
[{"uri": "...", "diagnostics": [...]}]
```

(Upstream nests entries as `{ items: [{ uri, version, kind: "full",
items: Diagnostic[] }, ...] }` -- note the inner per-file diagnostics
field is itself named `items` upstream; this CLI renames it to
`diagnostics` in its own JSON output, matching `validate`.)

Exit codes follow the same convention as `validate`: `0` whether or not
diagnostics were found (as long as the session ran cleanly), nonzero
only for real transport/protocol failures.

> **Verified project-wide** (tool4d-lsp-stdio 0.3.0, tool4d 21 R5 build
> 100189, macOS): `check-syntax --workspace Project/` with no anchor files
> reported diagnostics for every `.4dm` in a ~50-file project (all
> "previously opened: false"), including a syntax error in a method never
> opened by the process, in about 10 s. Keep `validate` for the files you
> just changed and for per-file chunking on very large projects.

### `validate` vs `check-syntax`

- **`validate`** -- check specific files you just wrote or modified;
  files are required.
- **`check-syntax`** -- check the whole project's syntax in one pass
  without listing every file; files are optional and only serve as an
  anchor document.

### Compiled-mode errors the LSP does not catch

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

1. Enable it once in `Project/Sources/settings.4DSettings`:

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

### Compiling headless with `Compile project` (measured, 21.2 LTS 100695)

The `Compile project` command runs the full compiled-mode type checker
from a startup method — no GUI, no error-file setting. The recipe is
`skills/4dcli/SKILL.md`, "Compile Check" (tool4d, `--dataless`). On failure
`$status.errors` is a collection of objects whose property set varies (no
`.file` for project methods): dump each with `JSON Stringify($err)` instead
of field access.

On one 21.2 LTS (100695) project tool4d intercepted the compiler's progress
`MESSAGE` and aborted the method even under `MESSAGES OFF`; there, drive it
with the **full 4D binary** (`4D --headless`) instead. With the full
binary, write the verdict to a file (`File(...).setText(JSON
Stringify($status; *))`) — it does not reliably wire `LOG EVENT` to
stdout — and kill the process by its project path afterwards: in that run
`QUIT 4D` hung (unlike under tool4d) and the instance kept the data file
locked, which then blocks every other headless run against that
data file. A full pass takes a few minutes. The gate catches what
`validate`/`check-syntax` pass: `throw("text")`, `CONFIRM(...)#1` and
similar compiled-mode type errors all report 0 diagnostics from the LSP
but fail `Compile project` with タイプが一致しません. Validate the gate
itself with a negative control (reintroduce a known-bad line, expect
`success: false`) before trusting clean results.

## Diagnostics scope

`--diagnostics-scope <document|workspace>` controls how much of the
project the LSP `initialize` request asks tool4d to diagnose. It
defaults to `workspace` (the prior, unconditional behavior), so existing
commands and examples above are unaffected unless you pass it
explicitly.

- `workspace` (default) -- diagnostics/checks apply project-wide.
- `document` -- diagnostics/checks are scoped to documents this session
  explicitly opens (via `didOpen`), narrower than workspace scope.

```sh
tools/4dlsp/tool4d-lsp-stdio check-syntax --workspace Project/ --diagnostics-scope document
```

This flag is available on `validate`, `check-syntax`, `mcp`, `hover`,
`completion`, `goto-definition`, `document-symbols`, and
`install-components` -- i.e. every subcommand that builds its own
`initialize` request. It mirrors the non-standard
`initializationOptions.diagnostics.scope` option the 4D Analyzer VS Code
extension sends to the LSP server.

> **Runtime effect not independently verified:** it is confirmed that
> this flag correctly threads the option through to the LSP
> `initialize` request, matching what the real VS Code extension sends.
> Whether `document` scope actually narrows diagnostics further (or
> affects performance) against a live tool4d server has not been
> empirically verified in this environment -- treat the behavioral
> description above as the LSP option's intent, not a confirmed
> guarantee.

### Expected unknowns for source components

`validate` and `check-syntax` only know the metadata of **compiled** components.
A component vendored in `Components/` as source (no `Libraries/lib4d-*.dylib`),
or one loaded from a local uninstalled folder, still resolves at runtime, but
the analyzer reports every use of one of its classes:

```
Sources/Classes/MyScene.4dm:21:19: error: The class cs.SomeComponent.SomeClass is unknown.
```

Compiled release builds staged by hand in `Components/` (unzipped
`.4dbase` from a component's GitHub release, e.g. `cs.AIKit`, `cs.llama`,
`cs.event`) were also reported unknown although tool4d resolved them at
runtime. Run `install-components` first; if they stay unknown, apply the
rule below.

Treat this as an analyzer limitation, not a code error: the constructors are
resolved when the host actually loads the component. Do not silence it by
adding fake class declarations or by avoiding the namespace -- both make the
code wrong for the real runtime. Confirm with one real host or `tool4d` run of
the construction instead.

Each member read on such a class comes with its own follow-on diagnostic, for
example:

```
warning: The function or property version does not exist on type cs.Overlay.Overlay. (550.2)
warning: Undeclared property 'done' used. (550.26)
```

Those are consequences of the unknown type, not separate defects, and
loosening the declaration to `Object` is not a fix: it trades one honest
diagnostic for a silently unchecked call that keeps the same runtime
behaviour. Grep the `cs.<namespace>` lines out of the gate, keep the real
types, and let the compiler/runtime resolution be the evidence.

## Install-components command

`install-components` wraps the custom `dependency/installComponents`
LSP notification -- the same one the 4D Analyzer VS Code extension's
`DependencyManager` sends after downloading a project's dependencies
via `dependencies.json`.

> **This is not a full dependency manager.** `install-components` does
> **not** fetch or download anything itself. It assumes the project's
> components are already present on disk -- fetched out-of-band, or by
> a prior IDE/VS Code session -- and just tells tool4d to (re)load them.
> Use [4dcomponents](../4dcomponents/SKILL.md) to resolve and download
> dependencies before starting or reloading the LSP.

```sh
tools/4dlsp/tool4d-lsp-stdio install-components --workspace Project/
```

Unlike `validate`/`check-syntax`, `install-components` takes **no
`[FILES]...` argument** -- it always targets the resolved project
(`.4DProject` file) as a whole, not individual source files.

### Behavior

- Sends `dependency/installComponents` with `{"uri": <project's
  .4DProject file URI>}` -- the project file itself, not a source file,
  matching what the VS Code extension's `commands.ts`
  (`fetchProjectForCommand`) sends.
- Waits for the matching `dependency/installComponents/done`
  notification before exiting successfully.
- If tool4d asks the client to re-send via
  `dependency/installComponents/before` (a real protocol behavior
  confirmed in `DependencyManager.ts`'s own notification handler), the
  subcommand automatically re-sends `installComponents` and keeps
  waiting -- no action needed on your part.

### Flags

Accepts the same `--tool`/`--project`/`--workspace`/`--port`/
`--startup-timeout`/`--shutdown-timeout`/`--skip-onstartup`/
`--dataless`/`--log-level`/`--diagnostics-scope`/`--json` flags as
`check-syntax`/`validate`, plus one flag specific to this command:

- `--install-timeout <seconds>` (default `300`) -- how long to wait for
  `installComponents/done`. Installs can take much longer than a
  compile check, hence the separate, longer default from
  `--startup-timeout`/`--shutdown-timeout`.

### Output format

Non-JSON output prints a single line on success:

```
Project/MyApp.4DProject: components installed
```

`--json` output is a single JSON **object**, not an array like
`validate --json`/`check-syntax --json` -- there's only one project per
invocation, no per-file breakdown:

```json
{"uri": "file:///.../MyApp.4DProject", "installed": true}
```

### Exit codes

- `0` -- `installComponents/done` received within `--install-timeout`.
- nonzero -- any transport/protocol failure, or a timeout waiting for
  `done`.

Unlike `validate`/`check-syntax`, there is no diagnostics-found/
diagnostics-not-found duality here -- `install-components` either
confirms the install completed or fails outright.

> **Observed failure, exit code 0 anyway** (tool4d-lsp-stdio 0.3.0,
> tool4d 21.2 LTS build 100694, macOS ARM64): the run
> aborted with `waiting for dependency/installComponents/done: failed to
> read LSP header: Resource temporarily unavailable (os error 35)` and
> the process still exited `0`. A zero exit is therefore not proof of an
> install; check the success line (or `--json` `installed: true`) and,
> when the notification never arrives, stage the component manually
> instead -- unpack the release ZIP and map it through
> `environment4d.json`, which `tool4d` honours and the IDE ignores.

## Workflow

1. Before writing unfamiliar 4D code, look up correct command or class
   member syntax with the `4dlang` skill (see "Command lookup" above)
2. Write or modify `.4dm` files
3. Run `validate` on all modified files (or `check-syntax` for a
   project-wide pass -- see above)
4. If errors: fix the code based on error messages, re-validate
5. Repeat until no `error` diagnostics remain (not until exit code 0;
   see "Exit codes")
6. Report success to user

## Windows

On Windows, use `tools\4dlsp\tool4d-lsp-stdio.exe`:

```powershell
tools\4dlsp\tool4d-lsp-stdio.exe validate --workspace Project\ Sources\Methods\myMethod.4dm
```

## Linux

On Linux, tool4d is available for CI and GitHub Codespaces. Use the same
syntax as macOS:

```sh
tools/4dlsp/tool4d-lsp-stdio validate --workspace Project/ Sources/Methods/myMethod.4dm
```

## Important notes

- The validator uses the real 4D compiler. Its diagnostics are authoritative.
  Do not second-guess them.
- tool4d may take a few seconds to start (it loads the project). The default
  startup timeout is 30 seconds.
- Gate on the parsed output (`--json`: every `diagnostics` array empty),
  never on the exit code: `validate` and `check-syntax` exit `0` with
  errors present.
- **Include a negative control in every batch.** A file with a deliberate
  syntax error should produce exactly one diagnostic; if it produces none,
  the run analyzed nothing (misplaced `.4DProject`, wrong `--workspace`,
  wrong `--tool`) and the clean result for the real files is meaningless.
  Put the control **inside the workspace**: a file argument outside the
  `--workspace` directory is silently skipped and still reported as
  `got 0 diagnostic(s)` (observed with a `/tmp/...` control and
  `--workspace .`).
- With `validate`, pass only the files you created or modified; use
  `check-syntax` when a project-wide pass is wanted.
- **`validate` reporting 0 errors does not guarantee every command is
  current.** Some obsolete/renamed commands (e.g. old commands replaced by
  a newer equivalent) may not surface as a compile error. If you are
  unsure whether a specific command is real or current -- especially one
  from training data, an older 4D version, or unfamiliar code -- confirm
  it with `hover` (one-shot subcommand or MCP tool, see below) rather than relying on
  `validate` alone. `hover` returning "No hover information available"
  for a command-shaped token is a strong signal it is not recognized.
- **Component classes can be unresolvable.** `check-syntax` may report
  `The class cs.Ns.Class is unknown` for component references; see "Expected
  unknowns for source components" for when and why. They are not a host-code
  defect: triage them out of the gate (`grep -v 'cs\.'`) and prove the
  component really loads by calling it at runtime.
- A clean `check-syntax` also hides genuine prototype traps until runtime:
  `Round` requires its places argument (`Round(x; 0)`), 4D classes have no
  static members (`cs.Name.method()` is invalid -- use
  `cs.Name.new().method()`), a `.4dm` class file must not start with a raw
  `Class` line, and assigning a mismatched type to a typed local raises
  `[15]` at runtime while the method continues with a Null. `validate` is a
  compile gate, not a type checker.
- **An unterminated string literal is invisible to every tool.** 4D
  closes a string at the end of the line, so
  `$x:=$a+" · detail` (missing closing `"`) gets 0 diagnostics from
  `validate` and `check-syntax`, and runs without error under tool4d
  (reproduced on 21.2 LTS). Nothing fails, so a green run proves nothing
  about it; the only symptom is the stray quote when the line is read.
  After editing code that builds strings, check by eye or with a quick
  scan for lines with an odd number of `"` outside comments, and fix the
  line rather than relying on the tooling.
- For unfamiliar commands or class members, prefer looking them up with
  the `4dlang` skill (see "Command lookup" above) before writing code
  at all -- it returns the authoritative overload signature and a
  compiler-verified example, which is more useful upfront than
  discovering a syntax mistake after the fact via `validate`/`hover`.

## When to use code intelligence

Use the one-shot `hover`/`completion`/`goto-definition`/`document-symbols`
subcommands (see "MCP server" below) in these situations:

- **Before using a 4D command you are not certain about** -- `hover` a
  similar command in existing code to check its signature and arguments
  (or look it up with the `4dlang` skill first).
- **When you encounter an unfamiliar command** while reading code -- `hover`
  it instead of guessing what it does.
- **When asked whether existing code is correct** -- do not rely on
  `validate` alone; `hover` every command you are asked to vouch for. "No
  hover information available at this position" means the token is not a
  recognized command, even if `validate` passed.
- **To understand what a project method does** -- `goto-definition`.
- **To see what a file contains before editing it** -- `document-symbols`.
- **While writing new code** -- `completion` at the cursor position.

## Syntax checking vs running code

This skill is the single owner of **syntax checking**: use `validate` for the
files you changed and `check-syntax` for a project-wide pass. Do not write a
startup method or launch a 4D session just to check syntax.

Running code is a different job, owned by the `4dcli` skill: executing a
test method, rendering a form, or a full `Compile project` pass (which also
reports typing errors across the whole project) needs `tool4d` or 4D — for
`Compile project`, fall back to the full 4D binary when tool4d aborts on the
compiler's intercepted progress dialog (see "Compiling headless with
`Compile project`" above). Some
repositories ship their own wrapper script for that; use it for running
tests there, and still use this skill for syntax checks.

**Match the LSP's 4D version to the project's.** The language server is
backed by whichever `tool4d` this skill resolves (check "Prerequisites"),
and it only knows the commands of that tool4d's release. A project whose
`compatibilityVersion` is newer reports every use of a newer command as
`Syntax error` -- observed with `OBJECT SET PADDING` (introduced 21 R5)
under a tool4d 21 R4-backed LSP, on files whose identical copies passed
when validated outside the project. Before treating such an error as a
project defect, confirm the command exists in the project's version
(`4dlang`), then settle it with `4dcli`'s Compile Check on the real 4D
build, which is authoritative for both this and for declarations the LSP
cannot see across methods.

## MCP server

Prefer one-shot commands or a self-managed server; never suggest host
registration. If the user independently requests it, see
[host MCP setup](references/host-mcp.md).

The `mcp` subcommand starts a persistent server that keeps a tool4d LSP
session alive so agents can make repeated calls without the ~8-second
startup cost each time. It also exposes the LSP capabilities directly as
one-shot CLI subcommands (see "One-shot commands" below) -- most agent
tasks should prefer those over talking MCP/JSON-RPC directly.

> **Note:** check `tools/4dlsp/tool4d-lsp-stdio --version` and `--help` to confirm which of
> these subcommands/flags are present in your provisioned build before
> relying on them. Older builds only have `mcp` (stdio, foreground) and
> `validate`; fall back to "No MCP client available" below if `hover`
> etc. are not recognized subcommands.

### One-shot commands

`hover`, `completion`, `goto-definition`, and `document-symbols` work
exactly like `validate` -- no persistent process, no MCP/JSON-RPC
knowledge required:

```sh
tools/4dlsp/tool4d-lsp-stdio hover --project Project/MyApp.4DProject \
  Sources/Methods/myMethod.4dm --line 6 --character 21
tools/4dlsp/tool4d-lsp-stdio completion --workspace Project/ \
  Sources/Methods/myMethod.4dm --line 5 --character 10
tools/4dlsp/tool4d-lsp-stdio goto-definition --workspace Project/ \
  Sources/Methods/myMethod.4dm --line 5 --character 10
tools/4dlsp/tool4d-lsp-stdio document-symbols --workspace Project/ \
  Sources/Methods/myMethod.4dm
```

`--line`/`--character` are zero-based, same as the MCP tool parameters
below. Add `--json` for structured output. These accept the same
`--tool`/`--project`/`--workspace`/`--startup-timeout`/etc. flags as
`validate`.

**File path resolution differs by mode.** With `--project`/`--workspace`
given explicitly (standalone mode), the file argument resolves the same
way as `validate`'s file list -- relative to the workspace/repo root.
Once you attach to a running server by omitting both flags (see below),
the file argument instead resolves relative to **your current working
directory**, since there is no workspace context on that call. A
relative path that doesn't match your cwd fails fast (in well under a
second) with a generic read/parse error that looks like "file not
found" rather than "wrong path base" -- if an attached call fails
quickly and confusingly, pass an **absolute** file path instead of
debugging the relative one.

A relative **`--workspace`** (or `--project`) value can hit the same
kind of confusing failure in standalone mode too, not just the
attached-mode case above -- if a one-shot command fails to locate a file
that demonstrably exists, retry with an absolute `--workspace`/`--project`
path before assuming the command itself is broken.

**Prefer these one-shot commands over hand-rolling MCP/JSON-RPC.** Use
`hover` on any command you're not fully certain is current -- `validate`
alone can miss obsolete/renamed commands (see Important notes above).

#### Locating a character position

`--line`/`--character` must point at the exact token you want to check.
**Do not find this by trial and error** (e.g. calling `hover` repeatedly
across a range of `--character` values until one returns real info) --
each call is a full request and, in standalone mode, an ~8-second tool4d
startup; scanning a dozen columns one call at a time multiplies both the
call count and the wall-clock time for no reason. Compute the offset
once from the file text instead, then call `hover` exactly once:

```sh
# 0-based line number of the line containing the token (grep -n is 1-based, subtract 1):
grep -n "Count tables" Sources/Methods/myMethod.4dm
# 0-based character offset of the token's first character on that line:
python3 -c "print(open('Sources/Methods/myMethod.4dm').readlines()[LINE].index('Count tables'))"
```

Then call `hover`/`completion`/`goto-definition` once with the resulting
`--line`/`--character`. If you're unsure of the exact spelling of a
command (e.g. it might be a substring of a longer identifier), narrow
with `grep -bo` on that one line, or use `document-symbols` first to see
what tokens 4D itself recognizes on the line, rather than sweeping
character positions with `hover`.

### Reusing a running server (faster repeated calls)

Omit **both** `--project` and `--workspace` on any one-shot subcommand
(including `validate`) to attach to an already-running persistent server
for the current project instead of starting a new tool4d process:

```sh
tools/4dlsp/tool4d-lsp-stdio hover Sources/Methods/myMethod.4dm --line 6 --character 21
```

If no server is running, this fails with a clear error telling you to
start one with `mcp` or pass `--project`/`--workspace` to run standalone.
Use this pattern in a multi-step task (many hover/completion calls across
one session) to pay the tool4d startup cost once instead of per call.

### Starting a persistent server for a task

Running `mcp --project ...` (or `--workspace ...`) directly daemonizes:
it forks into the background, binds the discoverable socket that attached
calls use (see "Reusing a running server"), and prints the PID (and socket path) to stdout, then returns control.

```sh
tools/4dlsp/tool4d-lsp-stdio mcp --project Project/MyApp.4DProject
# -> pid=12345 socket=/tmp/tool4d-lsp-<hash>.sock
```

> If daemonize/attach is unreliable in the installed build, use one-shot
> subcommands with `--project`/`--workspace` on every call, or run
> `mcp --foreground`.

Use this at the start of a multi-step `.4dm` task, then call one-shot
subcommands without `--project`/`--workspace` for the rest of the task.
Stop it when done:

```sh
tools/4dlsp/tool4d-lsp-stdio mcp --stop --project Project/MyApp.4DProject
# or: kill <pid>
```

A daemonized server also self-terminates after an idle timeout as a
safety net if you forget to stop it.

**`mcp --stop` returns before shutdown is guaranteed complete.** The
worker and its tool4d child process may still be alive for a few
seconds after `--stop` prints its confirmation -- shutdown happens
asynchronously. If you need to verify no leftover process remains
(e.g. before starting a fresh server, or at the end of a task), poll
`ps` a couple of times with a short delay rather than checking
immediately once and concluding cleanup failed.

**Start it once per task, and pick one flag consistently.** Use either
`--project` or `--workspace` to start it (whichever you prefer), but do
not call `mcp` again mid-task to "restart" or switch flags -- if a
server is already running for this project, starting another is
redundant (and any in-flight attached calls may momentarily target the
wrong instance). If you're unsure whether one is already running,
either just try an attached one-shot call first (it fails clearly if
none exists, see above) or call `mcp --stop` before starting a fresh
one -- don't leave multiple starts/stops interleaved with your actual
work.

**For hosts with a native MCP client** that want to attach to this
server's stdio directly (JSON-RPC over stdin/stdout) instead of a
detached background process, pass `--foreground` to keep the original
(pre-daemonizing) behavior:

```sh
tools/4dlsp/tool4d-lsp-stdio mcp --foreground --workspace Project/
```

### When to use one-shot vs a persistent server vs validate

- **No `.4dm` command verification needed** -- use `validate` alone.
- **A few `hover`/`completion`/`goto-definition` checks in one task** --
  use the one-shot subcommands directly with `--project`/`--workspace`;
  the per-call startup cost is fine for a handful of calls.
- **Many LSP checks across one task** (e.g. reviewing every command in a
  file) -- start a persistent server once (`mcp --project ...`), then call
  one-shot subcommands without `--project`/`--workspace` for the rest of
  the task, and stop the server (`mcp --stop`) when done. On a build that
  predates the daemonize fix (see the 0.3.0 note above), keep passing
  `--project`/`--workspace` on every call instead.
- **Host has a native MCP client already configured** for this server --
  use its MCP tools directly instead of shelling out to any of the
  above; do not spawn a duplicate `tools/4dlsp/tool4d-lsp-stdio mcp` process
  yourself in that case.

### MCP protocol details (for `--foreground` / native MCP clients only)

The server runs on stdio using the MCP protocol (JSON-RPC 2.0), framed as
**newline-delimited JSON** (one JSON object per line) -- not the
`Content-Length:` header framing used by the LSP protocol itself.

It exposes these tools:

| Tool | Description |
|------|-------------|
| `validate` | Check `.4dm` files for syntax errors |
| `check-syntax` | Project-wide compile-check (see "Check-syntax command" above) |
| `completion` | Code completion at a position |
| `hover` | Documentation / type signature at a position |
| `goto_definition` | Find where a symbol is defined |
| `document_symbols` | List all symbols in a file |
| `open_file` | Open a file in the LSP session |
| `close_file` | Close a file from the LSP session |

### Tool parameters

**validate**
```json
{ "files": ["Sources/Methods/myMethod.4dm"] }
```

**completion / hover / goto_definition**
```json
{ "file": "Sources/Methods/myMethod.4dm", "line": 5, "character": 10 }
```
Line and character are zero-based.

**document_symbols / open_file / close_file**
```json
{ "file": "Sources/Methods/myMethod.4dm" }
```

### No MCP client available (older builds only)

If your provisioned build doesn't have the one-shot subcommands above
(`hover`, `completion`, etc. as top-level subcommands) and your host has
no native MCP client either, drive the newline-delimited JSON-RPC
protocol directly over the `mcp --foreground` subprocess's stdin/stdout
(write one JSON object per line, read one JSON object per line back).
Any language works; example in Python:

```python
proc.stdin.write(json.dumps(request) + "\n"); proc.stdin.flush()
response = json.loads(proc.stdout.readline())
```

Handshake before any tool call: send `initialize` (id +
`protocolVersion`, `capabilities`, `clientInfo`) → read the response →
send `notifications/initialized` (no id) → send `tools/call` requests
(e.g. `{"name":"hover","arguments":{...}}`).

Prefer provisioning a newer `tool4d-lsp-stdio` build with the one-shot
subcommands over this fallback -- see `skills/4dtools/SKILL.md`.

### Notes

- Files must be opened (`open_file` or `validate`) before `completion`,
  `hover`, or `goto_definition` will return results, when using the MCP
  tools directly. The one-shot CLI subcommands handle this automatically.
- All file paths are relative to the workspace (the `Project/` directory)
  unless an absolute path is given.
