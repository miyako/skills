---
name: 4dcli
description: >
  Run a 4D project from the command line with tool4d or the full 4D
  application: the invocation protocol to follow, a task router, version
  requirements, binary paths, flags, startup-method patterns, automated
  testing, and the DIALOG + CALL FORM render cycle.
  Ships installable source for eight ready-made startup methods that
  capture or execute a form. Use when executing 4D code headlessly,
  capturing form output, or wiring 4D into CI.
---

# 4D Command Line

## Scope

This skill covers **invoking** a 4D project from a shell -- the `tool4d`
and `4D` binaries, their flags, and the startup-method patterns that make
a headless run produce observable output.

It also ships the source of eight ready-made startup methods in `assets/`,
which a project must contain before it can be driven this way. See
"Bundled Startup Methods".

It does not cover:

* the skillset's own helper binaries -- see `skills/4dtools/SKILL.md`
* syntax checking `.4dm` files -- use `check-syntax` in
  `skills/4dlsp/SKILL.md`, which does this without writing a startup
  method or running a CLI session by hand
* 4D command and class syntax -- see `skills/4dlang/SKILL.md`
* what a captured form image actually shows -- see
  `skills/4dform/references/screenshot-rendering.md`

Reference: https://developer.4d.com/docs/Admin/cli

## Task Router

Before every tool4d start, check the target project's
`Project/Sources/dependencies.json` (relative to that project's root, not
necessarily the repository root). If it declares dependencies that need
staging, follow [4dcomponents](../4dcomponents/SKILL.md) first.

Find the row for what you are trying to do. Open the section it names,
and use the binary it names. Choosing the wrong binary is a real and
confusing failure, not a style preference -- see "Choosing the Right
Engine".

| Task | Open | Binary |
|---|---|---|
| Verify form / object method bindings and events before testing behavior | [4dform done-gate](../4dform/SKILL.md#definition-of-done), then "Automated Testing" | none for wiring checks; `tool4d` or `4D` for runtime |
| Quickly assess a `.4DForm` visually before requesting a 4D-produced second opinion | `skills/4dform/SKILL.md`, "Visual Assessment: Quick Preview First" | `fourdform` (macOS/Windows; static reference preview, not a native screenshot) |
| Capture a form to PNG as the Form Editor draws it | [Contracts](references/bundled-startup-methods.md#contracts) -> `project_form_to_image` | `tool4d` |
| Print a form to PDF with stylesheets applied | [Contracts](references/bundled-startup-methods.md#contracts) -> `print_form_to_file` | `tool4d` |
| Screenshot a form as it looks *after* `On Load` | [The `dialog_screenshot` chain](references/bundled-startup-methods.md#the-dialog-screenshot-chain), Pattern 4 | `4D`, **no** `--headless` |
| Screenshot a `formClass` form, or a form in a given UI language | [Contracts](references/bundled-startup-methods.md#contracts) -> `dialog_screenshot_with_data` | `4D`, **no** `--headless` |
| Capture a window of a running app (`MODIFY SELECTION`, app dialogs); blank-looking or transparent PNGs | Pattern 4, "Windows Owned by Another Process", "Transparent Window Background" | `4D` |
| Dump the `Form` object as JSON at runtime | [Contracts](references/bundled-startup-methods.md#contracts) -> `run_project_form` | `4D`, **no** `--headless` |
| Run an automated test suite | "Automated Testing" | `tool4d` |
| Compile a project that declares a component dependency | "Compiling with a Component Dependency" | `tool4d` (with limits), `4D` IDE |
| Run 4D code that needs no UI at all | Pattern 1 | `tool4d` |
| Run a batch task that needs no `DIALOG` but needs the full app | "Choosing the Right Engine" | `4D --headless` (licensed) |
| Diagnose Primary Key Manager / journal prompts or prepare a disposable native probe | [4dcatalog: Journaling and Disposable Probes](../4dcatalog/SKILL.md#journaling-and-disposable-probes) | none (diagnosis); full `4D` for features absent from tool4d |
| Install a bundled startup method into a project | [Installing a Bundled Method](references/bundled-startup-methods.md#installing-a-bundled-method) | none |
| Write your own startup method | "Startup-Method Patterns" | task-dependent; see "Choosing the Right Engine" |
| Pass an argument into a startup method | Pattern 3, "Flags" | task-dependent |
| Pass a path into a startup method, or resolve a structure-not-found error | "Path Arguments" | task-dependent |
| A headless run exits non-zero with no output, or stops part-way | "When a Startup Method Dies With No Output" | the engine you already chose |
| Decide where a run may write its output | "Writing Output Files" | none |
| Decide which version a feature needs | "Version Requirements" | none |
| Compile the whole project and read the result | "Compile Check" | `tool4d` |
| Obtain or install tool4d | "Obtaining tool4d" | none |
| Make an installed tool4d visible to `4dlsp` | "Pointing `4dlsp` at it" | none |
| Understand what a capture actually *shows* | `skills/4dform/references/screenshot-rendering.md` | none |
| Open the full 4D app on the user's desktop without stealing focus, capture only its own window by PID, let it quit itself; stop helper servers (llama-server) a run started | `references/shared-desktop.md` | `4D` (GUI) |

### Reading budget

Start with this router and the sections your row names. Read additional
sections when the task or a validation result requires them; reading the
entire file is not normally necessary.

There is nothing to remember across turns. If you lose context, re-enter
at PHASE: ROUTE and read the row for the current task again. Do not try
to reconstruct what you had already read.

## Invocation Protocol

Follow these four phases in order. Announce the phase before each action,
for example:

```
PHASE: PREFLIGHT -- locating tool4d and confirming its build
```

The announcement is not decoration. If you cannot name the phase you are
in, you have drifted, and drifting into open-ended exploration is the
known failure mode for this task.

### PHASE: ROUTE (one step)

Read the Task Router above. Name the task, the section you will open, and
the binary the row requires. Do not list directories to "see what is
there" -- the layout of this skill and of a 4D project is fixed and is
given in this file.

### PHASE: PREFLIGHT (before any invocation)

Establish all four of these before running anything. Each is a command,
not a judgement:

1. **A binary exists.** Prefer an installation already on the host, and
   check for one *before* downloading anything (see "Obtaining tool4d",
   Step 1). On macOS the conventional layout is:

   ```sh
   ls -d /Applications/4D* 2>/dev/null
   test -x tools/4dcli/tool4d.app/Contents/MacOS/tool4d
   ```

2. **Its version satisfies the task.** Both binaries accept `--version`,
   print one line and exit `0`:

   ```sh
   "/Applications/4D 21 R3/tool4d.app/Contents/MacOS/tool4d" --version
   # 21 R3 build 21R3.100186
   ```

   Compare the build number against "Version Requirements" -- that
   section is stated in build numbers for this reason. Verified on macOS
   with 21 R3; the flag has not been checked on Windows or Linux, so
   treat a failure there as unknown rather than as a broken install, and
   fall back to the version carried in the install path.

3. **The project path resolves**, and the startup method the task needs
   is present in it:

   ```sh
   test -f "<project>/Project/Sources/Methods/<name>.4dm"
   ```

   If it is absent, install it first -- see "Installing a Bundled
   Method". A missing startup method is not an error 4D reports usefully.

4. **The output path is inside the project scope**, or you have accepted
   the sandboxing risk described under "Writing Output Files".

### PHASE: INVOKE (one command)

Run the command once, in the foreground, and keep its exit code. Always
pass `--dataless` when the project may be open elsewhere.

Do not re-run an unchanged command. If it failed, change something first
-- the project, the method, the arguments or the binary -- and say what
you changed.

### PHASE: VERIFY

Run the done-gate under "Definition of Done". The task is not finished
until it passes, and a command that appeared to succeed is not evidence
on its own.

## Stuck Detector

This detector applies to **research** -- PHASE: ROUTE and PHASE:
PREFLIGHT. It never restricts legitimate repeated work. Re-running a
command after fixing the project, reading back an output file you just
produced, re-checking a version after installing a different build, and
enumerating output files during the done-gate are all normal and
expected.

While researching, any of these means **stop and reassess the next step**:

* You are about to request a download URL that differs from one that
  just returned `404` only in how the branch or version is spelled. A
  `404` means the branch/version pair is wrong, or that version is not
  publicly released -- betas are not published at that endpoint.
  Re-check the pairing table under "Obtaining tool4d" **once**. If your
  target pair is not in that table, **stop and report** -- do not
  enumerate variants. There is no directory listing at that endpoint, so
  guessing cannot converge, and probing variants has already led to the
  false conclusion that the endpoint serves no R-releases. It does.
* You are about to re-run an identical command, unchanged, expecting
  different output.
* You are about to download tool4d without having completed PREFLIGHT
  step 1 on the host.
* Your last message began with "Let me look at", "Let me check whether",
  or any other phrase that describes looking rather than doing.

Return to the Task Router when stuck. Re-read or inspect the project when
needed; do not invoke a command until its prerequisites and effects are clear.

## What is tool4d

`tool4d` is a CLI build of 4D intended for CI/CD and automated testing:

* No license activation required.
* Runs 4D methods headlessly, without a GUI.
* Must be compatible with the project's `compatibilityVersion` (owned by
  `skills/4dproject/SKILL.md`). A newer tool4d can run an older project;
  do not assume the reverse: an older build may be unable to open the project
  or support its commands and features. Verify the actual target build.

## Feature Releases vs LTS

Reference: https://blog.4d.com/4d-versioning-feature-releases-lts-releases-explained/

* **Feature releases** (21 R2, 21 R3, 21 R4) contain new features **and**
  bug fixes, and ship more frequently.
* **LTS releases** (21.1, 21.2) contain only bug fixes backported from
  feature releases, and are intended for production stability.

Fixes land in feature releases first and may be backported to LTS later.
This matters when choosing a binary: a fix you depend on may not yet be
in the LTS you have installed.

Being a released version and being downloadable are not the same thing:
the newest feature release is often still in beta and is not published at
the download endpoint. See "Obtaining tool4d", Step 1.

## Version Requirements

`FORM SCREENSHOT` works in both `tool4d` and the full 4D application
(`4D.app`), but requires **tool4d 21 R3 (build 100186) or later**.

It also renders the form **offscreen**: on a host where no 4D window is
composited on screen (app launched from a background shell, or the host
process lacks Screen Recording permission so `screencapture` returns
wallpaper-only images), `FORM SCREENSHOT` still produces the full form
render. That makes it the reliable capture path on locked-down macOS hosts
-- do not conclude from an empty `CGWindowList` or a blank `screencapture`
that form rendering is impossible. The PNG may carry partial transparency
(dark-appearance artifact); flatten it before use. Measured on 21.2 LTS
(100694).

A capture of a **live** form that comes back absurdly tall (thousands of px
for a fixed-size form, real content only in the top band) is usually not a
`FORM SCREENSHOT` bug: it is the signature of load-time geometry code
corrupting the form render -- see
`skills/4dlang/references/pitfalls.md`, "Form Rendering at Load Time"
(`OBJECT SET COORDINATES` in `On Load`). The window-id capture
(`screencapture -l<WID>`) shows the same corruption.

Earlier builds, including 21.1 LTS, had a bug that caused
`FORM SCREENSHOT` to crash (segfault) or silently produce blank or
incorrect output for certain picture formats (SVG, WEBP), and failed to
apply conditional form behavior such as dark-mode picture substitution.
This was a bug, not a design limitation of `tool4d`. Until 21.1 LTS is
confirmed to have the fix, use tool4d 21 R3 or later.

`21 R3` is an **R-release**, not LTS. If you need to download it, see
"Obtaining tool4d" below -- the two trains use different `branch` values
and are not interchangeable.

### 4D Write Pro is unusable headless

`WP New` — even with no arguments — segfaults `tool4d` (21.2 LTS 100695,
macOS arm64): `EXC_BAD_ACCESS / SIGSEGV` in
`WriteImportInternal(runtime4dLink*, bool)` before any document exists,
verified in the DiagnosticReports `.ips`. Building a report as HTML and
calling `WP New($html)` kills the whole process, so a headless test that
passes everywhere else dies silently at the first Write Pro call. Generate
PDFs with the classic printing engine instead (`SET PRINT OPTION(Destination
option; 3; $path)` before `OPEN PRINTING JOB`, `FORM LOAD` + `PRINT FORM`,
`CLOSE PRINTING JOB`), which works headless in `tool4d` and in GUI 4D alike.

### Workaround for Older Builds

If an older build is unavoidable, use the full 4D application in headless
mode instead of `tool4d`:

```
/Applications/4D\ 21.1/4D.app/Contents/MacOS/4D --headless ...
```

Treat this as a workaround, not a preference.

### Binary Paths

| Binary | Typical path |
|--------|-------------|
| `tool4d` (21 R3) | `/Applications/4D 21 R3/tool4d.app/Contents/MacOS/tool4d` |
| `4D` (21 R3) | `/Applications/4D 21 R3/4D.app/Contents/MacOS/4D` |
| `4D` (21.1 LTS) | `/Applications/4D 21.1/4D.app/Contents/MacOS/4D` |
| `tool4d` (21.2 LTS, build-suffixed folder) | `/Applications/4D 21.2 LTS (100694)/tool4d.app/Contents/MacOS/tool4d` |

Installer folders often carry the build number in their name, and several
builds of one train can sit side by side (observed: `4D 21.2 LTS (100691)`
and `(100694)`). Do not assume a version-only folder name: list
`/Applications/4D*/` and pick the build the task needs.

## Obtaining tool4d

For the existing-install search, versioned downloads and safe staged
installation, read [Obtaining tool4d](references/obtaining-tool4d.md).

### Pointing `4dlsp` at it

For explicit tool paths and one-shot LSP use, see
[Pointing `4dlsp` at it](references/obtaining-tool4d.md#pointing-4dlsp-at-it).

## Flags

| Flag | Description |
|---|---|
| `--project` | Path to the `.4DProject` file |
| `--startup-method` | 4D method to execute at startup |
| `--dataless` | No data file. Use whenever the project may be open elsewhere, to avoid lock conflicts |
| `--data <path>` | Data file to open. On macOS pass an **absolute** path: a relative `--data` fails with *Read-only file system*. The flag is silently ignored unless the path points at the **`.4DD` data file itself** (conventionally inside a `Data/` folder that already exists): another extension (e.g. `.4DBase`) is not rejected, and neither is a plausible-looking name elsewhere -- the run falls back to the project's remembered default location and dies with `[-10524] The current data file was not found at its last known location '…Data/data.4DD'`, quoting the remembered path, not the one you passed (measured on 21.2 LTS 100695) |
| `--create-data` | With `--data`: create the data file when it does not exist instead of failing. Easy to miss in `tool4d --help`; without it a fresh checkout fails with `[-10524] current data file not found`. `--data` itself must point at a `.4DD` file (row above): a path such as `Data/test.4db` is ignored and fails with the same `[-10524]`, `--create-data` or not. |
| `--user-param` | A single text argument, read back with `Get database parameter(User param value; $text)` -- it is a **function**: capture the return value or the compiler rejects the bare procedure form (`skills/4dlang/references/pitfalls.md`). It is **not** a positional parameter of the startup method -- `#DECLARE($spec : Text)` leaves `$1` empty (Pattern 3) |
| `--headless` | Full `4D` only: run without a GUI. Requires a license |
| `--skip-onstartup` | Do not run the `On Startup` database method (which typically opens windows) before `--startup-method`. Without it, tool4d **and** full 4D run both: a start method called from `On Startup` and from the test method runs twice |

`--create-data` is the missing piece for headless builds that start from an
empty checkout (the repository ships no `Data/`, or the build drops and
recreates it): point `--data` at the wanted path and add `--create-data`, and
tool4d creates the data file before running the startup method. Measured on
21 R5 (100189).

The CLI parser rejects macOS app-style flags: passing
`-AppleInterfaceStyle Light` to the `4D` binary fails with
`error: unknown option 'A'` (verified 21 R5 build 100189), and there is no
flag to force a light or dark appearance. Which theme a capture shows is
decided by the OS appearance at launch -- check
`defaults read -g AppleInterfaceStyle` (`Dark` or unset = light) before
claiming a capture is light mode; dark captures of a light-styled form are
the expected result on a dark-mode Mac, not a rendering bug. To make a form
render the same on any host, pin it with the form property `colorScheme`
(`skills/4dform/references/form-concepts.md`).

## Path Arguments

One invocation carries three different path spellings, and 4D converts none
of them for you. On Windows, with tool4d 21 R4 (verified live 2026-11-25):

| Consumer | Needs | Wrong form gives |
|---|---|---|
| `--project` | native separators: `D:\a\repo\tools\X.4DProject` | `tool4d.HDLS (Structure "D:/a/repo/tools/X.4DProject" doesn't exist.)`, the path echoed back unconverted |
| path text opened by `File()` / `Folder()` in the method | POSIX separators: `D:/a/_temp/out.json` | a valid `4D.File` whose `.exists` is `False`, with no error raised |
| the shell, for comparison | either, via `cygpath` | `test -f` on the same string passes while `File()` fails |

So convert per consumer, not once for the command line: `cygpath -w` for
`--project`, `cygpath -m` for anything the method opens. macOS hides the
difference, because it normalises the project argument (`/tmp/x` arrives as
`Macintosh HD:private:tmp:x`), so a forward-slash `--project` path passes
every local test and fails only on Windows.

On macOS the reverse trap is `--data`: a **relative** data-file path is not
resolved against the working directory — tool4d fails with
`Read-only file system` and tries to create a bogus `Project:Data:` path
(observed on 21.2 LTS build 100695). Pass `--data` (and `--project`) as
absolute paths.

### Do not ask 4D where its own files are

`Application file` is empty under `tool4d`, so the natural
`Folder(Application file; fk platform path)` raises

```
tool4d.FiFo [3] A valid posix path was expected.
```

before the method can log anything -- the run dies with no output and no
clue. The caller already knows where it unpacked the build, so pass those
paths in `--user-param` and read them back:

```sh
--user-param="{\"dump\":\"D:/a/_temp/builtins.json\",\"xlf\":\"D:/a/_temp/t4d/tool4d/Resources/en.lproj/4D_ConstantsEN.xlf\"}"
```

```4d
If (Get database parameter(User param value; $text)=0)
	$config:=JSON Parse($text)
	$dumpPath:=$config.dump
	$xlfPath:=$config.xlf
End if
```

Project resources are still reachable as virtual paths (`/RESOURCES/...`);
the tool's own bundle is not, so anything inside the unpacked tool4d build
must be passed in. Validate each one with `File(...).exists` and log the
path on failure -- "no such file" without the path costs a whole CI cycle.

The same message has a second, easier-to-hit trigger: an **HFS** path --
`Get 4D folder(...)` (`Macintosh HD:private:tmp:x:Resources:`) or a
`.platformPath` -- given to a `File` / `Folder` built with `fk posix path`
(or with no kind). It is raised at runtime inside the method, so the text
points at the constructor, not at the caller that chose the spelling, and a
headless run simply produces no report. Convert at the boundary (before a
worker, callback or `--user-param` payload); the conversions and the
cascade of follow-on errors are in `skills/4dlang/references/pitfalls.md`,
"Paths, File and Folder".

### The temporary folder is Null under `--dataless`

`Folder(fk temporary folder)` returns **Null** in a `tool4d --dataless`
run. The failure is quiet: `Folder(fk temporary folder).folder("x")` yields
Null and the run only dies later, on the first `.file(...)` or write, with a
message about the consumer rather than the cause. `Get 4D folder(Temporary
folder; *)` does not help -- it returns an HFS path
(`Macintosh HD:private:...`) that `Folder()` rejects with `A valid posix path
was expected.`

Write artefacts under the database folder instead:

```4d
var $out : 4D.Folder
$out:=Folder(fk database folder).folder("output")
var $made : Boolean
$made:=$out.create()   // create() returns a Boolean, not the folder
```

`Folder(fk database folder)` resolves to `/PACKAGE/` and is writable in
`tool4d` and in the IDE alike, which also makes the output easy to find
afterwards and trivial to gitignore (`/output/`).

One spelling of the temporary folder does survive `--dataless`:
`Folder(Temporary folder; fk platform path)`. The second parameter tells
`Folder` that the value is a system path, so it converts instead of rejecting
it, and a run that must exercise a component writing to the temp folder works:

```4d
var $tmp : 4D.Folder
$tmp:=Folder(Temporary folder; fk platform path)   // /var/folders/.../T/
var $out : 4D.File
$out:=$tmp.file("probe.png")                       // writable, readable back
```

Still prefer `Folder(fk database folder)` for artefacts you want to keep; this
one is the escape hatch for a dependency that hard-codes the temp folder.
Measured with `tool4d --skip-onstartup --dataless` on 21.2 LTS (100694) and
21.3 LTS (100715).

### The resource folder is Null even with a data file

The Null is not limited to `--dataless`: `Folder(Resource folder)` returns
**Null** on 21.2 LTS (100694) in a normal `tool4d --data …` run too, while
the same folder resolves in the IDE. Project resources remain reachable
through the virtual path form, which is the portable spelling for headless
code:

```4d
$dir:=Folder("/RESOURCES/seed")   // works under tool4d and in the IDE
```

## Choosing the Right Engine

| Engine | Mode | Use for |
|--------|------|---------|
| `tool4d` | Always headless | Work that needs no UI: string manipulation, file I/O, calculations, `FORM LOAD`-based screenshots |
| `4D` (no flags) | GUI | Work that needs windows: `Open form window`, `DIALOG`, `FORM SCREENSHOT` after runtime code |
| `4D --headless` | Headless, licensed | Server-like batch tasks that do not need `DIALOG` |

Use full `4D`, not `tool4d`, for features absent from tool4d, including
**Label Editor** and **anything SQL**: `SQL EXECUTE`, `START SQL SERVER` and
`QUERY BY SQL` raise error 33 (*Unimplemented command or function*) in
tool4d. A test fixture that needs the SQL server runs under
`4D --headless --project=… --data=… --create-data --startup-method=…`; give it
a data file, and wait for the port rather than a fixed delay. Use GUI mode
when the task needs the editor's windows.

**Key limitation**: in headless mode (`tool4d` or `4D --headless`) every
call to a dialog box is intercepted and answered automatically. `DIALOG`
is therefore dismissed immediately -- the form loads but closes before
any deferred code (such as a `CALL FORM` that takes a screenshot) can
run, and the process may then hang. For `dialog_screenshot`-style
workflows, use `4D` **without** `--headless`. Under tool4d, `ALERT`,
`CONFIRM` and the other dialog commands do not display at all and execution
continues with `OK`=0 (see "Dialog commands under tool4d are forbidden, not
skipped").

## Automated Testing

```bash
/path/to/tool4d --dataless --startup-method=test_all --project=/path/to/{name}.4DProject
```

`--dataless` gives the run **no ORDA datastore**: a suite that touches `ds`
needs `--data <abs path>/<name>.4DD --create-data` on a scratch copy
instead (see "Flags" and the `--dataless` note under "Tips").

### Driving form handlers without real clicks

See [testing and diagnostics](references/testing-and-diagnostics.md#driving-form-handlers-without-real-clicks).

### Test the seam, not only the depths

See [testing and diagnostics](references/testing-and-diagnostics.md#test-the-seam-not-only-the-depths).

### Web areas: capturing them

See [testing and diagnostics](references/testing-and-diagnostics.md#web-areas-capturing-them).

### Exit Behavior

* **PASS**: the harness observes its final completion marker or report,
  confirms all required cases, and checks the expected exit status and
  diagnostics. A `PASS` line from one case is not a suite result.
* **FAIL**: `ASSERT` aborts the method; no final marker printed after that
  assertion appears, and no statement after the assertion runs.

**The exit code alone proves nothing.** Measured with
`tool4d --dataless --skip-onstartup --startup-method=<method>` on 21.2 LTS
(100694) and 21 R5 (100175, 100176), a failed `ASSERT` prints

```
tool4d.4DRT [-10518] Assert failed: deliberate failure (task=-1, taskName=Main task)
```

and the process still exits **`0`**. An interpreted runtime error inside the
startup method does the same (`[58] A ")" was expected.` → exit `0`): the
mechanism is that tool4d reports the error on **stderr**
(`tool4d.4DRT [-10716] Object or Collection Expected. (task=-1, taskName=Main
task)`) and aborts the method at that line — statements after it never run.
The diagnostic log records nothing by default (the `Logs/` folder next to the
data file stays empty; diagnostic logging is opt-in), so in-process capture
means `ON ERR CALL` + `GET LAST ERRORS`, and the harness signals are the
stderr lines plus missing markers. A
non-zero status does occur when 4D itself refuses to open the project (for
example `[-10524] ... current data file not found`), which is a different
failure and easy to mistake for "the tests failed".

Consequences for a test harness:

* Check the expected exit status **and** a final completion marker or report.
  Print `PASS`/`FAIL` lines and/or write a report file the wrapper parses;
  verify every required case, not just the presence of a `PASS` substring.
* Keep `QUIT 4D` after the final assertion. A failed `ASSERT` aborts the
  method, so the missing `PASS` line -- not the exit status -- is the signal.
* Run the same method against a deliberately failing assertion once, and
  confirm the harness reports failure. With an exit-code gate it will not.

### A harness that supplies its own inputs skips the real startup

See [testing and diagnostics](references/testing-and-diagnostics.md#a-harness-that-supplies-its-own-inputs-skips-the-real-startup).

### Dialog commands under tool4d are forbidden, not skipped

See [testing and diagnostics](references/testing-and-diagnostics.md#dialog-commands-under-tool4d-are-forbidden-not-skipped).

### Waiting on another process

See [testing and diagnostics](references/testing-and-diagnostics.md#waiting-on-another-process).

### When a Startup Method Dies With No Output

See [testing and diagnostics](references/testing-and-diagnostics.md#when-a-startup-method-dies-with-no-output).

### File-sandbox chokepoint: SIGSEGV at open

See [testing and diagnostics](references/testing-and-diagnostics.md#file-sandbox-chokepoint-sigsegv-at-open).

## Driving a GUI Form with Synthetic Clicks

See [synthetic clicks](references/synthetic-clicks.md) only for an explicitly requested watched live test; use the [shared-desktop safeguards](references/shared-desktop.md).

## Compile Check

The canonical whole-project compile, for a project without component
dependencies (with them, read the next section):

Run this example only in a fresh private scratch copy of the project, from
the directory containing its `Project/` folder. Before installing the
startup method, inspect for a name collision. Confirm `compile.json` does
not already exist, including as a symlink: `setText` overwrites it.
Compilation may also change project files; preserve verified independent
backups of any irreplaceable work outside disposable worktrees.

```4d
// compileTest
MESSAGES OFF  // the compiler's progress MESSAGE can abort a tool4d run
var $r : Object:=Compile project({targets: ["arm64_macOS_lib"; "x86_64_generic"]})
File("/PACKAGE/compile.json").setText(JSON Stringify($r; *))
QUIT 4D
```

```sh
"$TOOL4D" --project "$PWD/Project/MyDemo.4DProject" \
  --startup-method=compileTest --dataless --skip-onstartup
```

`/PACKAGE` in the startup method resolves to the **project folder root**
— the directory that *contains* `Project/` — so `compile.json` lands
next to `Project/`, not inside it. Measured on 21.2 LTS (100695).

Read `compile.json`: `success` true and an empty `errors`. If tool4d
aborts the method at the compiler's progress dialog instead (seen on
21.2 LTS 100695 even with `MESSAGES OFF`), run the same method with the
full `4D --headless` binary; the details are in
`skills/4dlsp/SKILL.md`, "Compiling headless with `Compile project`".
When refreshing a disposable scratch copy you own with `rsync --delete`,
confirm the destination first; never use this on a user's project. It also
**deletes the scratch-only files** (capture-chain methods, mock variants,
`compileTest` itself) — re-create them after every sync, or exclude them;
the symptom of a wiped method is `[-10508] Project method not found` at
startup, which reads like a project defect.
This can catch defects that `4dlsp` misses (undeclared variables, form-method
parameters; see "The compiler also finds defects interpretation forgives").

Two defect shapes from one interpreted-only HDI demo (21 R5, 110 errors
-> 0), both invisible in interpreted runs and only partly visible to
`4dlsp`:

* **Form variables referenced by object `dataSource` need a `Compiler*`
  method.** `var vtPaddingTop : Integer` inside the form method does not
  satisfy the compiler ("variable not clearly defined in method
  (Compiler...)"): in compiled mode a `var` in a method is local to that
  method, while object methods and `dataSource` bindings read the process
  variable of the same name. Declare every such variable once in
  `Compiler_Methods.4dm` (invisible attribute); interpreted behaviour is
  unchanged because `Compiler_Methods` never executes.
* **Variable names collide case-insensitively with table names.** A local
  `var Infos : Collection` next to an `INFO` table compiled as five
  "variable INFOS not defined" errors -- the compiler resolves `Infos`
  to the table. Rename the variable (`$infos`) rather than the table.

## Compiling with a Component Dependency

A host project that calls `cs.<ComponentName>.<Class>` needs the component
installed. For the declaration file and `Components/` staging, see
[4dproject: dependencies](../4dproject/references/dependencies.md) and
[4dcomponents](../4dcomponents/SKILL.md).

`tool4d` does not run the Dependency manager, but it does load a component
staged in `Components/`, so an **interpreted** run works after staging.
Two constraints follow that the declaration alone does not imply: tool4d
cannot resolve a `github`+`tag` entry (`PackageManager Dependency '<name>'
cannot be found`), and it executes `On Startup` before `--startup-method`.
The working recipe for a host project is therefore: stage the component
into `Components/`, copy the project to a scratch folder, replace
`Project/Sources/dependencies.json` there with
`{"version":2100,"dependencies":{}}`, and pass `--skip-onstartup`. Keep the
real github+tag declaration in the repository and never commit the staged
component or the empty scratch declaration.

Staged executables must keep their Unix modes, or the first process call
fails with `launch_failed` / `POSX [13] Permission denied`; see
[4dproject: dependencies](../4dproject/references/dependencies.md#headless-validation).

Do not promise the same for compilation — but do attempt it, because the
outcome depends on the build. `Compile project` resolved the staged
component's class store on 21.2 LTS (100694) and 21.3 LTS (100715): a host
project with `Components/<name>.4dbase` present compiled with
`success:true` and zero errors, and the same pass found six
`The variable IS NUMBER has not been explicitly declared` errors and a
one-parameter `Round` that every interpreted run had accepted. Other builds
report `The class cs.<Name> is unknown` plus warnings for every member beyond
`new()`; the cause and the tested builds are in
[4dproject: dependencies](../4dproject/references/dependencies.md#headless-validation).
`Compile project` returns a status object; a zero tool exit without a fresh
`success:true` in that file is not compilation success, so run in a fresh
scratch copy with a new report path and treat a stale report as `not_run`.

When the compile happens in the IDE instead, read
`Data/Logs/<project>_errors.xml` (enable `<options error_file="true"/>`
once in `Project/Sources/settings.4DSettings`; `skills/4dlsp` covers the
format and the `tool4d --opening-mode=compiled` smoke test). Do not
screen-scrape the `シンタックスエラー` dialog and do not OCR a screenshot of
it: the XML is one small file that names the method and the line, and it
does not depend on which window is frontmost.

When that happens:

1. State that compiled-mode evidence is `not_run`; keep the interpreted
   runtime acceptance that actually exercised the component.
2. Compile in the 4D IDE with the dependency installed through the
   Dependencies panel, and say that path is unverified rather than
   inferring success from the interpreted run.
3. Do not shadow `cs` with variants or delete type declarations to make
   the diagnostics disappear; the host code is correct for the runtime and
   for an IDE compile.

### The compiler also finds defects interpretation forgives

Even when the class-store error blocks the build, the run is worth doing:
`Compile project` type-checks code the interpreter happily executes. These
came out of projects that ran clean under `tool4d`:

| Interpreted code | Compiler verdict | Fix |
|---|---|---|
| `$file.parent.create()` as a statement | `This function has been called as a procedure.` | `create()` returns a Boolean; assign it (`$made:=$file.parent.create()`), do not declare it as `4D.Folder` or the next error is `Impossible to cast Boolean to 4D.Folder` |
| `For each ($item; $collection)` in a class function or method, with no `var $item` anywhere | `The variable $ITEM has not been explicitly declared.` (reported once per use, name upper-cased). `validate` and `check-syntax` stay silent | declare it: `var $item : Object` (or add it to an existing `var` line). The loop variable is not auto-declared in compiled mode |
| `#DECLARE($params : Object)` at the top of a form method (`Forms/<Name>/method.4dm`) | `Too many parameters have been passed to this method.` and `The parameter $1 has not been explicitly declared.`, `code.type` `formMethod`. Silent when interpreted and under `validate` | remove it; a form method receives no parameters, read `Form` (see [4dform](../4dform/SKILL.md)) |
| `ON ERR CALL("handler"; ek local)` whose method reads `$1`, `$2`, `$3` | `The parameter $1 has not been explicitly declared.` | remove the parameters: a handler is called with none (`skills/4dlang/references/pitfalls.md`), so `$1`..`$3` are never set and a `#DECLARE` only silences the compiler. Read `Last errors`, `Error method`, `Error line` and `Error formula` instead (see the [`dump_on_err` sample](references/testing-and-diagnostics.md#when-a-startup-method-dies-with-no-output)) |

`Compile project` does not choke on form-bearing projects: with forms
present it still returned a normal status object with `formMethod`
errors, and with the form methods fixed it returned `success:true`. Do not
attribute a failed compile to the `Forms/` folder before reading `errors`;
if a form-load crash (`VFormList_json::_LoadFolder`) is ever seen, bisect by
removing one `Forms/<name>/` at a time in a scratch copy.

Fix these rather than dismissing every diagnostic as the dependency's
fault. Once fixed, what remains is the useful baseline: one error per
unresolved component class (the class store) plus one warning per member
the host uses beyond `new()`. Anything beyond that list is the host's own
code.

## Definition of Done

A CLI task is complete when all three hold. Each is a shell check, not a
judgement. Report each explicitly.

1. **The process exited with the expected code.** For a run that is meant
   to succeed that is `0`. A `0` is necessary but not sufficient: a failed
   `ASSERT` or a runtime error still exits `0` ("Exit Behavior" above), so
   for a test suite a missing final completion marker is a failure signal,
   even if some individual cases printed `PASS`.

2. **The expected artifact exists and is non-empty** -- and was written
   by *this* run. Use a new output path in a disposable working directory;
   never delete or overwrite a differing user file to eliminate stale output.

3. **The process terminated by itself.** A run that never returns has not
   succeeded, however plausible its output looks. This is what `QUIT 4D`
   is for, and why "Where to Place `QUIT 4D`" places it in the last
   chained method: with a non-blocking `DIALOG` the process stays alive
   until something quits it.

Putting the three together:

```sh
BIN="/Applications/4D 21 R3/tool4d.app/Contents/MacOS/tool4d"
OUT="<project>/output.png"                     # /PACKAGE = the folder that contains Project/

test ! -e "$OUT" || { echo "Output already exists; choose a fresh path"; exit 1; }
"$BIN" --project "<project>/Project/x.4DProject" \
       --startup-method project_form_to_image \
       --user-param "MyForm:1:/PACKAGE/output.png" \
       --dataless
rc=$?                                          # gate 1

test "$rc" -eq 0 && test -s "$OUT" && echo "DONE" || echo "NOT DONE (rc=$rc)"
```

The shell regaining control is gate 3. To bound a hang rather than wait
on it, wrap the invocation:

```sh
timeout 120 "$BIN" ... ; rc=$?    # rc 124 means it hung
```

`timeout` comes from GNU coreutils and is not present on a stock macOS.
Where it is unavailable, run in the foreground and treat a command that
has not returned as a hang -- then check `QUIT 4D` placement, and check
whether `DIALOG` was auto-dismissed because the run used a headless
binary.

For a test suite, use its report and a unique final completion marker in
place of the output artifact. The example below applies only to a harness
that prints `TEST_ALL_PASSED` **after every required case succeeds** (swap
`--dataless` for `--data ... --create-data` when the suite touches `ds`).
Use fresh log paths and check the report and unexpected diagnostics before
declaring success:

```sh
LOG_DIR=$(mktemp -d "${TMPDIR:-/tmp}/tool4d-test.XXXXXX") || exit 1
PROJECT="<absolute path to the project's .4DProject file>"
"$BIN" --dataless --startup-method=test_all --project="$PROJECT" \
  >"$LOG_DIR/stdout" 2>"$LOG_DIR/stderr"
rc=$?
if test "$rc" -eq 0 && grep -Fxq 'TEST_ALL_PASSED' "$LOG_DIR/stdout"; then
  echo "Completion marker observed; review the report and $LOG_DIR/stderr"
else
  echo "Test run failed or did not complete; inspect $LOG_DIR"
  exit 1
fi
```

### What the done-gate cannot catch

The gate proves that a file was produced. It never proves that the file
shows what you asked for. A capture can exit `0`, write a valid,
non-empty, correctly-sized PNG, and show the wrong thing -- with no
error anywhere. The three ways this happens are all documented behavior,
not speculation:

* **Wrong content.** `FORM SCREENSHOT` called with a form name renders
  the Form Editor's static template. It never runs `On Load` and never
  reflects a `Form.xxx` value, so an input bound to `Form.myText` renders
  the literal text `Form.myText`. The capture is correct; the
  expectation was wrong. Use `dialog_screenshot` when you need the
  runtime appearance.
* **Wrong styling.** `FORM SCREENSHOT` with a form name (the static
  template) does not apply CSS stylesheets; printing to PDF does. After
  `FORM LOAD`, the picture form (`FORM SCREENSHOT($pict)`) does resolve the
  stylesheet geometry (see
  `skills/4dform/references/screenshot-rendering.md`). A PNG that disagrees
  with the stylesheet is the expected result of that path, not a defect.
* **Wrong page.** A page number beyond the form's page count is clamped
  to the last page, and a page below `1` is clamped to `1`. Clamping is
  silent: you get a valid capture of a page you did not ask for. Confirm
  the page count with `FORM GET PROPERTIES` rather than assuming the
  request was honored.

`skills/4dform/references/screenshot-rendering.md` is the authority on
what a capture shows, per object type and per property. Read it before
concluding from an image that a form is wrong -- it is the single most
common source of false alarms. Do not modify a form to "fix" something
that section says the static template never renders.

Two adjacent failures are **not** in this class, because the gate does
catch them: running a `DIALOG`-based method under a headless binary
either produces no file or hangs, and a `--user-param` with fewer than
three colon-separated segments returns silently without writing one.
Gates 2 and 3 catch both. Note that the form name and page number must
not themselves contain a colon, or the value splits into the wrong
segments.

## Bundled Startup Methods

The eight shipped methods in `assets/` provide form capture and execution; they are project methods, not 4D built-ins. Select the right engine and install only on an isolated project copy when needed.

### Contracts

Read the [method contracts](references/bundled-startup-methods.md#contracts) for parameters, prerequisites and output behavior.

### The `dialog_screenshot` Chain

For runtime screenshots, read the [chain and GUI safeguards](references/bundled-startup-methods.md#the-dialog-screenshot-chain).

### Installing a Bundled Method

Follow the [installation and collision checks](references/bundled-startup-methods.md#installing-a-bundled-method).

## Startup-Method Patterns

For writing startup methods when the bundled methods do not fit, read the
[startup-method patterns](references/startup-method-patterns.md).

### Pattern 1: Direct Test (no UI needed)

See the [direct test pattern](references/startup-method-patterns.md#pattern-1-direct-test-no-ui-needed).

### Pattern 2: Form + DIALOG (UI needed)

See the [form and DIALOG pattern](references/startup-method-patterns.md#pattern-2-form--dialog-ui-needed).

### Pattern 3: Parameterized with `--user-param`

See the [parameterized pattern](references/startup-method-patterns.md#pattern-3-parameterized-with---user-param).

### Pattern 4: Runtime Screenshot with `dialog_screenshot`

See the [runtime screenshot pattern](references/startup-method-patterns.md#pattern-4-runtime-screenshot-with-dialog_screenshot), including the rendering cycle and capture limitations.

#### Windows Owned by Another Process

See [cross-process capture](references/startup-method-patterns.md#windows-owned-by-another-process).

#### Transparent Window Background

See [transparent captures](references/startup-method-patterns.md#transparent-window-background).

#### Where to Place `QUIT 4D`

See [the quit placement rule](references/startup-method-patterns.md#where-to-place-quit-4d).

## Writing Output Files

On an isolated project copy, first choose a new private output directory
and filename and confirm neither exists, including as a symlink.
`setText` overwrites an existing file; never point this example at user data
or a shared output. With authorized synthetic results, write using the
filesystem objects, then read the output back from the shell:

```4d
Folder("/PACKAGE/out").create()
File("/PACKAGE/out/debug.json").setText(JSON Stringify($log; *))
```

A missing output file is not proof that the code did not run. The usual
cause is the path syntax, and the write fails without an error:

* Classic document commands (`TEXT TO DOCUMENT`, `BLOB TO DOCUMENT`) take a
  **platform** path, which on macOS is not a POSIX path. In a headless
  21 R5 run, `TEXT TO DOCUMENT("/tmp/x.json"; ...)` wrote nothing while
  `File("/tmp/x.json"; fk posix path).setText(...)` worked. For a POSIX
  path, use `File($path; fk posix path)`.
* `Get 4D folder` returns a system path (`:`-separated on macOS). Append
  only system-path fragments (`Get 4D folder(Database folder)+"output.json"`
  works with `BLOB TO DOCUMENT`); a POSIX fragment such as `"out/x.txt"`
  gives a path that does not exist.
* Locations outside the project may also be blocked by macOS sandboxing:
  prefer the project folder (`/PACKAGE`).

The path APIs themselves (`File`, `4D.File`, `Convert path system to POSIX`,
`Convert path POSIX to system`) are language-level -- look them up via
`skills/4dlang/SKILL.md`.

## Tips

* `QUIT 4D`: always include, or 4D stays open indefinitely in GUI mode.
* Give tool4d a pseudo-terminal where needed. In a shell
  with no controlling tty, tool4d can block in `open()` before printing
  anything, so invoke it as `timeout 180 script -q /dev/null "$TOOL4D" ...`.
  A timed-out or killed tool4d can keep the project locked and the next
  run waits silently; before retrying, stop only a verified process started
  by this run, or wait for the other owner. Measured on 21.2 LTS (100695).
  Where the shell may not allocate a pty (some agent sandboxes), `script`
  itself fails with `script: openpty: Operation not permitted` before
  tool4d starts. Then run tool4d directly under `timeout` with stdout and
  stderr redirected to a file, and end the startup method with an
  unconditional `QUIT 4D` so termination does not depend on the tty
  (21 R5 100233).
* `Application info.headless`: branch behavior on it, for example logging
  to stdout when headless and showing UI otherwise.
* Output format: JSON is easiest to parse; use `JSON Stringify($obj; *)`
  for pretty-printing.
* `LOG EVENT(Into system standard outputs; $message)` prints to stdout,
  the simplest way to get short results out of a headless run. Output is
  **buffered per process** and flushed when that process exits normally: a
  worker's lines can appear after the main task's, and a run killed with
  SIGKILL (or `QUIT 4D` while a worker is still writing) loses them. When a
  run must prove a worker's progress, have the worker write to a new private
  file with `File(...).setText(...)` instead of relying on stdout ordering;
  check for collisions because `setText` overwrites. Neither
  channel appends a line break: consecutive `LOG EVENT` messages
  **concatenate into one line** (seen with channel 6 on stderr, 21.2 LTS
  100695), which defeats line-oriented gates such as
  `grep '^\[PASS\]'`. Append `Char(Line feed)` to every message when the
  shell gate greps line by line.
* A GUI run that produces **no output and no artifact** may be stuck behind
  a modal system dialog, not a code defect: macOS shows
  `"4D" would like to access files in "..."` (TCC) when the project or data
  file lives in a protected folder (`~/Downloads`, `~/Documents`,
  `~/Desktop`) and the prompt blocks the whole startup sequence --
  `On Startup` and `--startup-method` never run. With authorization and a
  watched session, inspect the screen for the prompt. Screen capture
  (`screencapture -x`) and OCR require explicit approval; follow
  [shared-desktop safeguards](references/shared-desktop.md).
  An authorized user can choose **Allow**. Alternatively, with permission
  to copy the relevant project and data, use a private scratch copy outside
  protected folders; do not expose sensitive data in a shared temporary
  directory. Measured on 21.2 LTS (100695), macOS 26: a project under
  `~/Downloads` hung windowless on every launch; the same project under
  `/tmp` opened and captured immediately. This observation does not
  establish the absence of prompts for every location or configuration.
* In one observed run, GUI 4D did not open a project while the console was
  locked and reported no error: launched with `open -g -n -a 4D.app --args --project …
  --startup-method …`, the process stays alive at 0 % CPU (~56 MB), opens
  neither the project nor the data file, creates no window and never runs
  its startup method -- so a quit guard *inside* 4D (a worker that
  `QUIT 4D`s after a delay) never fires either; only a shell deadline plus
  `kill -9` of the run's own PID ended it. The same suite ran in 3 s under
  `4D --headless` with the screen locked; tool4d was also observed unaffected.
  Check the lock before a GUI run and skip instead of
  waiting out deadlines:
  `swift -e 'import CoreGraphics; let d = CGSessionCopyCurrentDictionary() as? [String: Any]; print(d?["CGSSessionScreenIsLocked"] ?? 0)'`
  prints `1` when locked (the window list then also shows `loginwindow`
  windows at layer 2000/2001). Measured with 4D 21.2 (100711), macOS 27,
  in a sample application.
* **Code after `ACCEPT` never runs** in an object method: `ACCEPT` returns
  control to the `DIALOG` caller, so the statements following it in the
  button method are dead. Put cleanup (dropping rows created for the
  capture, restoring state) in the dialog *caller*, or run it headlessly
  after the GUI process exits.
* Omit `--dataless` (see "Flags") only when a test must read or write records, and run
  it on a copy of the data file. Note that `--dataless` provides **no ORDA
  datastore**: `ds.<Table>` still resolves to a non-null object, but
  `.all()`, `.query()`, `.first()` and friends abort with `[-10716] Object
  or Collection Expected` or `[-10729] Unknown member method` -- the failure
  looks like a code bug, not a missing data file (verified 21.2 LTS
  100695). Any test touching `ds` needs `--data <abs path> --create-data`
  on a scratch copy.
* A data file already open by a running **GUI 4D** instance is locked: a
  `tool4d` run against it pops an interception dialog
  (`Intercepted 4D Dialog: [MESSAGE]`) and exits 1 with no test output (a
  second **GUI** 4D on the same project instead exits 0 silently; see
  "Contracts"). Copy
  the whole project (`cp -R Project /tmp/scratch`) and run against the copy.
* `[-10508] Project method not found` for a method that exists: check that
  the `.4DProject` file sits at `Project/{Name}.4DProject`, not inside
  `Sources/` (`skills/4dproject/SKILL.md`, "Location of the `.4DProject`
  file").
* A run that opens the data file can rewrite it even when the method only
  reads: the engine builds indexes on first use (`IndexManager ... built
  ...` in the log) and the bytes of a committed `Data.4DD` change. Run
  verification against a disposable copy instead. If a user's data file
  changed, report it and preserve the current file; do not restore or
  overwrite it without the user's explicit decision.
* Runtime error line numbers count from the start of the **method or
  function** (the `Function` line is line 1), not from the start of the
  class file.
* tool4d has no Dependency manager: stage components yourself and prove
  the load by calling one, since the `PackageManager ... cannot be found`
  lines print even when it works -- see "Compiling with a Component
  Dependency" and
  [4dproject: dependencies](../4dproject/references/dependencies.md#headless-validation).
* `SVG EXPORT TO PICTURE` needs an XML tree reference, not SVG text. Passing
  the source text compiles (a reference is a Text) and fails, in the GUI as
  well as headless, with `-9926 The referenced element is invalid` /
  `action_description: "The XML command cannot be executed"`, leaving
  `Picture size` at 0 even for a well-formed document. This was once
  misdiagnosed as a missing rasterizer in `tool4d`. Parse first:
  `$dom:=DOM Parse XML variable($svg)`, then
  `SVG EXPORT TO PICTURE($dom; $picture)`, then `DOM CLOSE XML($dom)`; the
  export then works headless and `Picture size` is greater than 0. An
  unhandled failure like the one above may also abort later calls in the same
  startup method with no catchable error; keeping component or `SystemWorker`
  checks in their own `--startup-method` remains cheap insurance.
* Where `FORM LOAD` stops: an unknown form name raises
  `[81] The form was not found`, which is what makes a load a real assertion
  rather than a no-op. Read objects with the current-form call after
  `FORM LOAD`, not a name-taking variant (`skills/4dform/SKILL.md`, "Headless
  Layout Check"); `FORM Convert to dynamic(<name>)` likewise fails with a
  `[59]` argument error, not because a window is missing. Treat per-object
  property checks as `not_run` without a GUI.
* A `Catch` block is not a logging facility: `Last errors` can be empty
  there (`[-10713] Index in collection is out of range`), and some failures
  (`DOM Parse XML variable(<object property>)`, `[59]`) are caught by `Try`
  yet never reach `ON ERR CALL`. Write a fixed sentinel from `Catch` and
  assert on it; do not build a bridge from `Last errors[1]`.
* A clean `Compile project` does not prove a method can run. Stale or removed
  constants such as `Folder(Home folder)` compile without a single error and
  abort at execution with `tool4d.FiFo [2] The constant value is invalid`,
  which names neither the constant nor the line. When a
  `--startup-method` run dies that way, bisect the constants
  (`fk home folder`, `fk system folder`, ...) before suspecting paths.
* A fix on disk does not reach a 4D instance that is already running. The
  user's open 4D keeps the class and method code it loaded when the project
  opened. If the same dialog returns with the **same line number** after a
  fix that shifted the lines above it, the instance is stale, not the fix
  wrong: ask the user to quit 4D completely and reopen the project. Before
  saying so, prove the fix in a fresh instance of the user's exact build, old
  code against fixed code: a scratch copy of the project for each, and a
  startup method that wraps the call in `ON ERR CALL` (a parameterless
  handler, like `dump_on_err` above, writing `Last errors` to a file), writes a small result object to a file, then
  `QUIT 4D`. Launch with `open -n -a "<exact build>/4D.app" --args
  --project=<copy> --dataless --skip-onstartup --startup-method=<name>`, poll
  for the file, and stop only the PID you started (`references/shared-desktop.md`).
  Observed in 4D 21.2 LTS (100691): the old class raised error 15 and drew 0
  `<rect>`, the fixed class ran clean and drew 3; the user's restart then
  cleared the dialog.

## Smoke Scripts: Locating tool4d and Keeping Assertions Honest

Defects that a fully green smoke script did not catch:

* **Do not pin one tool4d build in the script.** A hardcoded
  `.../tool4d/21R4/100224/tool4d.app/...` breaks the moment that build is
  removed. The standalone installer lays builds out as
  `/Applications/tool4d/tool4d/<release>/<build>/tool4d.app`, so resolve the
  newest one and let `TOOL4D` override it (set it to the build the project
  targets when the newest is a beta; a 4D installer puts tool4d under
  `/Applications/4D <version> (<build>)/` instead, see "Binary Paths"):

  ```sh
  if [ -z "${TOOL4D:-}" ]; then
    TOOL4D="$(ls -d /Applications/tool4d/tool4d/*/*/tool4d.app/Contents/MacOS/tool4d 2>/dev/null | sort -V | tail -1)"
  fi
  ```

* **An assertion must be able to fail.** `Position("px"; $table)>0` passed
  because the row label itself contained "px", so a check meant to prove
  every unit was answered could not have caught a missing one. Have the
  model return data (`rows`, `identical`) and assert on that, not on a
  substring of text built for display.
* **Prose is a claim too.** Notes, captions and README sentences that state
  a count or an error code drifted from the behaviour the self test
  verified, and a green run said nothing about them. When a caption
  states a count, a code or a dimension, assert the same value in the self
  test, or phrase it so it cannot be wrong.
* **Committed artifacts need a comparison.** If a script regenerates files that
  are also committed (example SVGs, previews), diff them and report drift;
  "byte-identical to the committed files" is otherwise an unchecked sentence.

## Screenshot Sanity Check

A written PNG is not proof of a useful capture. Before reporting a
screenshot, check its size and its share of non-background pixels; a
CSS-styled project form captured through
`FORM SCREENSHOT(formName; pic; page)` in `tool4d` produced a valid
996×699 PNG with roughly 1.5% non-background pixels -- effectively blank
for a hand-off. The same project, captured through the `dialog_screenshot`
chain in the full 4D application, produced content-rich pages (100+ KB
PNGs). When the screenshot must show data or styling, use the full 4D app
and verify the result, do not trust the file's existence.

When the agent has no image input, read the capture with macOS **Vision
OCR** instead -- one small Swift binary verifies both the window title
(see `references/shared-desktop.md`, the `winid` helper prints it) and the
rendered text:

```sh
# ocr.swift -- usage: ocr <image.png>
# VNRecognizeTextRequest, recognitionLevel .accurate,
# recognitionLanguages ["en-US", "ja-JP"]; swiftc ocr.swift -o ocr
./ocr /tmp/capture.png
```

The text output is enough to assert the things that matter after a run:
the localised window title, that a version gate shows its error and Close
button, that tab captions and status lines resolved from XLIFF, and that
no `Syntax Error` dialog is stacked in front of the form (a dialog appears
as its own window in `winid`'s list before you even capture). Compile both
helpers once per host; they have no dependencies beyond the OS.

For label-level truncation checks, OCR each label's own rectangle instead
of the full page: crop the object's bounding box from the form JSON
coordinates (small text benefits from a 3x Lanczos upscale before the
request), then compare the recognised text with the expected `:xliff:`
string. Full-page OCR of an 11 px label can still return the complete
text while hiding a one-glyph loss; per-rect OCR makes the comparison
mechanical (character-count and tail match), and a truncated label shows
up as a short read (e.g. `テキストエリ` for `テキストエリア`). Skip
multi-line paragraph objects (they wrap legitimately) and judge those by
full-page OCR instead.

## Tool Dependencies

This skill needs a `tool4d` or `4D` installation on the host. Prefer an
existing one; otherwise download and install it as described under
"Obtaining tool4d" above, and point `4dlsp` at it with `--tool` (see
"Pointing `4dlsp` at it").
Report the detected version before relying on any behavior that is
version-dependent.
