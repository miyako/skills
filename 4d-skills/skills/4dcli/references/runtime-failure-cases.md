# Runtime failure cases

Use these observations when a headless method or its GUI counterpart
fails despite passing a syntax or compile check. They do not replace
task-specific tests.

* `SVG EXPORT TO PICTURE` needs an XML tree reference, not SVG text. Passing
  the source text compiles (a reference is a Text) and fails, in the GUI as
  well as headless, with `-9926 The referenced element is invalid` /
  `action_description: "The XML command cannot be executed"`, leaving
  `Picture size` at 0 even for a well-formed document. Parse first:
  `$dom:=DOM Parse XML variable($svg)`, then
  `SVG EXPORT TO PICTURE($dom; $picture)`, then `DOM CLOSE XML($dom)`.
  Fixing the argument does not make `tool4d` draw: on 21.3 LTS it returns a
  non-zero `Picture size` with 0x0 dimensions, so do not use the size as the
  success check
  ([SVG under tool4d](../../4dform/references/screenshot-rendering.md#svg-under-tool4d)).
  An unhandled failure like the one above may also abort later calls in the
  same startup method with no catchable error; keeping component or `SystemWorker`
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
* A fix on disk does not necessarily reach a 4D instance that is already
  running: it can retain the class and method code loaded when the project
  opened. An unchanged error line after lines shifted is a reason to
  investigate a stale instance, not proof by itself. Compare old and fixed
  code in fresh, disposable project copies on the user's exact build. A
  startup method can wrap the call in `ON ERR CALL` (a parameterless handler,
  such as the [`dump_on_err` example](testing-and-diagnostics.md#when-a-startup-method-dies-with-no-output)),
  write a small result to a new private file, then `QUIT 4D`. For a test that
  needs no data, launch with `open -n -a "<exact build>/4D.app" --args
  --project=<copy> --dataless --skip-onstartup --startup-method=<name>`, poll
  for the file, and stop only the PID you started
  ([shared-desktop safeguards](shared-desktop.md)). If reopening the user's
  instance is needed, ask the user to preserve unsaved work and reopen it;
  do not quit their instance. Observed in 4D 21.2 LTS (100691): the old
  class raised error 15 and drew 0 `<rect>`, the fixed class ran clean and
  drew 3; the user's restart then cleared the dialog.
