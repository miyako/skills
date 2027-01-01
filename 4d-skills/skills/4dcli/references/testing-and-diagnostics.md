# Testing and Diagnostics

### Native verification sequence

For a data-backed workflow, use separate `tool4d` invocations and a fresh
private output directory so no stale report or PDF can satisfy a check.

1. **Compile.** Run the [native compile check](../SKILL.md#compile-check)
   separately with `--opening-mode=interpreted` and parse its fresh JSON.
   Require `openedCompiledMode: false`, `success: true`, and no error
   diagnostics; exit status alone is not a pass.
2. **Exercise the workflow.** Use `--data <absolute-path>.4DD --create-data`
   to create a disposable data file and run acceptance against it, selecting
   `--opening-mode=interpreted` or `--opening-mode=compiled` as intended.
   Include `Is compiled mode` in the fresh report and assert the resulting
   Boolean matches the requested mode as well as requiring the expected
   cases. For a multi-record transaction, force a failure after an earlier
   write and verify the related ledger entries or balances and lifecycle
   state are unchanged, not just that the operation returned an error.
3. **Reopen and verify.** Start a new process with the exact same `--data`
   path, without `--create-data` or reseeding. Read back the committed values
   and verify that the effects of rolled-back writes are still absent. If
   acceptance retries the failed operation successfully, keep a separate
   failed case so that retry cannot hide a rollback defect at reopen.
   If shipping compiled code, run the same read-back method in separate
   `--opening-mode interpreted` and `--opening-mode compiled` processes
   after a successful compile that produced code for the host architecture.
   Give each mode its own fresh JSON report; assert `Is compiled mode`
   reports false for interpreted and true for compiled, and the expected named
   checks passed in both. A passing compile or a zero exit in compiled mode
   does not prove the compiled project read the saved state correctly.
4. **Check documents, if exported.** Run the application's native PDF export
   against the verified data. Give each document a fresh output path. For
   jobless printing, default to a fresh `tool4d` process per destination:
   [jobless destination changes can be process-sticky](bundled-startup-methods.md#contracts).
   To batch exports in one process, set each PDF destination before that
   document's own `OPEN PRINTING JOB` and close it with `CLOSE PRINTING JOB`
   before setting the next destination. Verify with at least two destinations
   and different expected content on the target build before relying on
   batching. This pattern produced four distinct, data-bearing PDFs on
   macOS with tool4d 21.3 LTS (100719).

   Extract text from every PDF using `pdftotext` and compare literal expected
   domain values (such as a quantity or amount), not just file presence or
   byte size. Count the pages with `pdfinfo` and render each page for visual
   inspection; text extraction checks content, while rendering checks layout
   and silently blank or clipped output.

   For a paginated report, include enough distinct records to cross page
   boundaries and at least one long outcome containing an unbroken run and,
   where supported, non-Latin text. Compare the extracted text with
   independently expected identifiers, values and full outcomes, including
   their endings and occurrence counts; account for line breaks introduced by
   the PDF without discarding meaningful characters. Check the first,
   continuation and final pages visually for clipping, missing text and
   misplaced or blank pages. If the document reflects changing state, export
   and compare the relevant states using the persisted data.

   For example, [FleetMinder's 4D 21.3 LTS checks](https://github.com/miyako/4d-demo-fleetminder-ai/blob/e9c11b1436ea851abbaac66754fd08f1339ec66a/README.md#reproduce-the-checks)
   exercised twelve long outcomes with CJK text in a 15-page work order and
   inspected extracted text, including parts, labour and a missing-cost
   warning. Its JSON export-success checks alone do not establish that text
   survived pagination; the separate content inspection matters.

### Driving form handlers without real clicks

Synthetic events are not a reliable way to exercise button handlers: on a
host where the 4D window is never composited on screen (background launch,
no Screen Recording/Accessibility permission), `POST CLICK(x; y; process)`
delivered into the form's own process did **not** dispatch to the button's
object method -- tried with form-local, window-local (title-bar offset) and
screen-global (`*`) coordinates against a verified button centre (21.2 LTS
100694; reproduced on 21.2 LTS 100695, where the centre came from
`GET WINDOW RECT` and the click was also retried with `Current process` and
with the `*` flag -- no `On Clicked` either way). The reliable pattern is to extract the handler body into a project
method (`Gantt_ShiftWindow(7)`) that both the object method and the test
call, then drive it with `CALL FORM($win; Formula(Gantt_ShiftWindow); 7)`
and assert on the resulting form state (`Form.windowStart`, rebuilt rows).
This tests the same code the click would run; only 4D's own hit-testing
remains unverified. The same caveat applies to `POST EVENT`: use the
6-argument signature `POST EVENT(what; message; when; mouseX; mouseY;
modifiers {; process})` -- the shorter historical form raises error 59.

### Test the seam, not only the depths

A suite can pass every case and still ship a form that disagrees with itself.
Measured case: six CLI presets each rendered correctly (pixels, envelopes,
byte counts all green), while the parameter fields beside the picture kept
their defaults, because the preset -> field mapping used
`Value type($v)=Is number` (always false; `skills/4dlang/references/pitfalls.md`).
Every assertion sat on the engine side of the seam; nothing asserted what the
form handed the engine.

* Assert the **wiring** numerically: preset input -> the form object's fields
  -> the options object passed to the CLI. If the form builds its arguments
  from form state, that mapping is part of the product, not glue.
* Write the expected values **literally** in the test
  (`New object("blur"; 18; "opacityPct"; 35; ...)`), not by recomputing them
  with the same helper the form uses. A test that mirrors the implementation
  agrees with any implementation, including a wrong one.
* Report the mismatch as *got / want* per field (`drop.blur got 10 want 18`),
  which turns a red case into a diagnosis.
* **Mutation-test the new case once.** Reinstate the bug, watch the case fail,
  then restore the fix. A case written after a bug is worth nothing until it
  has been seen to fail; this one failed with exactly the five wrong fields.
* A runtime capture is not that assertion. OCR proves what rendered, not that
  it was right -- the wrong capture printed `10 40 8` for a preset whose
  options were `18 35 12`, and the numbers looked perfectly plausible. Compare
  the numbers in the capture with the source data they came from before
  believing it.

### Web areas: capturing them

`FORM SCREENSHOT` renders the form **offscreen**, and a web area's page
never takes part in that render: with either engine (`embedded` CEF or
`system`) the area comes out blank or black even minutes after the page has
painted on screen, and the offscreen render drives no web-area load events
either, which can make a working page look broken. Measured on 21.2 LTS
(100711, macOS). `FORM SCREENSHOT` remains the right tool for web-area-free
forms. To capture a form that hosts a web area, use an authorized, watched
live-window run and follow the [shared-desktop safeguards](shared-desktop.md):

1. Open the form (blocking `DIALOG`, or `DIALOG(...; *)` plus a delay in
   the startup method) and load the page after the first display cycle
   (`WA OPEN URL` in `On Load` does nothing; see
   `skills/4dform/references/objects/webArea.md`).
2. Find the window id from `CGWindowListCopyWindowInfo`, matching the
   verified PID of the process started by this run, not the owner name or
   window title alone; several 4D processes may be running.
3. Use a new private non-colliding output path with
   `screencapture -x -l <windowID> out.png`. The capture is Retina 2x and
   includes the window shadow; crop to the window rect before comparing
   with `FORM SCREENSHOT` output of web-free forms.
4. Let the startup method finish on its own (delay + `QUIT 4D`) instead of
   killing the process, so the data file is released cleanly.

Concurrent 4D GUI sessions contend for the CEF cache: while another
project's capture drove its own web area, this project's areas rendered
blank and every `WA GET URL` / `WA GET PAGE CONTENT LOADED` /
`WA EXECUTE JAVASCRIPT FUNCTION` call hung the process. Before testing web
areas, check `ps ax` for other 4D GUI sessions and wait them out; never kill
another session's processes. Cleanup after killed runs: [bundled contracts](bundled-startup-methods.md#contracts) (CEF helpers and caches).

### A harness that supplies its own inputs skips the real startup

A test that starts the project with `--startup-method=<test>` and passes the
paths, worker names or configuration the application would normally compute
for itself never runs the code that computes them. In one demo both the
headless and the window suites passed on every run while the first normal
launch raised `Undefined Object` dialogs, because the production startup
method built a status-file path that nothing under test ever executed.

* Put anything the production startup derives (a data or log path, a
  settings file, a worker's inputs) in its own method and call that method
  from both the startup and the test. Assert on its result: the file object
  is not Null, the parent folder exists, the path survives the round trip.
* After a change to startup, also launch the real application once without
  `--startup-method` (and without `--skip-onstartup`) and check for the
  artifact it should create. A modal error dialog is invisible to a headless
  gate: launched with the **full 4D binary** the dialog really displays, the
  process stays alive and the exit code is `0` — under **tool4d** there is no
  dialog at all: the error is stderr-reported and the method aborts (see
  [Exit Behavior](../SKILL.md#exit-behavior)). Concrete instance:
  a suite that always passes `--skip-onstartup` never executes `On Startup`,
  so a `Storage.x:=New object()` there (a shared-object write that needs
  `Use...End use`, error `-10719`) passes every test and breaks the first
  real launch. Measured on 21.2 (100694).

### Dialog commands under tool4d are forbidden, not skipped

`CONFIRM`, `ALERT` and the other UI commands do not display and do not block
under tool4d: the HDLS layer rejects the call with
`tool4d.HDLS ([Call of Forbidden Method] CONFIRM: …)` plus a JSON frame
(`projectMethod`, `line`, `formula`) on stderr, and **execution continues**
past it — the `OK` system variable reads `0`, so a correct
`CONFIRM(...)` / `If (OK#1)` guard headlessly takes the *cancel* path
(measured 21.2 LTS 100695: a startup method with `CONFIRM` then `ALERT`
logged before/after markers around both and exited normally). Consequences:
a headless test of a method containing a dialog neither hangs nor fails — it
silently exercises the cancel branch, which is why confirmations belong in
object methods (UI path) and not in shared project methods; and only the
full 4D binary blocks on a real modal (see the launch-check bullet above).

### Waiting on another process

A harness that waits for a device, a session or a worker should wait on
**state**, not on a schedule: timers and `DELAY PROCESS` stretch in an
unattended application (see `skills/4dlang/references/pitfalls.md`, "Timers,
Ticks and Background Windows"), so a tick budget is either too short or paid
in full. Re-read a published status file or a form dump each round and stop as
soon as the condition holds.

A stale helper can keep a resource (a PTY, a port, a lock file) that the
kernel then hands to the new run, producing a green-looking run that silently
talks to nobody. Track the helpers this run starts and stop only those
verified PIDs. A matching script name or path alone does not establish
ownership; leave other processes alone and report a blocking resource.

### When a Startup Method Dies With No Output

A method that stops early can leave empty stdout and may exit with either
`0` or a non-zero status; inspect stderr and any report or completion
marker before deciding what happened. Work in this order -- each step costs
one run and narrows the cause.

1. **Handle the error first.** `ON ERR CALL` as the method's first
   statement makes 4D name the failure instead of vanishing:

   ```4d
   ON ERR CALL("dump_on_err"; ek local)
   ```

   ```4d
   // dump_on_err.4dm -- called with no parameters
   var $first : Object
   ON ERR CALL(""; ek local)   // a failure in here must not re-enter
   $first:=Last errors[0]
   LOG EVENT(Into system standard outputs; "failed in "+Error method+":"+String(Error line)+" ("+String($first.errCode)+"): "+$first.message)
   ```

   `ek local` keeps the handler inside the method; restore it with
   `Method called on error(ek local)` if the method is long. There is no
   `Error description` or `Error code` variable (both read as empty):
   the message is `Last errors[0].message`, and `Error formula` is the source
   text of the failing call.

   A subroutine that ends with `ON ERR CALL("")` (the usual "clear my
   handler" line) disarms the *caller's* handler for the rest of the
   process: after the call, errors surface as raw `4DRT` alerts and the
   test's `dump_on_err` never sees them. A subroutine that installs its
   own handler should capture and restore the previous one instead.

2. **Install the handler before anything can fail**, because the locations
   that fail silently are the ones a handler installed late never reaches:
   reading `--user-param`, resolving `Application file`, opening the first
   `File()`.

3. **Number the steps** when the handler still is not enough. Traces are
   the only line information a headless run has:

   ```4d
   LOG EVENT(Into system standard outputs; "dump t04 xlf="+$xlfPath)
   ```

   The highest number printed is the last statement that completed. Use
   `LOG EVENT(Into system standard outputs; ...)`, not `TRACE`, which needs
   a debugger; see "Tips".

4. **Isolate calls that go through a component or `SystemWorker`.** A
   prebuilt component's worker-backed call can abort a startup method with
   no error at all -- no `ON ERR CALL`, no `QUIT 4D`, exit code 0 -- when
   another native command already failed in the same method. Give those
   calls their own `--startup-method` and write a step marker before each
   one so an abort still tells you where it happened:

   ```4d
   $build.file("step.txt").setText("show")
   $handle:=$overlay.show($options; Null)
   $build.file("step.txt").setText("shown")
   ```

   The file content after a silent death is the only post-mortem evidence you
   get; treat a missing final marker as a `failed` step, not as `not_run`.

5. **Do not use `QUIT 4D` as the early-out of a failure branch.** 4D queues
   it for the end of the current method rather than aborting, so a guard
   that reports a problem and quits then falls into the code it was
   guarding, and the cascade of later errors buries the first one. Verified
   live: after a "no such file" message, `QUIT 4D(1)` was followed by the
   `File("")` call it was meant to skip. Structure the method so the failure
   branch is an `Else` / `Case of` arm that simply ends, and let `QUIT 4D`
   fall through once at the bottom.

With a handler installed, execution also **continues past** the statement
that raised, so read the log as interleaved rather than sequential: the
first error is the real one, and the ones after it are its consequences.

### When the output does not explain a wrong result

If the code runs, the error message and step markers above do not show the
cause, and 4D Server is available, use
[4ddap](../../4ddap/SKILL.md#before-you-debug) to read variables at
a breakpoint. Bring one expression that fails and its expected value.

### File-sandbox chokepoint: SIGSEGV at open

Under a write-restricted file sandbox (a workspace-write policy that denies
writes outside the workspace), both `tool4d` and full `4D` crash **at open**,
before any method runs: exit code `139` (SIGSEGV) in
`V4DPackageManager::CheckCacheFolder`, a null dereference reached because the
process could not write its dependency cache. The diagnostic log names the
real cause:

```
[602] Cannot open file inuse.txt (.../Library/Caches/4D/Dependencies)
Operation not permitted
```

The crash reproduces on every build tried and on unrelated projects, so it
reads as "this 4D build is broken" rather than "the sandbox did it". Run 4D
invocations with filesystem write access to the user cache
(`~/Library/Caches/4D`), not just the workspace. Measured on 21 R5
(100175 / 100176 / 100189) in
the sample application.
