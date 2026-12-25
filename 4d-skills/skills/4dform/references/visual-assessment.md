---
object: "form"
json_type: null
keywords: ["preview", "capture", "screenshot", "headless", "runtime", "window", "wiring"]
summary: "Form preview, runtime capture and headless verification workflows and limitations."
---

## Visual Assessment: Quick Preview First

For a quick visual assessment of layout, spacing, labels, or appearance
on macOS or Windows, start with `tools/4dform/fourdform` or
`tools\4dform\fourdform.exe`, respectively. It previews a `.4DForm`
without opening 4D or installing a startup method. Provision
it through `skills/4dtools/SKILL.md` if missing. Read
`references/screenshot-rendering.md` for preview limitations and the
distinction from actual 4D runtime captures.
Do not launch 4D/tool4d for every initial assessment. If the user explicitly
needs runtime behavior or a 4D-produced capture, go directly to the
appropriate 4D/tool4d workflow below instead.

```sh
PREVIEW_DIR=$(mktemp -d "${TMPDIR:-/tmp}/4d-form-preview.XXXXXX") || exit 1
tools/4dform/fourdform --help
tools/4dform/fourdform --version
tools/4dform/fourdform Project/Sources/Forms/Login/form.4DForm \
  --output "$PREVIEW_DIR/Login.png" \
  --theme classic-light \
  --page 1 \
  --scale 2 \
  --max-dimension 4096 \
  --language en
```

On Windows (PowerShell), with the packaged companion DLLs and WebView2
license notice beside the executable and the Evergreen Microsoft Edge
WebView2 Runtime installed:

```powershell
$PreviewDir = Join-Path ([IO.Path]::GetTempPath()) ("4d-form-preview-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $PreviewDir -ErrorAction Stop | Out-Null
& tools\4dform\fourdform.exe --help
& tools\4dform\fourdform.exe --version
& tools\4dform\fourdform.exe Project/Sources/Forms/Login/form.4DForm `
  --output (Join-Path $PreviewDir "Login.png") `
  --theme fluent-light `
  --page 1 `
  --scale 2 `
  --max-dimension 4096 `
  --language en
```

The positional input is a `.4DForm` **file path**, not a form name or a
`.4DProject` path. `--output` names the actual PNG file.

| Host | Accepted `--theme` values | Default without `--theme` |
|---|---|---|
| macOS | `classic-light`, `classic-dark`, `liquid-glass-light`, `liquid-glass-dark` | `classic-dark` if the form's `colorScheme` forces dark, otherwise `classic-light` |
| Windows | `classic`, `fluent-light`, `fluent-dark` | `fluent-dark` if the form forces dark; otherwise `fluent-light` if `fluentUI` is set, otherwise `classic` |

Cross-platform themes are rejected with exit code **2**. There are no
theme aliases or Windows previews on macOS: do not map `classic` to
`classic-light`, or try Fluent themes on a Mac.
Use `--page N`, `--scale NUMBER`,
`--max-dimension NUMBER`, and `--language TAG` as needed. Check the
installed CLI's `--help` for defaults and numeric limits rather than
guessing them.

Respect a forced form color scheme: an explicitly incompatible theme is
an error, not a request to silently override the form.

After a successful exit, check that the requested file exists and is
recognized as PNG (for example, `file "$PREVIEW_DIR/Login.png"` on macOS, or a PNG-aware
image reader on Windows), then inspect the image. An HTML file or an
unverified filename is not a PNG result.
Rendering produces a static reference preview, not a native screenshot,
schema validation, or evidence that form methods executed in real 4D.
Windows tab controls and group boxes are approximate, and popups display
the object name rather than runtime values. Neither a plausible preview
nor a second-opinion capture replaces the done-gate.

The standalone CLI supports macOS 12+ and Windows 10+, arm64/x64; Linux
is unavailable. Do not download a different platform's binary or
silently substitute HTML for PNG. See `skills/4dtools/SKILL.md` for
platform prerequisites, release availability, and verified installation.

### Second Opinion with 4D/tool4d

Use a 4D-produced capture when the quick preview is ambiguous, an object
or property is unsupported, the result seems inconsistent with the form
source, or the user asks for a second opinion. Also use this route when
the standalone CLI is unavailable on the current platform. Report any
preview error or limitation before switching engines; do not silently
hide a failure or present the fallback as a `fourdform` result.

Choose the capture that answers the actual question, following
`skills/4dcli/SKILL.md` for version checks, startup-method installation,
invocation, and output verification:

| Question | Capture |
|---|---|
| How does 4D draw the Form Editor's static template? | `tool4d` with `project_form_to_image`, using `FORM SCREENSHOT`; no form methods or CSS stylesheets |
| How does the form print with stylesheets applied? | `tool4d` with `print_form_to_file`; PDF, not a screen screenshot |
| How does the form look after `On Load` or runtime bindings? | Full `4D`, without `--headless`, with the `dialog_screenshot` chain (`DIALOG` + `CALL FORM` + `FORM SCREENSHOT`) |

Inspect the second capture and compare the relevant objects, page,
language, and appearance with the first preview. Explain discrepancies
in terms of each renderer's scope rather than assuming either image is
proof of all runtime behavior. If the required 4D engine is unavailable,
report that the second opinion could not be obtained.

### Headless Layout Check (no window)

When a capture is unavailable, a `--startup-method` run can still check that
the `.4DForm` JSON and its object tree are loadable, and that the objects a
form method dispatches on still exist. `FORM LOAD` parses the form and builds
its objects; `FORM GET OBJECTS` then lists them. A compatible `tool4d` can
also capture the static template in CI; see `4dcli` for build requirements
and capture limitations.

```4d
// run from a --startup-method method, with a local error handler installed
ON ERR CALL("FormLoadError"; ek local)   // records Last errors into a Text var
FORM LOAD("Order")
FORM GET OBJECTS($names; $vars)           // no form-name parameter; $vars: ARRAY POINTER
// ... assert on $names: every object the form method branches on
FORM UNLOAD                               // no parameter either
ON ERR CALL(""; ek local)
```

The second array is the objects' **variables** and must be an
`ARRAY POINTER`: an `ARRAY LONGINT` named `$types` runs interpreted and
passes the LSP, but `Compile project` rejects it (`Retyping the array
$TYPES from array of type Long integer to variable of type Pointer`,
21.2 LTS 100695 and 21.2 100711).

Two traps, observed on 21.2 LTS (21.100694):

* `FORM GET OBJECTS($names; $vars; "Order")` does not exist -- the compiler
  rejects the third argument with `Impossible to cast Text to Integer.`
  Load the form first, then read the current form's objects.
* `FORM LOAD` does **not** run the `On Load` method. It validates structure and
  object names only; call the form's binding entry point directly (keep the
  binding in a class method that takes a plain object) if its behaviour must be
  covered headlessly.

`$names` also contains the page and canvas objects, so compare a required-name
list against it rather than expecting an object count to match the form file.

### Headless runtime render (no window, real data)

`FORM LOAD($name; $data)` + the project method the form's On Load runs +
`FORM SCREENSHOT($pict)` renders a form **with live values** under tool4d:
inputs, dropdowns and texts show the data the real loader computed. It is
not a GUI capture -- button captions and list-box rows come out blank in
this render on 21.2 LTS (100695), while the static template
(`FORM SCREENSHOT($name; $pict; 1)`) draws both -- but it runs the
production form logic against seeded data with no window and no dialog.
One runtime capture found two defects not caught by the other gates: a
right-aligned count line wider
than its field (its first characters clipped), and a computed list-box
column raising `[54]` per row (the `never_null` trap in
`skills/4dcatalog/SKILL.md`). Where the project already uses a single
project-method loader, map form name → loader in the harness so it runs
the same code. For a new design, an `On Load` wrapper that delegates to a
project-method loader is one way to make that reuse possible. Do not rewrite
unrelated form logic solely for this probe:

```4d
FORM LOAD($name; $data)
EXECUTE METHOD(App_formLoader($name))   // e.g. "Charges_load"
FORM SCREENSHOT($pict)
WRITE PICTURE FILE($path; $pict; ".png")
FORM UNLOAD
```

Gate the run on runtime errors (an `ON ERR CALL` handler that prints to
stderr) as well as on the pictures.

### Post-capture sanity check (catches "renders empty with no error")

A capture alone does not prove the data is on screen. Some binding mistakes
render a *plausible-looking but empty* form with **no error anywhere** —
the canonical case is a list box without `"listboxType": "collection"`:
schema validation passes, `FORM GET OBJECTS` finds the object, `On Load`
assigns the entity selection, and the list still draws only headers and
grid lines. As a heuristic, measure **ink density** (share of dark pixels)
inside the object's area on the flattened screenshot and compare against an
empty control region. It can flag suspicious differences, but cannot prove
that the expected data rendered: controls, styling and content can also
affect density. Inspect the capture and actual data when possible. Flatten
first: `FORM SCREENSHOT` PNGs carry alpha, and the raw
RGB channels under semi-transparent areas are not the rendered colors.
When the host may run in macOS Dark mode, a disposable form copy with
`"colorScheme": "light"` can make the comparison consistent (21.2 LTS
100695). Do not change an existing form's intended color scheme just for a
test; report the tested appearance.

### Verifying button wiring without a real click

`POST CLICK` / `POST EVENT` look like the way to test that a button's
object method fires, but on a host where 4D is not the frontmost
application they are a blind spot: clicks posted at the button's
window-relative *and* screen-relative coordinates (geometry confirmed via
`GET WINDOW RECT` / `Frontmost window`) produced **no form event at all**
— the form method logged only `On Load` — while the same run's `WINDOW
LIST` updates proved the event loop was alive (measured on 21.2 LTS
100695, macOS). Verify the click path in two layers instead:

1. *Wiring*: check the relevant button's method or action binding and
   event configuration against its intended behavior.
2. *Behaviour*: execute the object method's **exact statement** from the
   form context — open the form like the start method does, then `CALL
   FORM($win; Formula(ProbeStep))` where `ProbeStep` runs the same
   `OpenForm(...)`/`DIALOG` call the button would — and assert the
   expected window title appears in `WINDOW LIST`. This reproduces the
   form-context failure modes (e.g. error -9909 from an async `DIALOG`
   without a pre-opened window, `skills/4dstartup/SKILL.md`) that a
   project-method-level test cannot see. It does not prove that a real
   click dispatched to the intended handler.

Dismissing a dialog programmatically inside such a probe is its own trap
(measured on 21.2 LTS 100695): `SET TIMER` + an `On Timer` branch in the
form method never fires while the process is blocked inside the
`DIALOG`, and a probe process started with `--startup-method` cannot
leave single-process mode at all — `New process` hangs the *caller* at
any stack size (0 and 1 MB both measured; the child never starts), and
`CALL WORKER(1; …)` stalls too, because the startup-method process **is**
process 1, so the call posts a message to the caller's own process.
Keep probe runs single-process and step through forms with `CALL FORM`;
assert what the `On Load` log shows (window rect, data state). If the
probe cannot exit normally, preserve its results and terminate only the
specific process started and owned by this task, never another session's
process.

### Captures show the form canvas, never the hosting window

`FORM SCREENSHOT` captures the form's canvas (objects + margins). A
hosting window that is *smaller* than the canvas clips the form — the
user sees buttons cut by the window edge — while every capture still
looks complete, because the capture never contains the window. The
application (splash) window that a bare blocking `DIALOG` falls back to
when the code opens no window of its own -- there is no default dialog
window, and the form takes whatever size that window has at the time
(`skills/4dstartup/SKILL.md`) was invisible to an entire capture pass
for exactly this reason. Verify window geometry separately: log
`GET WINDOW RECT` from the form method (`Current form window`) and
compare against the expected canvas (rightmost object + `rightMargin`,
bottommost + `bottomMargin`), and when a fix changes how forms are
*opened*, re-verify through the opening path the user actually
exercises, not through the capture chain's own `Open form window`.

A static geometry audit over the `.4DForm` JSON catches three further
defect classes that schema validation passes and that a full-window ink
check is too coarse to see (measured on 21.2 LTS 100695):

* a `text` label whose box overlaps an input on the same rows — harmless
  while the label is short, but a 7-glyph label such as メールアドレス
  (≈91px at 13px) paints straight into an input that starts 80px after
  the label origin; keep the label column narrower than the gap *and*
  wide enough for the longest label (glyph runs measured from the
  capture must end before the input's left edge);
* a list box whose columns sum wider than the box — the last column and
  its header are cut off with no error anywhere (headers render
  centered per column, so measure the header band against the column
  rect, not the box);
* `rightMargin` / `bottomMargin` are not padding inside a fixed canvas:
  the canvas is sized as rightmost-object + margin, so the margin value
  is exactly the gap between the extreme object and the window edge —
  20px reads as "touching the edge" for corner buttons; 32px reads as
  comfortable.

