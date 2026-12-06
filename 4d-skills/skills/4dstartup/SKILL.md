---
name: 4dstartup
description: >
  The canonical non-blocking pattern for opening a 4D application's first
  window (startup / splash / main form) and chaining to the next form:
  #DECLARE($params : Object), window reuse with WINDOW LIST inside worker 1,
  CALL WORKER(1; Current method name; {}), SET MENU BAR, Open form window
  with Plain form window, DIALOG(...; *), Accept-action buttons that open the
  next form, and INVOKE ACTION(ak return to design mode) instead of QUIT 4D.
  Use when writing or modernising On Startup / start methods or any method
  that opens a form window from a menu.
---

# 4D Startup Window Pattern

## Scope

This skill is the **single** pattern for opening a form window when the
application starts, from a menu item, or from another form. Every other
skill that opens a window (AI Kit demos, localisation, technote demos)
links here instead of restating it.

It replaces these legacy patterns:

* `New process` used only to get a fresh event cycle
* a bare blocking `DIALOG(form)` (no `Open form window` first) followed by
  `CLOSE WINDOW` -- a result-returning modal is still blocking `DIALOG`,
  but inside its own window (see "Hub Start Screen", the row "Dialogs that return a result")
* chains of blocking `DIALOG` calls from `On Startup` (the first modal
  window stays open behind the next one)
* `Pop up form window` for a window with interactive controls
* `QUIT 4D` when a demo cannot run
* version checks against releases older than v17 (any `.4DProject` runs on
  v17+, so they are dead code)

### Not in this skill

| Topic | Skill |
|---|---|
| Form JSON, `"method"` / `"events"` wiring, `"action"` | `4dform` |
| Localised window titles and labels | `4dlocalise` |
| `C_*` → `#DECLARE` in the rest of the project | `4dmodernise` |
| `menus.json` items that call the start method | `4dproject` (`references/menus.md`) |
| Running the project headlessly (tool4d) | `4dcli` |

References:
- `CALL WORKER`: https://developer.4d.com/docs/commands/call-worker
- `CALL FORM`: https://developer.4d.com/docs/commands/call-form
- `DIALOG`: https://developer.4d.com/docs/commands/dialog
- `Open form window`: https://developer.4d.com/docs/commands/open-form-window
- `INVOKE ACTION`: https://developer.4d.com/docs/commands/invoke-action
- Standard actions: https://developer.4d.com/docs/Desktop/standard-actions

## The Start Method

One project method (any name, e.g. `Start`), called **without parameters**
by the `On Startup` database method and/or a menu item, and **with** a
parameter by itself through `CALL WORKER`:

```4d
#DECLARE($params : Object)

var $title : Text
var $window; $left; $top; $right; $bottom : Integer

If (Count parameters=0)
	// always hop to the application process first; see "Why the check runs in the worker"
	CALL WORKER(1; Current method name; {})
	return 
End if 

// install the menu bar on EVERY worker-1 pass, BEFORE any early return:
// the reuse loop below returns when the window is already open, and a
// process left without a menu bar has no working menus while no form is
// displayed (a form's associated menu bar only covers while it shows)
SET MENU BAR(1)

// worker 1 from here on: already open? bring it to the front instead of opening a duplicate
$title:=Localized string("Main_WindowTitle")  // or a fixed title
ARRAY LONGINT($windows; 0)
WINDOW LIST($windows)
var $i : Integer
For ($i; 1; Size of array($windows))
	$window:=$windows{$i}
	If (Window process($window)=Current process) && (Get window title($window)=$title)
		GET WINDOW RECT($left; $top; $right; $bottom; $window)
		SET WINDOW RECT($left; $top; $right; $bottom; $window)
		return 
	End if 
End for 

$window:=Open form window("Main"; Plain form window; Horizontally centered; Vertically centered)
SET WINDOW TITLE($title; $window)
DIALOG("Main"; $params; *)
```

| Element | Why |
|---|---|
| `#DECLARE($params : Object)` | One optional parameter: `Count parameters` tells the two roles apart. The method stays **visible** (it is an entry point -- see the `4dmethods` skill). |
| `WINDOW LIST` + title match + `SET WINDOW RECT` | Re-running the method (menu, second startup) brings the existing window to the front instead of opening a duplicate. It runs in worker 1, the process that owns the window, so `SET WINDOW RECT` is called directly. |
| `CALL WORKER(1; Current method name; {})` | Re-runs the method in the application process (worker 1). `{}` (an empty object) is the parameter that selects the worker role. Replaces `New process`. |
| `SET MENU BAR(1)` | Keeps the menu bar installed after the window closes. Call it on every worker-1 pass, **before any early return** — the reuse loop's `return` skips it otherwise, and a process left without a menu bar has no working menus while no form is displayed. It complements, not replaces, the form-level association: set `"menuBar"` on the form too (see `skills/4dform/references/objects/input.md`, "Associated menu bar") so bringing a form's window to the front activates the right bar. |
| `Plain form window` | A normal movable window. Never `Pop up form window` for a window with controls: pop-ups close when the user clicks outside and are not movable. It is also the default when the type is omitted. |
| `SET WINDOW TITLE` | The title is what the reuse loop matches on. |
| `DIALOG(form; data; *)` | `*` makes the dialog non-blocking in the worker; the window lives as long as the form. No `CLOSE WINDOW`. It needs the window opened just before by `Open form window` (without one: error -9909). The data object becomes `Form` inside the form. The form method is never called with a parameter, so do not copy the start method's `#DECLARE($params : Object)` into it (`$params` stays `Null`, silently) -- see `skills/4dform/SKILL.md` "The form method". **Failure signature** (measured on 21.2 LTS 100695): when the call sits in a button's object method and a global `ON ERR CALL` handler is installed, -9909 is swallowed and the only symptom is *the click does nothing* — no dialog, no log, no window. Audit for it statically: every file containing `DIALOG("…"; …; *)` must also contain `Open form window` (the FMP_WidgetDB hub extracts the reuse loop + open + `DIALOG` into one project method so object methods cannot get it wrong). |
| (closing it) | The window lives as long as the form, and the form closes when `ACCEPT`/`CANCEL` runs **in the form's context** -- an accept-action button, or a `$4d`-invoked method called from the form's web area (see `skills/4dform/references/objects/webArea.md`, "Post-save feedback"). The worker's method must have ENDED for this to work: while it runs (`DELAY PROCESS`, a long loop), form events, timers and queued `$4d` callbacks do not execute. |

Rules:

* **Declare each local once, above the `If`** (declaring `$window` again
  triggers "Redefinition of variable"; scoping rules in
  `skills/4dmodernise/references/declarations.md`).
* `GET WINDOW RECT` / `SET WINDOW RECT` take `left; top; right; bottom`
  in that order -- name the variables accordingly.
* Arrays are still declared with `ARRAY LONGINT`, not `var`.
* Write commands without token suffixes unless the exact token already
  appears in the project (token rules in `skills/4dproject/SKILL.md`).

The `On Startup` database method
(`Project/Sources/DatabaseMethods/onStartup.4dm`) just calls the start
method with no argument.

### Why the check runs in the worker

The start method can be called twice almost at once: `--startup-method`
does **not** replace `On Startup` (both run), and a user can press the menu
shortcut twice. If the "already open?" loop runs in the caller, both calls
check before either window exists, and two windows open (observed with a
demo launcher). Worker 1 handles its messages one at a time and
`DIALOG(...; *)` returns before the next message, so a check placed after
the `CALL WORKER` hop sees the first window. Never put it before the hop.

### Forms with a `formClass`

`DIALOG("Main"; $params; *)` hands `$params` to the form as `Form`, and an
object passed to `DIALOG` **takes precedence over the form's `formClass`**
(see `skills/4dform/references/form-concepts.md`, "Precedence Rules"). The
start method's `{}` therefore replaces the class instance: `Form.init()` in
`On Load` then fails with an error dialog quoting the form method. When the
form declares a `formClass`, call `DIALOG("Main"; *)` without data, or pass
a real instance (`cs.MainForm.new()`), never the `{}` marker. Observed on 21 R5 with a form-class form opened from this start
method.

## Moving to the Next Form

A button that leaves the current form for the next one has the **Accept**
standard action (`"action": "accept"` in the form JSON) and an object method
that opens the next form in its own window on `On Clicked`:

```4d
// the button has the "accept" standard action
If (FORM Event.code=On Clicked)
	var $window : Integer
	$window:=Open form window("Next"; Plain form window; Horizontally centered; Vertically centered)
	SET WINDOW TITLE(Get window title(Current form window); $window)
	DIALOG("Next"; Form; *)
End if 
```

* Accepting closes the current form; the new window replaces it.
* Passing `Form` hands the current form data to the next form. **If the
  next form declares a `formClass`, call `DIALOG("Next"; *)` without
  data** (or pass a real instance): see "Forms with a `formClass`" above.
* Copying the window title keeps the start method's reuse loop working.
  A splash card may use the empty title `""` (a `Plain form window` with
  no visible title): the loop still matches `""` in worker 1 and the next
  window copies it. Keep only one untitled window in worker 1, or the loop
  brings the wrong one to the front.
* The object method only runs if the object in `form.4DForm` has
  `"method": "ObjectMethods/<name>.4dm"` and `"events": ["onClick"]`.

## A second window, and why `CALL WORKER` breaks it

The start method's `CALL WORKER(1; Current method name; {})` is for taking
ownership of the **first** window, so a menu item or a second startup
re-enters the same code instead of opening a duplicate. It is not a general
"run this on the application process" mechanism, and reusing it to open a
second window fails visibly:

* the first window is inside `DIALOG(…; *)` in worker 1, which stays busy
  in its own modal loop;
* a menu item clicked while that dialog is displayed runs **in that same
  process**, not in a new one;
* a menu method that then calls `CALL WORKER(1; Current method name; …)`
  queues its message behind the dialog that is waiting for it, so the second
  window never appears -- a deadlock with no error.

Opening the second window directly, in the process that handled the click,
works: it is a nested `DIALOG` and the outer dialog resumes when it is
closed. Use a parameter, not `Storage`, to hand data to it; inside the second form that data is `Form` (e.g. `Form.filter`), not a method parameter.

```4d
OpenSecondWindow({filter: "failures"})
```

Reserve `CALL WORKER` for what it was designed for: one owner process per
window, chosen **before** any dialog is displayed.

## `--startup-method` runs in process 1

When a project is launched with `--startup-method=<method>` (GUI 4D, no
`--skip-onstartup`), the startup method executes **in process 1 itself** —
the same process `On Startup` ran in (`Current process` logs `1`;
measured on 21.2 LTS 100695). Two consequences:

* The start task that `On Startup` queued with
  `CALL WORKER(1; Current method name; {})` is **starved** behind the
  startup method: process 1 never goes idle while the method runs, so the
  main window never opens and a window search loops forever. A
  smoke-test/screenshot endpoint that needs the real startup window should
  call the start method directly — `Start(New object())` — which opens the
  window in process 1, which is also the window's own process a `WINDOW
  LIST` search needs. `Start`'s already-open check makes the starved task
  harmless when it eventually runs.
* `CALL WORKER(1; ...)` **from process 1** is a self-queue: the task is
  appended behind the running code and never executes before `QUIT 4D`.
  The instrumented symptom is a log line after the call but never the
  callee's first line.

Related delivery rule: a `CALL FORM` task is executed only when the target
process goes idle. A `DELAY PROCESS` wait loop *after* `CALL FORM` starves
the posted task forever — return from the method instead and let the
posted formula (which writes the artifact and calls `QUIT 4D`) finish the
run.

## Hub Start Screen

When the first window is a hub (tiles that open several demos) rather than
a step in a sequence, it stays open and the children open beside it
(verified, 4D 21 R5):

| Child | How |
|---|---|
| Project form that is itself a browser (list) | a second non-blocking window **in the hub's process** (worker 1): the tile's object method looks for a window of `Current process` with the **localised** title and brings it to front, otherwise `Open form window` + `SET WINDOW TITLE` + `DIALOG(...; *)` |
| Classic table forms (`MODIFY SELECTION`, `DISPLAY SELECTION`) | their own process: `New process(Current method name; 0; Current method name; {}; *)` (the `*` reuses a process with that name), then `FORM SET OUTPUT` / `FORM SET INPUT` + `MODIFY SELECTION` |
| Dialogs that return a result (detail edit, delete confirmation) | modal: `Open form window(...; Movable form dialog box)` + `DIALOG` (blocking) + `CLOSE WINDOW`; read the result from the form object. **Never a plain blocking `DIALOG(form; data)` on its own** (measured on 21.2 LTS 100695 with `GET WINDOW RECT` logged from the form method): even with a form window already open in the process, it renders the form into the **application window titled アプリケーション**. There is no "default dialog window": that is the application (splash) window, which in very early versions of 4D was the only window and received every dialog (`ADD RECORD`, `MODIFY SELECTION`, `MESSAGE`). An application that does not open its own window falls back to that old behaviour, and the form gets whatever size the splash window has at that moment (600x450 in the measured run), clipping any larger form (its bottom-right buttons end up cut by the window edge); the window **stays open** after the dialog ends. Never use it. It does wait for `ACCEPT`/`CANCEL` and mutations of the passed object are visible to the caller, so the *semantics* are right for pickers and nested detail opens — but always wrap it: open the window with `Open form window` first (that sizes it to the form canvas, objects + margins), run the blocking `DIALOG` in it, then `CLOSE WINDOW` (guard with a `WINDOW LIST` membership check — 4D does not close the window when the dialog ends). Extract that into one project method (an `OpenModal(formName; title; data)` helper) so object methods cannot get it wrong, and gate it statically: `DIALOG(` may appear only in the window helpers and the startup method. The same fallback applies with no window open at all |
| Actions (regenerate sample data) | run in place, then refresh |

* Hub tiles do **not** use the Accept action: accepting closes the hub.
* `New process` is right here. The anti-pattern below is the *start
  method* re-entering itself through `New process`, not a table-form
  process.
* **Changing language from the hub**: `SET DATABASE LOCALIZATION`,
  `CANCEL` the hub, then `CALL WORKER(1; "<start method>"; {})`; the start
  method reopens it with the new title and menus. Details: `4dlocalise`
  ("Switching Language at Runtime"). This does not hit the deadlock in
  "A second window" above: `CANCEL` ends the hub's dialog first, so
  worker 1 is free when the message arrives.

## Leaving Instead of Quitting

When the application cannot continue (missing license, unsupported
feature), do not call `QUIT 4D` -- it is hostile during development.
Return to the IDE gracefully:

```4d
INVOKE ACTION(ak return to design mode)
```

Label the corresponding button "Close" (localised), not "Quit 4D".

## Anti-Patterns

| Do not | Do |
|---|---|
| `$p:=New process(Current method name; 0; Current method name; 0)` in the start method | `CALL WORKER(1; Current method name; {})` (table forms opened from a hub are the exception, see "Hub Start Screen") |
| `DIALOG("Main"; $data)` + `CLOSE WINDOW` | `DIALOG("Main"; $data; *)` |
| `Open form window("Main"; Pop up form window; ...)` | `Plain form window` |
| `QUIT 4D` on failure | `INVOKE ACTION(ak return to design mode)` |
| `If (Application version<"1650")` | nothing -- dead code in a `.4DProject` |
| `C_TEXT($cr)`, `If (Shift down)` debug scaffolding | remove dead code |
| `var $window` in both branches | declare once above the `If` |
| `WINDOW LIST` check before `CALL WORKER` | check in the worker branch (two quick calls both pass the check otherwise) |
| Menu item method that calls `CALL WORKER(1; …)` before opening its window | open the window **directly in the current process** (nested `DIALOG(...; *)` from a displayed form, fresh window in idle process 1 otherwise) -- the hop queues behind the displayed dialog and never runs, so the whole menu appears dead (see "A second window"); also associate the bar with the forms (`"menuBar"` in `form.4DForm`, see `4dproject/references/menus.md`) |
| Missing `SET MENU BAR(1)` | install the menu bar before any early return (before the reuse loop) |

## Checklist

- [ ] Start method uses `#DECLARE($params : Object)` and `Count parameters=0` to choose the role
- [ ] "Already open?" check runs **after** the `CALL WORKER` hop (in worker 1), never in the caller; existing window brought to front with `SET WINDOW RECT`
- [ ] `CALL WORKER(1; Current method name; {})`, no `New process`
- [ ] `SET MENU BAR(1)` before any early return, so the reuse loop's `return` cannot skip it
- [ ] Menu item methods open their windows directly in the current process -- no `CALL WORKER` hop; forms carry the associated `"menuBar"`
- [ ] `Plain form window` and `DIALOG(...; *)`; no `CLOSE WINDOW`
- [ ] Next-form buttons: Accept action + `On Clicked` opening the next form with `DIALOG(...; *)` and the same title
- [ ] Object methods referenced by `"method"` in `form.4DForm`
- [ ] No `QUIT 4D`, no obsolete version checks, no dead code
- [ ] Locals declared once; changed `.4dm` validated with `4dlsp`
- [ ] User-visible strings localised (`4dlocalise`)
- [ ] Window reuse by title compares with the localised title
- [ ] Hub: modal children close their own window; non-modal children are reused, not duplicated
