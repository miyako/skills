## Starting Skeleton

For a new form, adapt this skeleton to
`Project/Sources/Forms/<FormName>/form.4DForm`, then add objects to
`pages[1].objects`. Do not replace an existing form with it.

```json
{
  "$4d": {
    "version": "1",
    "kind": "form"
  },
  "windowSizingX": "variable",
  "windowSizingY": "variable",
  "windowMinWidth": 0,
  "windowMinHeight": 0,
  "windowMaxWidth": 32767,
  "windowMaxHeight": 32767,
  "rightMargin": 20,
  "bottomMargin": 20,
  "events": ["onLoad", "onUnload"],
  "windowTitle": "window title",
  "destination": "detailScreen",
  "method": "method.4dm",
  "pages": [
    { "objects": {} },
    {
      "objects": {
        "myButton": {
          "type": "button",
          "left": 20,
          "top": 20,
          "width": 100,
          "height": 24,
          "text": "OK",
          "method": "ObjectMethods/myButton.4dm",
          "events": ["onClick"]
        }
      }
    }
  ]
}
```

Each of these is a real failure if omitted:

* `pages` needs at least two entries. Index 0 is always visible; index 1
  is the first real page.
* `top` and `left` are required on every object.
* `"method": "method.4dm"` is what binds the form method. Creating the
  file at the conventional path is not enough -- without this property
  `On Load` never fires and the code is silently dead.
* `"method": "ObjectMethods/<Object>.4dm"` is what binds an object method,
  and `"events"` is what lets it receive anything.

### The form method

The form method is not an ordinary project method: **it receives no
parameters.** Data reaches it as `Form`, which `DIALOG` sets from its second
argument (`DIALOG("Form"; $data; *)`). A `#DECLARE($params : Object)` at the
top of a form method is therefore wrong. Interpreted, and under `validate` /
`check-syntax`, it is silent: `$params` is always `Null`, so a
`$params.seed`-style handoff does nothing and reports nothing. `Compile
project` rejects it (tool4d 21.2 LTS and 21 R4) with two errors on the
`#DECLARE` line, `Too many parameters have been passed to this method.` and
`The parameter $1 has not been explicitly declared.`, reported with
`code.type` `formMethod`. Delete the `#DECLARE`; read the key off `Form`
instead:

```4d
: (FORM Event.code=On Load)
	If (Value type(Form.seed)=Is object)
		$scene.seed(Form; Form.seed)
	End if
```

This differs from the start method, which is a real project method that
`CALL WORKER`/`New process` calls with a parameter -- see the `4dstartup`
skill.

Two related facts, both measured on 21.2 LTS (build 100694):

* `Form` is **read-only outside a form context**. In a startup method with
  no form loaded, reading `Form` works (it is an object, `Value type` 38),
  but any property assignment (`Form.x:=...`) raises
  `[-10701] Undefined Object`. Headless test code that drives forms must
  keep form-bound state in local variables.
* An entity rejects arbitrary property assignment with
  `[-10729] Unknown member method`, so handoff data that carries an entity
  plus scalars must be a wrapper: `New object("machine"; $entity)` -- the
  detail form then reads `Form.machine.name`.

### One modal window at a time

A reliable desktop flow is:

```4d
Open form window("Main"; Plain form window)
SET WINDOW RECT(76; 70; 1436; 790)
DIALOG("Main"; {}; *)
```

* `DIALOG`'s `*` makes the call **non-blocking**: the form stays on screen and
  the method continues (`skills/4dstartup/SKILL.md`, `DIALOG(form; data; *)`
  row). Without `*`, `DIALOG` blocks until the form is accepted or cancelled.
* In this explicit-rectangle pattern, do **not** pass `*` to `Open form
  window`. There it means "save the current position and size", so a
  remembered rectangle can reopen partly off-screen and override the
  `SET WINDOW RECT` you just wrote. If the task calls for remembered
  geometry, assess it separately rather than applying this pattern blindly.
* Opening a blocking (`*`-less) `DIALOG` from an object method of an
  already-open dialog **stacks** the second modal on the first. Closing or
  raising the first later makes the second appear behind it -- the classic
  "the button opened a window behind the dialog" report. Pick one of these
  instead of stacking:
  * swap content **in place** in the existing form (hide the list box and show
    a preview, then restore it). This avoids a second window and keeps the
    selection state;
  * close the parent before opening the child, then reopen the parent on
    return (pass the selection back as a parameter);
  * make the child **non-blocking** (`Open form window` + `DIALOG(form; data; *)`),
    with a `WINDOW LIST` singleton guard so repeated clicks do not create
    duplicates. It closes itself on `ACCEPT` / `CANCEL` run from its own form
    code, with no `CLOSE WINDOW` (`skills/4dlang/references/pitfalls.md`,
    `CANCEL DIALOG` row).
* Use a modal only when the caller must wait for a result. A help/reference
  window, or a non-blocking inspector, does not need one.
* Avoid an unintended modal in a refresh handler: it can be mistaken for the
  refresh hanging or appearing behind the form. Preserve any confirmation or
  error reporting that the requested workflow actually requires.

### Resizable list forms

For a list-based form, fixing the width and letting the height vary can be
appropriate when the columns already fill the width. The dimensions below
are an example, not defaults for other forms or displays:

```json
"windowSizingX": "fixed",
"windowSizingY": "variable",
"windowMinWidth": 1360,
"windowMinHeight": 680,
"windowMaxWidth": 1360,
"windowMaxHeight": 32767,
"rightMargin": 0,
"bottomMargin": 0
```

* Give the list box `"sizingY": "grow"` and give footer lines, status labels and
  bottom buttons `"sizingY": "move"` (and `"sizingX": "grow"` only for
  full-width rules). Objects anchored at the top keep their size.
* Compute the initial list height as `formHeight - listTop - footerHeight`;
  reserve the footer's height in `windowMinHeight`. At the minimum size every
  bottom object must still end above `windowMinHeight - bottomMargin`.
* Keep the default content height inside the usable work area. On a
  1512x982 display the visible frame is about 948px, so a 720px content form
  plus a 28px title bar fits; 860px does not. `Screen height` is not the work
  area (headless 21.2 LTS returned 993 for that display), so do not size
  solely from it.
* When the user authorizes a watched live test, resize the test window to the
  minimum and to a taller size and check that no button/footer overlaps the
  list; follow [shared-desktop safeguards](../../4dcli/references/shared-desktop.md).
  Otherwise report real-window resizing as unverified. A form canvas capture
  keeps the old size and will not show this bug.
