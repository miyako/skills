# Startup-Method Patterns

The patterns below are for writing your own startup method when the
bundled ones do not fit. They are the same techniques the bundled methods
use.

### Pattern 1: Direct Test (no UI needed)

Run commands against variables and write the result to a file:

```4d
//%attributes = {"invisible":true}
var $st : Text
$st:="Hello World"
ST SET ATTRIBUTES($st; 1; 6; Attribute bold style; 1)

var $result : Object
$result:={}
$result.styled:=$st
$result.plain:=ST Get plain text($st)
$result.length:=Length($st)

var $file : 4D.File
$file:=File("/RESOURCES/tests/result.json")
$file.parent.create()
$file.setText(JSON Stringify($result; *))

QUIT 4D
```

```bash
tool4d --project path/to/project.4DProject --startup-method test_method --dataless
```

### Pattern 2: Form + DIALOG (UI needed)

To observe form-level behavior -- `On Load`, object methods, `Form`
population -- open the form and serialize the `Form` object afterwards:

```4d
//%attributes = {"invisible":true}
var $formName : Text
$formName:="MyForm"

var $form : Object
$form:={}

var $window : Integer
$window:=Open form window($formName)
DIALOG($formName; $form; *)
CALL FORM($window; Formula(ACCEPT))

// $form now contains all Form.xxx values set during On Load
var $file : 4D.File
$file:=File("/RESOURCES/tests/form_result.json")
$file.parent.create()
$file.setText(JSON Stringify($form; *))

QUIT 4D
```

This pattern requires `4D`, not `tool4d`, because it uses `DIALOG`. The
bundled `run_project_form` is this pattern parameterised with
`--user-param` (Pattern 3):

```bash
/Applications/4D\ 21\ R3/4D.app/Contents/MacOS/4D \
  --project path/to/project.4DProject \
  --startup-method run_project_form \
  --user-param "FormName:1:/RESOURCES/tests/output.json" \
  --dataless
```

### Pattern 3: Parameterized with `--user-param`

The value is **not** delivered as a positional parameter: a startup method
declared `#DECLARE($spec : Text)` finds `$1` empty at runtime, and a guard
that quits on empty input then exits silently with no diagnostic. Read the
value back with `Get database parameter` as shown.

```4d
var $userParamValue : Text
var $paramStatus : Integer
  // a function: the bare procedure form fails Compile project
$paramStatus:=Get database parameter(User param value; $userParamValue)
var $params : Collection
$params:=Split string($userParamValue; ":")
// $params[0] = form name, $params[1] = page, $params[2] = output path
```

One generic method can then drive any form/page combination.

### Pattern 4: Runtime Screenshot with `dialog_screenshot`

Combines `DIALOG` (which runs `On Load` code) with `FORM SCREENSHOT`
(which captures the rendered state) in a single CLI call:

```bash
/path/to/4D --project path/to/project.4DProject \
  --startup-method dialog_screenshot \
  --user-param "FormName:Page:/RESOURCES/output.png" \
  --dataless
```

Architecture: `dialog_screenshot` opens `DIALOG` with `*`
(non-blocking), then `CALL FORM(goto_page_then_screenshot)`, then
`CALL FORM(screenshot_and_accept)`.

Full 4D also opens the Design environment (Explorer) behind the dialog.
`FORM SCREENSHOT` captures the form only and is unaffected; a real-window
capture by window ID ([shared desktop](shared-desktop.md)) is too. Never take a
whole-screen `screencapture` to look at 4D: 4D is not frontmost, so it
records the user's desktop and other apps. If this run creates such an
image, handle it according to the user's privacy instructions; never delete
an unrelated or user-owned file.

#### Smoke-testing a running app without UI automation

To test flows that start from buttons (open a second window, switch
language), let a scratch startup method call the app's real entry point,
then drive the open form with `CALL FORM(<window>; "<method the button
calls>"; ...)`: the method runs in the form's context, as a click would.
Between steps, log the state as JSON and quit:

```4d
// smoke_log -- appends one step to /PACKAGE/out/smoke.json
#DECLARE($step : Text)
ARRAY LONGINT($windows; 0)
WINDOW LIST($windows)
var $list : Collection:=[]
var $i; $l; $t; $r; $b : Integer
For ($i; 1; Size of array($windows))
	GET WINDOW RECT($l; $t; $r; $b; $windows{$i})
	$list.push({title: Get window title($windows{$i}); process: Window process($windows{$i}); rect: [$l; $t; $r; $b]})
End for
var $file : 4D.File:=File("/PACKAGE/out/smoke.json")
var $log : Collection:=$file.exists ? JSON Parse($file.getText()) : []
$log.push({step: $step; language: Get database localization(Current localization); windows: $list})
Folder("/PACKAGE/out").create()
$file.setText(JSON Stringify($log; *))
```

`CALL FORM` callbacks queued by the startup method run only when the
form's process is idle. A startup method that keeps running after
queueing them -- for example a wait loop that polls for the capture file
-- starves them: the queued step never executes and the loop times out
with no error. Let the startup method return instead and schedule the
quit from a worker, as in [Preparing the window from inside 4D](shared-desktop.md#preparing-the-window-from-inside-4d):
the callback then runs at the next idle cycle,
within a few hundred milliseconds of the return. Measured on 21 R5
(100189): a callback queued by a `DIALOG(form; *)` startup method never
ran during a 15-second wait loop in that same method, and ran 20 ticks
after the method returned.

Assert on the JSON from the shell (window count, titles in the new
language, rects kept). Such a log caught a start method that opened two
windows. Keep the harness in a scratch copy, out of the shipped project.

#### Form Rendering Cycle

4D defers form rendering to the end of each execution cycle (a form event
or a `CALL FORM` execution). `FORM GOTO PAGE` and `FORM SCREENSHOT` in
the **same** cycle therefore capture the **old** page.

Chain `CALL FORM` calls instead; each one is a separate cycle:

0. **Cycle 0** (`goto_page_then_screenshot`, first run): with
   `DIALOG(...; *)` the queued `CALL FORM` can execute before the form's
   first display cycle, and a `FORM GOTO PAGE` issued that early is
   silently ignored -- the form then displays page 1 no matter what was
   requested. The shipped asset requeues itself once (`Form.__hop`) so the
   navigation lands on a displayed form.
1. **Cycle 1** (`goto_page_then_screenshot`, second run): call
   `FORM GOTO PAGE($page)`, then issue `CALL FORM(screenshot_and_accept)`.
   Rendering happens at the end of this cycle.
2. **Cycle 2** (`screenshot_and_accept`): call `FORM SCREENSHOT` -- now the
   page is correctly rendered. Then `ACCEPT` and `QUIT 4D`.

```4d
// goto_page_then_screenshot -- called via CALL FORM
If (Form.__hop=Null)  // first run may precede the first display cycle
	Form.__hop:=1
	CALL FORM(Current form window; Formula(goto_page_then_screenshot))
	return
End if
FORM GOTO PAGE(Form.__page)
// Chain: screenshot runs in the NEXT cycle, after this cycle renders
CALL FORM(Current form window; Formula(screenshot_and_accept))
```

The same rule applies anywhere state is changed and then observed: the
change and the observation must be in separate execution cycles.

If the target form has a tab control with the `gotoPage` standard action,
the action reverts programmatic `FORM GOTO PAGE` to the tab's own page --
for an experiment, remove the action only on an authorized disposable copy
and report that the capture differs from the original form
(`skills/4dform/references/objects/tab.md`, "Goto Page").

#### Windows Owned by Another Process

`FORM SCREENSHOT($window; $picture)` called from a different process on a
window of a `MODIFY SELECTION` / `MODIFY RECORD` process hung until the
timeout. Run the capture inside that window's own process instead:
`CALL FORM($window; "screenshot_in_form"; $path)`, which calls
`FORM SCREENSHOT($picture)` there (verified for output and input forms).
`CALL FORM` from another process into an idle window is not guaranteed to
run (`skills/4dlang/references/pitfalls.md`): wait for the PNG with a
timeout, and if it never appears fall back to the real-window capture in
[shared desktop](shared-desktop.md).

Find `$window` by title (`WINDOW LIST` + `Get window title`) or by process
name, not with `Frontmost window`: with `--skip-onstartup`, or once
`On Startup` has opened nothing, the Design Explorer is frontmost. List the
window from **inside its own process** with plain `WINDOW LIST($wins)`: the
all-processes form `WINDOW LIST($wins; *)` returned an **empty array** on
21.2 LTS (100695) with the target window open in another process, so a
cross-process search can loop forever. Before trusting an empty result,
rule out a `var $wins : Integer` line ahead of `ARRAY LONGINT($wins; 0)`,
which also leaves `WINDOW LIST` with no array to fill
(`skills/4dlang/references/pitfalls.md`). Conversely, a window list
logged from process 1 of a GUI run **includes the Design Explorer**
(`<Project> - エクスプローラー` / `Explorer`, its own process): exclude it
before asserting window counts or "all windows in one process" (a smoke
check failed on it in a sample application,
21.2 100711). the `--startup-method` already
runs in process 1, so do not hop there with `CALL WORKER(1; ...)` (a
self-queue that never runs); call the app's start method directly so the
window opens in process 1. To probe
a running app (menus, table forms, a language switch), use a test startup
method that calls the app's real entry points and then captures each
window this way. Keep such harness methods out of the committed project.

#### Transparent Window Background

Why `FORM SCREENSHOT` PNGs come back (nearly) transparent in dark
appearance is in `skills/4dform/references/screenshot-rendering.md`: a
dialog can look blank or a title missing. For review and README images,
prefer the real-window capture ([shared desktop](shared-desktop.md)), which has
an opaque background. When a `FORM SCREENSHOT` PNG is all you have,
composite a review copy before reviewing (Pillow). The helper rewrites its
input in place: preserve the original and first create a separate copy at a
new path. From the consumer repository root, set `SKILLSET` to the actual
skillset root and `REVIEW_COPY` to that copy, then run
`python3 "$SKILLSET/skills/4dcli/scripts/flatten_screenshot.py" dark "$REVIEW_COPY"`
(`dark` = `#1E1E1E`, `light` = `#F6F6F6`). Do not add a form `colorScheme`
just for captures: it changes the deliverable (pinning one is a
deliberate design decision, `demo-presentation`, "Appearance").

#### Scratch Copies

When capturing from a copy of the project, copy `Project/` and `Resources/`
(icons, `.lproj`, CSS images). If forms show records, representative copied
`Data/` may also be needed, but use it only with separate authorization and
independently verified backups. Without `Resources/`, every icon renders
blank, which looks like a theme or dark-mode bug.

#### Where to Place `QUIT 4D`

With `DIALOG($form; *)` (non-blocking) the process stays alive while the
dialog is open. Put `QUIT 4D` inside the **last chained method**, after
`ACCEPT` -- not in the startup method, or the process may exit before the
chained `CALL FORM` runs.
