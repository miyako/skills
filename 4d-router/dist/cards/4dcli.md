## 4dcli
Run a 4D project from the command line with tool4d or the full 4D application: the invocation protocol to follow, a task router, version requirements, binary paths, flags, startup-method patterns, automated testing, and the DIALOG + CALL FORM render cycle. Ships installable source for eight ready-made startup methods that capture or execute a form.
Rules (extracted):
- It also ships the source of eight ready-made startup methods in `assets/`, which a project must contain before it can be driven this way. See "Bundled Startup Methods".
- There is nothing to remember across turns. If you lose context, re-enter at PHASE: ROUTE and read the row for the current task again. Do not try to reconstruct what you had already read.
- Read the Task Router above. Name the task, the section you will open, and the binary the row requires. Do not list directories to "see what is there" -- the layout of this skill and of a 4D project is fixed and is given in this file.
- Run the command once, in the foreground, and keep its exit code. Always pass `--dataless` when the project may be open elsewhere.
- Do not re-run an unchanged command. If it failed, change something first -- the project, the method, the arguments or the binary -- and say what you changed.
Routes (extracted):
- Verify form / object method bindings and events before testing behavior -> 4dform done-gate, then "Automated Testing"
- Quickly assess a `.4DForm` visually before requesting a 4D-produced second opinion -> `skills/4dform/SKILL.md`, "Visual Assessment: Quick Preview First"
- Capture a form to PNG as the Form Editor draws it -> Contracts -> `project_form_to_image`
- Print a form to PDF with stylesheets applied -> Contracts -> `print_form_to_file`
- Screenshot a form as it looks *after* `On Load` -> The `dialog_screenshot` chain, Pattern 4
More: read_section("4dcli", id). Sections: scope, task-router, invocation-protocol, stuck-detector, what-is-tool4d, feature-releases-vs-lts, version-requirements, obtaining-tool4d, flags, path-arguments, choosing-the-right-engine, automated-testing, driving-a-gui-form-with-synthetic-clicks, compile-check, compiling-with-a-component-dependency, definition-of-done, bundled-startup-methods, startup-method-patterns, writing-output-files, tips, smoke-scripts-locating-tool4d-and-keeping-assertions-honest, screenshot-sanity-check, tool-dependencies. …
