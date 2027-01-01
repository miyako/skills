# Bundled startup method details

## Bundled Startup Methods

A startup method is the only way to make a headless 4D run do anything:
`--startup-method` names a project method, and everything else arrives
through `--user-param`. The eight methods below cover form capture and form
execution, and this skill ships their source in `assets/`:

```
skills/4dcli/assets/
  project_form_to_image.4dm
  print_form_to_file.4dm
  run_project_form.4dm
  dialog_screenshot.4dm
  goto_page_then_screenshot.4dm
  screenshot_and_accept.4dm
  dialog_screenshot_with_data.4dm
  screenshot_in_form.4dm
```

They are ordinary project methods, not 4D built-ins. A project that does
not have them cannot be driven this way until they are installed -- see
"Installing a Bundled Method" below.

All eight are generic: no table references, no project classes, no
hardcoded paths. They are written untokenized and are verified to compile
both in a project with `"tokenizedText": false` and in one that omits the
key (tokenized default).

### Contracts

You do not need to read the asset files to use these. Each contract below
is complete.

| Method | `--user-param` | Binary | Effect |
|---|---|---|---|
| `project_form_to_image` | `FormName:Page:/out.png` | `tool4d` | Static-template screenshot to PNG. No CSS |
| `print_form_to_file` | `FormName:Page:/out.pdf` | `tool4d` | Prints the form to PDF. CSS applied |
| `run_project_form` | `FormName:Page:/out.json` | `4D`, no `--headless` | Opens the form, accepts it, writes the `Form` object as JSON |
| `dialog_screenshot` | `FormName:Page:/out.png` | `4D`, no `--headless` | Runtime screenshot after `On Load`. Entry point of a three-method chain |
| `goto_page_then_screenshot` | -- | -- | Chain link. Never invoked as a startup method |
| `screenshot_and_accept` | -- | -- | Chain link. Never invoked as a startup method |
| `dialog_screenshot_with_data` | `FormName:Page:lang:factory:/out.png` | `4D`, no `--headless` | `dialog_screenshot` plus a UI language (`SET DATABASE LOCALIZATION(lang)` before `DIALOG`; `""` keeps the default) and form data from `EXECUTE METHOD(factory; $form; FormName)` (`""` = `{}`). Same chain |
| `screenshot_in_form` | -- (`CALL FORM($window; "screenshot_in_form"; $path)`) | `4D` | Captures a window from inside the process that owns it (`MODIFY SELECTION`, `MODIFY RECORD`, an app dialog) |

All four entry points that take a path share the same `--user-param`
shape, `FormName:Page:Path` (`dialog_screenshot_with_data` inserts
`lang:factory` before the path, so it needs five segments; the rest
applies to it too):

* The value is split on `:`, and fewer than three segments is a silent
  no-op return (the `dialog_screenshot` pair quits instead). The **path may itself contain colons**: everything from
  the third segment onward is rejoined, so a Windows drive-letter path
  such as `MyForm:1:C:\out.png` resolves correctly to `C:\out.png`. The
  form name and the page number must not contain a colon.
* A 4D filesystem path such as `/PACKAGE/out.png` is still the better
  choice where it works -- it is platform independent and sandboxed.
* A page number below 1 is clamped to 1.
* The parent directory of the output path is created if missing.
* **One separator per field, even when a middle segment is empty.** With
  `dialog_screenshot_with_data`, an empty `factory` must be encoded as
  `Form:1:lang::/out.png` (two consecutive colons), **not**
  `Form:1:lang:::/out.png` (three): the extra separator creates an
  additional empty segment, the rejoin shifts, and the path arrives as
  `:/out.png` with a **leading colon**. `File()` still accepts the
  colon-prefixed value (it looks like an HFS-style partial path), so the
  run proceeds normally -- and then fails late and confusingly in the
  chain's `WRITE PICTURE FILE`, which retries for tens of seconds and
  dies with error 8 `文字列型の引数が必要です` ("a string argument was
  required") without writing the file (or, without an error handler,
  pops a 保存 save panel). When a capture silently produces no PNG,
  trace the actual path value (`CaptureTrace("path=["+$path+"]")`) before
  suspecting the screenshot commands themselves. Measured on 21.2 LTS
  (100691).
* **A factory of `""` captures less than the real app shows.** Forms in
  the splash/version-gate pattern hide their labels when the matching
  `Form` properties are Null (`If (Form.info=Null) OBJECT SET VISIBLE(...;
  False)`), so `dialog_screenshot_with_data` with the default `{}` data
  captures a near-empty window that looks like a rendering bug. Write a
  throw-away factory method that returns the same object the real caller
  passes (title, info, blog, minimumVersion for the HDI splash pattern)
  and pass its name as the fourth segment. Install it only in the scratch
  copy unless the project should keep it.

The other three entry points -- `project_form_to_image`,
`print_form_to_file` and `run_project_form` (which needs `4D`, see the
table) -- additionally:

* return without doing anything if the path is empty;
* clamp a page beyond the form's page count to the last page, via
  `FORM GET PROPERTIES`;
* log the output path to standard output and quit when
  `Application info.headless` is true (`run_project_form` quits in every
  mode).

`dialog_screenshot` does none of those three: it cannot call
`FORM GET PROPERTIES` before the form is open, and an empty path makes
the chain accept the dialog without writing a file.

* **Content produced after `On Load` is not in the picture.**
  `dialog_screenshot` captures on the first display cycle, so anything the
  form fills from `On Timer` -- gallery thumbnails generated by a loop, a
  status line polling a download -- is still empty or still showing its
  placeholder. Measured with a form whose `On Load` only starts
  `SET TIMER(5)` and whose `On Timer` renders six previews through a CLI:
  the capture showed the placeholder in all six cells. **A
  `DELAY PROCESS` does not fix this**: the chain runs in the form's own
  process (`CALL FORM`), so the delay holds that process and its timer never
  gets a turn. Call what the timer would have called, then let the window
  repaint:

  ```4d
  If (Form#Null)
    If (Form.galleryPending=True)     // flag set by the form's On Load
      Form.galleryPending:=False
      MyDemo_Gallery()                // the method On Timer would call
    End if
  End if
  DELAY PROCESS(Current process; 300)   // repaint, not "wait for the timer"
  var $screenshot : Picture
  ```

  Patch the copy of `screenshot_and_accept.4dm` in the scratch project (an
  insertion before its `FORM SCREENSHOT` line) and keep the shipped asset
  unmodified, so the next project starts from the plain chain. Guard the call
  on `Form#Null` and on a flag the form already sets, so the same patch is
  harmless in every other form it is copied into.

**Caveat -- verify the PDF is not blank.** An 800-byte PDF with a valid
`MediaBox` can be completely blank. On one host (macOS arm64, 4D 21.2 LTS
build 21.100691, driven from the command line), *every* PDF produced through
the 4D print layer initially came out with correct page geometry but an empty
content stream -- `print_form_to_file` on a form known to render on screen,
`PRINT SELECTION` with a table form, and `Print form` (whose returned height
was 0) all wrote 1-page blank PDFs, in `tool4d` and in full `4D` alike. The
root cause was **not** the host or the print layer: the table form declared
no print-area markers, so its detail area had zero height. Declaring
`markerHeader`/`markerBody` on the form fixed every path at once (same host,
same code: a 76 KB 13-page report). See
`skills/4dform/references/printing.md` ("Markers") for the form-side
detail. Gate any print verification on rendered content (render the PDF to
an image and check it is not single-colour), not on the file existing.

Further measured print-layer behaviour on the same host:

- `SET PRINT OPTION(Destination option; ...)` must run **before**
  `OPEN PRINTING JOB`; changing the destination inside an open job fails with
  error 1009.
- `PRINT SELECTION`'s `*` (suppress the print dialog) and `>` (keep the
  current print parameters) are mutually exclusive doc syntaxes, not
  combinable flags. With a programmatic PDF destination, `>` raised error 81;
  `*` is the right choice when `SET PRINT OPTION` already configured the
  output.
- Print jobs are non-blocking since 20 R4: the PDF file is written
  **asynchronously after** `CLOSE PRINTING JOB`. Quitting immediately after
  can leave the file missing or 0 bytes -- poll for the file (e.g. up to a
  few seconds) before `QUIT 4D` or before reading it. When polling with
  `File()`, mind the path type: `Create document`/`Document` return a
  **platform path**, while `File()` defaults to `fk posix path` -- pass
  `fk platform path` or the constructor raises an error right after the job.
- Both `tool4d` and `4D --headless` print to a PDF destination. With an
  explicit `OPEN PRINTING JOB` / `Print form` / `CLOSE PRINTING JOB`, both
  wrote complete, data-bearing PDFs (21.2 LTS 100694, 100695 and 100711).
  Without an explicit job, full `4D --headless` once wrote only 0-byte files
  (100695), so use an explicit job, try `tool4d` first because it also quits
  itself, and gate on the rendered PDF, not the file size.
- **Fit the form inside the printable area.** `Print form` clips at the
  driver's imageable area (measured on 21.2 LTS, 100695: an A4 sheet printed
  to PDF clips to x 18..577, y 95..824 -- the margins are asymmetric). A
  form built at full paper size (595 pt wide) loses its right border, and
  anything below the body marker never prints at all. Keep the layout
  ~520 pt wide and stop the frame rectangle a few pt above the body marker.
- The asynchronous PDF write can complete only **after the process exits**
  when the print runs **without an explicit job**: on the same host, an
  in-process poll loop (`DELAY PROCESS` up to 25 s) never saw the file grow
  past 0 bytes, yet the 49 KB PDF was on disk a few seconds after `tool4d`
  quit. Wrap the printing in `OPEN PRINTING JOB` ... `CLOSE PRINTING JOB`
  and the picture changes completely: the destination file is **complete
  the moment `CLOSE PRINTING JOB` returns** (measured on 21.2 LTS, 100695:
  first poll already saw the full 11,661-byte file). Poll from the shell
  only for the job-less style.
- On tool4d 21.3 LTS (100719), jobless PDF destination changes were
  process-sticky with a data file open: three sequential
  `SET PRINT OPTION(Destination option; 3; path)` / `FORM LOAD` /
  `Print form` / `FORM UNLOAD` operations created only the first PDF,
  although the later calls returned form height 760; separate processes
  against the same data produced valid PDFs. Use one `tool4d` process per
  PDF destination and verify each output after process exit; a nonzero
  `Print form` height does not prove that the file was written.
  ApiaryOS independently used this pattern on the same build: three separate
  `Headless_Documents` processes with `--user-param` values `trace`, `batch`
  and `inspection` produced three data-bearing, one-page PDFs (commit
  `231ccabc033cad656a60d86e3fba1de48f5c334c`,
  `Project/Documentation/Evidence/commands-executed.txt` and
  `Project/Documentation/Samples/*.pdf`).
- Killing a GUI-mode `4D` with `SIGTERM` leaves a dirty journal; the next
  **GUI** open then blocks on the integrate-journal prompt with no stdout
  and no startup method running (headless reports the error instead). Also,
  deleting `Data/data.journal` of a journaling-enabled data file bricks it
  ("The correct log file for this data file could not be found") -- recreate
  the data file instead. Wait for the previous capture's process to exit
  (and check with `lsof`) before starting the next one against the same
  data file. Measured on 21.2 build 21.100711.
- The dirty state outlives the journal: a GUI `4D` killed with SIGTERM
  (or SIGKILL) leaves its **WebViewerCEF helper processes alive**, and
  after a few such kills the next GUI launches hang on unrelated modal
  dialogs (data-file prompt, a 保存 save panel, even a シンタックスエラー
  dialog for code that compiles) or crash outright with SIGSEGV --
  `EXC_BAD_ACCESS / KERN_INVALID_ADDRESS at 0x0` on a `WebViewerCEF`
  thread in `~/Library/Logs/DiagnosticReports/4D-*.ips`. Earlier recovery
  cleared CEF caches and killed matching processes; these are shared resources
  and that approach is unsafe. Follow [shared desktop](shared-desktop.md):
  stop only verified processes started by this run, do not delete shared
  caches, and report a blocker if ownership cannot be established.
  Concurrent 4D GUI instances from parallel sessions also contend over
  the shared `~/Library/Application Support/4D` preferences and CEF
  caches, which produces the same hang-on-random-dialog symptoms even
  when every process is healthy -- give each capture a retry loop and
  verify the output file exists instead of trusting the exit code. Use a
  fresh, uniquely named output in a disposable directory: an existing file
  could otherwise make a failed retry look successful.
  Measured on 21.2 LTS (100691).
- A second 4D instance pointed at the **same project and data file** while
  one is still running does not fail loudly: the new process exits
  **instantly with exit code 0, no output and no window**. This reads as a
  healthy no-op and silently skips the whole run. Before concluding
  anything about the method, check for a leftover process holding the
  project, and wait if it belongs to another run. Stop only a verified PID
  started by this run. The PID you hold in the shell is not always 4D's
  ([shared desktop](shared-desktop.md): do not trust `$!`).
  Measured on
  21.2 LTS (100691).
- GUI-mode `4D` **ignores `SIGTERM` outright** — `timeout 90 4D ...` expires
  without effect and the process keeps running (observed elapsed 12:55 on a
  hung capture). Record and verify the PID started by this run; follow the
  bounded recovery in [shared desktop](shared-desktop.md).
  Never kill by name or pattern. Forced termination can dirty the journal;
  use a disposable data copy and report recovery if needed.
  Measured on 21.2 LTS (100695).
- A **runtime error during a GUI capture is a modal dialog, not a log line**:
  e.g. passing a NULL entity attribute into a typed `Date` parameter in the
  form's On Load chain raises `[54] Argument types are incompatible`, 4D
  pops the error dialog, and the `DIALOG` capture hangs forever with an
  empty stdout. Reproduce the form-coupled logic headless first (see the
  `Form` bullet below), and treat "capture hangs with 0 bytes of output" as
  "an error dialog is waiting on screen". Measured on 21.2 LTS (100695).
- The `Form` object does not exist in a `--startup-method` context (assigning
  `Form.xxx` fails with error -10701, shown in Japanese as
  `未定義のオブジェクトです`). The same holds for a plain project method even
  when it runs in the form's process: only code reached through the form
  (object methods, `CALL FORM`-posted formulas) has `Form`, so pass values
  in as `CALL FORM` parameters and let the form-side formula assign them. To
  exercise form-coupled logic from the command line, `FORM LOAD` the form
  first, which creates a `Form` context.
- **Margins and paper are the default printer's, not the form's.** By default
  4D applies the printer's dead margins, which offset the form from the paper
  origin and clip whatever reaches the paper edge (right/bottom borders cut
  off in the PDF). For the PDF destination call
  `SET PRINTABLE MARGIN(0; 0; 0; 0)` (0 = paper margins on every side) and
  force the paper with `SET PRINT OPTION(Paper option; 595; 842)` -- the
  width/height are in points and otherwise follow the default printer. Keep
  the form inside the printable area anyway (see the markers section of
  `skills/4dform/references/form-concepts.md`). Measured on 21.2 LTS
  (100694): a full-A4 form printed with default margins put its bottom object
  exactly on the page edge; with paper margins zeroed and the form at 760 pt,
  the rendered ink sat 51 pt from the right and 140 pt from the bottom edge.

`project_form_to_image` renders the **static template**, so it never
reflects `On Load` or any `Form.xxx` value. That is a property of
`FORM SCREENSHOT`, not a limitation of the method -- see
`skills/4dform/references/screenshot-rendering.md` for what the static
template shows per object type. Use `dialog_screenshot` when you need the
runtime appearance.

### The dialog screenshot chain

`dialog_screenshot` is one CLI entry point implemented as three methods,
because of the [Pattern 4 rendering-cycle rule](startup-method-patterns.md#form-rendering-cycle).
Installing it means installing all three.

State is handed between them on the form object:

| Property | Set by | Read by |
|---|---|---|
| `Form.__page` | `dialog_screenshot` | `goto_page_then_screenshot` |
| `Form.__screenshotPath` | `dialog_screenshot` | `screenshot_and_accept` |

`dialog_screenshot` builds `$form`, assigns both properties, opens the
form with `DIALOG($formName; $form; *)`, and issues
`CALL FORM(goto_page_then_screenshot)`. That method navigates and chains
`CALL FORM(screenshot_and_accept)`, which captures, writes the file,
calls `ACCEPT`, and quits.

**Caveat -- `formClass` and undeclared properties.** `__page` and
`__screenshotPath` are assigned to the form object from outside the form.
If the target form declares a `formClass`, the compiler checks
`Form.xxx` accesses against the class and will emit **"Undeclared
property 'xxx' used"** warnings for both. Fix it by declaring them in the
form class:

```4d
property __page : Integer
property __screenshotPath : Text
```

See the Form Class section of
`skills/4dform/references/form-concepts.md`. These are warnings, not
errors, so the capture still works -- but they will show up in `4dlsp`
output and should not be mistaken for a defect in the form.

**Caveat -- a form-data object replaces the class instance.** The generic
template passes `$form` (a plain object) as `DIALOG`'s form data. On a
form that declares a `formClass`, that object *is* `Form`: 4D never
instantiates the class, so `On Load` fails the moment it calls a class
method with **`A function was expected` (error 317)**, and the capture
shows the window dimmed behind the error alert -- which reads as "the
form is greyed out", not as a broken driver. Build the class instance and
pass that instead:

```4d
var $lab : cs.TimeLab
$lab:=cs.TimeLab.new()
$lab.__page:=2
$lab.__screenshotPath:=$path
DIALOG("Lab"; $lab; *)
```

The two `__` properties still have to be declared in the class (see
above). Keep both drivers when a project has plain-data forms *and* class
forms: passing `Null` is not a fix, because it discards the page and
output path that the chain reads back from `Form`.

`dialog_screenshot_with_data` does this without a per-form driver: its
`factory` segment names a project method that returns the form data, and
its `lang` segment captures the form in a given UI language (one run per
form and language for a localisation review, runtime-verified with `ja`
and a `cs.ProjectListForm` instance):

```4d
#DECLARE($formName : Text) : Object
If ($formName="ProjectList")
	return cs.ProjectListForm.new()
End if
return {}
```

**Caveat -- factory signature.** `EXECUTE METHOD(factory; $form; $formName)`
uses the three-argument form of `EXECUTE METHOD`, where the **second**
argument is the out-variable that receives the method's return value and
the rest are the method's parameters. The factory must therefore be
`#DECLARE($formName : Text) : Object`. Passing the form-name string as the
second argument (or an Object-typed first factory parameter) raises
`[54] Argument types are incompatible` at the call site, the startup method
aborts before `DIALOG`, and the GUI process then idles with no windows --
indistinguishable from a hang. The same "error before `QUIT 4D`" trap
applies to any runtime error in a `--startup-method` under GUI `4D`:
check that the PNG exists rather than the exit code, and never `kill -9`
the process mid-capture — a dirty `.4DD` makes the next open raise a
recovery MESSAGE dialog, which `tool4d` intercepts and aborts on
(exit 1, no stdout). Use a fresh `--create-data` data file per capture
run instead.

Keep the factory out of the committed project if it exists only for
captures.

**Caveat -- options-driven splash forms.** An HDI-style splash whose `On Load`
hides rows when `Form.title` / `Form.info` / `Form.minimumVersion` are Null
captures as a nearly empty card under `dialog_screenshot`, because the driver
passes an empty form data object and every `Form.xxx=Null` branch fires. Use
`dialog_screenshot_with_data` with a factory that rebuilds the options object
the real start method passes:

```4d
#DECLARE($formName : Text) : Object
If ($formName="HDI")
	var $options : Object
	$options:=New object  // declare-only leaves it Null; assigning a property on Null errors
	$options.title:=Localized string("HDI_Title")
	$options.info:=Localized string("HDI_Info")
	$options.blog:="https://blog.4d.com/..."
	$options.minimumVersion:="2150"
	return $options
End if
return {}
```

Measured on 21 R5 (100189) in
the sample application:
`dialog_screenshot` OCR'd as only the series brand and the Demo button, the
factory capture showed title, version, info and blog rows.

**Caveat -- binary.** `dialog_screenshot` requires `4D` **without**
`--headless`, and does not work under `tool4d` at all. Headless mode
auto-answers dialog boxes, so `DIALOG` is dismissed before the chained
`CALL FORM` can run, and the process may then hang. The same applies to
`run_project_form`.

**Caveat -- content a form fills from `On Timer` is missing from the capture.**
`CALL FORM` runs the chained method in the **form's own process**, so a
`DELAY PROCESS` inside `screenshot_and_accept` delays that same process and
gives its `On Timer` no turn: whatever the form fills after the first display
cycle (thumbnails, a slow grid, a computed summary) is still absent when the
screenshot is taken. The capture then shows an empty region of a window that is
perfectly correct on screen -- and every measurement taken from the PNG agrees
with the emptiness, so the wrong conclusion survives review. Produce the content
explicitly from the chain instead of waiting for it:

```4d
If (Form#Null)
	If (Form.galleryPending=True)          // a flag the form's On Load sets
		Form.galleryPending:=False
		$ms:=MyDemo_Gallery()              // same method the timer would call
	End if
End if
DELAY PROCESS(Current process; 300)        // let the window repaint
var $screenshot : Picture
FORM SCREENSHOT($screenshot)
```

Repaint still needs a slice after the work: without the short delay the
screenshot can precede the repaint that shows it. Measured on 21.3 LTS (100715)
with a six-thumbnail gallery rendered from `On Timer`.

**Headless class-form smoke test.** A form that declares a `formClass` can
be loaded without a window: `FORM LOAD("Lab")` under `tool4d` instantiates
the class instance, so `Form.<property>` reads are live right after it
(observed reading a constructor-computed version Text and the rows of a
collection property). That is a cheap check that the class constructor and
its state survive before any GUI attempt; `FORM UNLOAD` releases the form.
It does not paint widgets, so a `dataSource` typo still only surfaces when
the widget is actually drawn -- cross-check the form JSON against the class
properties separately.

### Installing a Bundled Method

Copy the asset to the project's methods directory, keeping the filename:

```
<project>/Project/Sources/Methods/<name>.4dm
```

Install only the methods the current task needs. Do not install all eight
by reflex -- a screenshot task needs `project_form_to_image` alone.
Installing `dialog_screenshot` or `dialog_screenshot_with_data` means
installing the two chain links as well.

Before writing each file, check whether it already exists:

| State | Action |
|---|---|
| Absent | Write it. Report that you added it |
| Present, byte-identical | Do nothing. Report that it was already installed |
| Present, different | **Stop. Never overwrite.** Report the difference and let the user decide |

The third case is not a formality. The method may be the user's own code
that happens to share a name, or a modified copy whose behavior the
project depends on. Overwriting it silently changes program behavior.

Create files only under `Project/Sources/Methods/`. Do not modify the
`.4DProject` file, forms, classes, or anything else in the project as
part of installing a method.

After installing, validate with the `4dlsp` skill:

```sh
tools/4dlsp/tool4d-lsp-stdio validate --workspace Project/ Sources/Methods/<name>.4dm
```

**Caveat -- name collisions.** 4D method names are global, so
`run_project_form` or `test`-like names can collide with an existing user
method. If a name is taken and the existing method is unrelated, install
under a different name -- and remember that `--startup-method` must then
be given the new name. Renaming an entry point does not require editing
the chain links, but renaming a chain link does require editing the
`Formula(...)` reference that calls it.

If the user declines the install, the contracts above are complete enough
to hand-author an equivalent method, or to drive the project through a
startup method it already has.
