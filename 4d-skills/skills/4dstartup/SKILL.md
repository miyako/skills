---
name: 4dstartup
description: >
  Open and sequence 4D form windows from startup methods, menus, or other
  forms. Covers the documented blocking and non-blocking DIALOG patterns,
  form data, window creation, and standard accept/cancel behavior.
---

# 4D Startup and Form Windows

## Scope

Use this skill when opening the application's initial form or sequencing
forms in response to startup, menu, or form actions. It focuses on
documented `DIALOG` and `Open form window` behavior; it does not prescribe
an application-wide process or window-management architecture.

| Topic | Skill |
|---|---|
| Form JSON, object methods, events, and standard actions | `4dform` |
| Localised window titles and labels | `4dlocalise` |
| Menu definitions | `4dproject` (`references/menus.md`) |
| Running 4D from the command line | `4dcli` |

References:
- `DIALOG`: https://developer.4d.com/docs/commands/dialog
- `Open form window`: https://developer.4d.com/docs/commands/open-form-window
- `FORM`: https://developer.4d.com/docs/commands/form
- Form class: https://developer.4d.com/docs/FormEditor/propertiesForm#form-class
- Standard actions: https://developer.4d.com/docs/Desktop/standard-actions

## Open a Blocking Dialog

Create a window before calling `DIALOG`. The blocking form is closed by an
accept or cancel action; close the window when the dialog returns:

```4d
var $window : Integer
var $data : Object

$data:=New object("title"; "Welcome")
$window:=Open form window("Main"; Plain form window)
DIALOG("Main"; $data)
CLOSE WINDOW($window)
```

`CLOSE WINDOW($window)` is safe even when the user already closed the
window: on 21 R5 it is a no-op, not an error. Measured on tool4d 21 R5
BETA (100227).

Use a window type appropriate to the form. `Open form window` documents
the available window types and options.

## Open a Non-blocking Dialog

Pass `*` to return from `DIALOG` while leaving the form open. A window
must exist before the call. The form closes when the user accepts or
cancels; 4D closes the window automatically for this syntax.

```4d
var $window : Integer
var $data : Object

$data:=New object("title"; "Welcome")
$window:=Open form window("Main"; Plain form window)
DIALOG("Main"; $data; *)
```

Do not add `CLOSE WINDOW` after this non-blocking call unless the
application intentionally closes the window through a separate action.

Because `DIALOG(...; *)` returns immediately, code after it cannot wait
for the form's accept/cancel result or for `$data` fields the form sets
later. A startup launcher or home gate that must branch on the user's
choice needs the blocking form above: close the window, then inspect
`$data` or `OK` before opening the next screen. Putting the transition
after `DIALOG(...; *)` makes it dead code. Reserve the non-blocking form
for a persistent window whose lifecycle the form owns.

## Pass Data to a Form

The optional form-data object is available in the form context through
`Form`. Object changes are reflected in the same object. If a form has a
user class, passing form data takes precedence and the class is not
instantiated. When no form-data object or form class is supplied, `DIALOG`
creates an empty object for the form.

For class-backed forms, either omit form data or pass an instance of the
form's class. Do not pass an unrelated object when the form expects class
methods or properties.

## Accept and Cancel

Use the documented accept and cancel standard actions, or call `ACCEPT`
and `CANCEL` in the form context. The caller can inspect `OK` after a
blocking dialog (`1` for accept and `0` for cancel). Validation does not
save database changes; save records explicitly when the workflow
requires it.

When opening another form from a user action, choose whether the current
dialog should close or remain available, then implement the matching
standard action and window flow. Verify the form and event wiring in
`4dform`.

## Reuse and Notify Windows

When a start or menu method can run while its window is already open,
find the window with `WINDOW LIST` and match both
`Window process($window)=Current process` and `Get window title($window)`
against a title set explicitly with `SET WINDOW TITLE` after
`Open form window`. Do not rely on the form's `windowTitle`: it can differ
between the GUI and other environments. On a match, queue the window's
refresh with `CALL FORM($window; Formula(RefreshMethod))` before raising
it, or the reused window can show stale data.

`CALL FORM` to a window that has since closed errors. Keep the window
reference in the callee's form data (for example `$data.manageWin`) and
test membership in `WINDOW LIST` before every callback. Mutations made in
one window do not reach sibling windows automatically: after changing
shared data, scan `WINDOW LIST` for the sibling title and `CALL FORM` its
refresh method. When a refresh rebuilds a bound collection
(`Form.rows:=...`), reassign `Form.selected` to the matching new row or
the user's selection silently disappears; the list-box details are in
`skills/4dform/references/objects/listbox.md`. Measured on tool4d 21 R5
BETA (100227).

## Checklist

- [ ] Create the intended window before calling `DIALOG`.
- [ ] Choose blocking `DIALOG` or non-blocking `DIALOG(...; *)` explicitly.
- [ ] For blocking dialogs, close the window after the call if the workflow requires it.
- [ ] For non-blocking dialogs, rely on the documented automatic close on accept/cancel.
- [ ] Pass form data only when it matches the form's data or class contract.
- [ ] Use and test the intended accept/cancel behavior.
- [ ] Keep the form and user-visible strings in the relevant 4D form/localisation skills.
