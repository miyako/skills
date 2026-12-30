## 4d-debugger
Drive a live 4D debugging session through the 4d-debugger bridge (DAP over TCP). Launch or attach to a 4D Server / 4D executable with debugging enabled, set breakpoints, wait for stops, inspect stack frames and variables, evaluate expressions, step and continue, and disconnect without terminating the debuggee.
Rules (extracted):
- Use it when you need **runtime evidence**: why a method took a branch, what a variable holds at a stop, which caller reached a line, whether a breakpoint actually binds. Do not use it for syntax validation ([4dlsp](../4dlsp/SKILL.md)) or for compile-and-run scripts ([4dcli](../4dcli/SKILL.md#task-router)).
- Single client:** the 4D adapter accepts exactly one DAP client. A second `initialize` is rejected. The bridge already holds that slot — `disconnect` before handing the port to another tool, and never run two bridges against the same debuggee.
- Before every session, check the target project's `Project/Sources/dependencies.json` (relative to that project's root) and follow [4dcomponents](../4dcomponents/SKILL.md) if dependencies need staging — the debuggee must resolve them at startup.
- Do not claim the bridge terminates 4D on `disconnect` — it does not.
More: read_section("4d-debugger", id). Sections: scope, when-to-attach-versus-launch, prerequisites, command-surface, workflow, adapter-quirks-verified-on-4d-server-21-2, interpreting-common-errors, what-not-to-claim, references
