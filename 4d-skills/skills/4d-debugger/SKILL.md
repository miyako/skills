---
name: 4d-debugger
description: >
  Drive a live 4D debugging session through the 4d-debugger command
  (DAP over TCP): launch or attach to 4D Server, set breakpoints, wait
  for a stop, read the stack and variables, evaluate expressions, and
  release the process. Use when 4D code compiles but gives a wrong result
  or an unexplained runtime error, and running it is not enough to see
  why. Use 4dlsp for syntax checks and 4dcli to compile or run code.
---

# 4D Debugger

`4d-debugger` connects to the debugger built into 4D and exposes it as a
CLI, an MCP server and a scenario runner. All of them share one background
daemon that owns the session.

## Before you debug

Use the debugger for **runtime evidence**: what a variable holds, which
branch was taken, who called a method.

1. **Make it compile first.** For syntax errors use
   [4dlsp](../4dlsp/SKILL.md) and
   [4dcompile-errors](../4dcompile-errors/SKILL.md).
2. **Run it first.** Reduce the problem to one expression that fails, and
   write down the expected and the actual value, for example `check()`
   returns 5, expected 11. Run it with
   [4dcli](../4dcli/SKILL.md#task-router). If the error message or one
   `LOG EVENT` explains it, you do not need a debugger.
3. **Debug only what is still unexplained.** State the suspected cause and
   the value that would prove it, then set one breakpoint there.
4. After the fix, run the same expression again and compare it with the
   expected value.

## Safety

- Debug a **copy of the project** with a new, empty data file. Never attach
  to a server that has production data.
- `inspect evaluate` runs real code. A method that saves, deletes, sends or
  calls a server does so for real.
- `disconnect` leaves 4D running. Stop the server **you launched** by its
  own process id. Never stop a 4D process or a daemon you did not start.
- Set `FOURD_DEBUGGER_STATE_DIR` to a folder of your own in every command,
  so that you do not share a daemon with another session.

## Prerequisites

- **The program:** prefer `tools/4d-debugger/4d-debugger` (or `.exe`) over a
  system copy. If it is missing, follow
  [4dtools](../4dtools/SKILL.md#4d-debugger-provisioning). Check it with
  `4d-debugger --version`.
- **The target:** 4D Server, 20 R8 or later. Verified on 4D Server 21.2 on
  macOS. The full 4D application is untested.
- **Not `tool4d`:** its help lists `--dap`, but 21.3, 21 R4 and 21 R5 opened
  no debugger port.
- **Components:** if `Project/Sources/dependencies.json` declares any, follow
  [4dcomponents](../4dcomponents/SKILL.md) before launching.
- **One client:** 4D accepts one debugger at a time. An open VS Code debug
  session blocks this one.

## Session steps

Run these in order. The table leaves out the `4d-debugger -f json` in front of
each command. Replace `<...>` with real values, and use full paths.

| Step | Command |
|---|---|
| Form of every command | `4d-debugger -f json <command>`, for example `4d-debugger -f json status` |
| 1. Launch | `launch --executable "<4D Server>" --project "<copy>.4DProject" --arg=--headless --arg=--create-data` |
| 2. Break | `breakpoints set --file "<full path>/total.4dm" --line 5` |
| 3. Last event | `events` (note the highest `event_id`) |
| 4. Trigger | `inspect evaluate --context repl --expression "check()"` |
| 5. Wait | `wait --event stopped --after <event_id> --timeout 30s` (gives `threadId`) |
| 6. Stack | `inspect stack` (gives the line and the frame `id`) |
| 7. Read a value | `inspect evaluate --frame <id> --expression '$sum'` |
| 8. Resume | `execution continue --thread <threadId>` |
| 9. Release | `disconnect`, then stop the server you launched by its process id |

## Step details

- **1. Launch.** On macOS the executable is
  `<4D Server>.app/Contents/MacOS/4D Server`. Pass every option meant for 4D
  as `--arg=--option`; `--arg --option` is rejected. If methods may run
  compiled, add `--arg=--opening-mode=interpreted`. Then find the process id,
  for example `pgrep -f "<copy>.4DProject"` on macOS and Linux.
- **2. Break.** Repeat `--line` for more lines. `set` replaces the
  breakpoints of that file. `verified: true` does not prove that the line is
  right: see step 6.
- **4. Trigger.** The call returns at once with an empty result while the
  method runs. That is not the method's result.
- **6. Stack.** Compare `line` with the line you asked for before drawing a
  conclusion. The newest frame comes first.
- **7. Read values.** For everything in scope, use
  `inspect scopes --frame <id>`, then
  `inspect variables --reference <variablesReference>` for `Local` or
  `Argument`. An empty `evaluate` result can also mean that the expression
  is invalid, even with `ok: true`.

If a 4D process with debugging is already running and you may use it, replace
step 1 by `attach --port 19815`. The port is the project's
`publication_port` plus 2.

## Known problems in 0.2.0

Check the linked issue first. When it is closed and your release has the fix,
ignore the entry.

| Problem | What to do | Issue |
|---|---|---|
| `continue` without `--thread` disables all later breakpoints | Always pass `--thread <threadId>`. | [10](https://github.com/miyako/tool4d-dap-stdio/issues/10) |
| `wait` without `--after` misses a stop that has already happened | Always pass `--after <event_id>`. | [11](https://github.com/miyako/tool4d-dap-stdio/issues/11) |
| After a step, or `continue` to a nearby breakpoint, `inspect` fails with `SESSION_NOT_STOPPED` | Do not step. Read values at the first stop, then resume, move the breakpoint and trigger again. | [8](https://github.com/miyako/tool4d-dap-stdio/issues/8) |
| The stop is one line early if `#DECLARE` is in line 1 or 2 | Ask for the next line, and check the line in the stack. | [9](https://github.com/miyako/tool4d-dap-stdio/issues/9) |
| A failed `launch` can leave the server running | Find it by the path of your project copy. If the port was missed, pass `--port`. | [12](https://github.com/miyako/tool4d-dap-stdio/issues/12) |
| `scenario run` says `ok: true` even if a step failed | Read the result of each step. | [13](https://github.com/miyako/tool4d-dap-stdio/issues/13) |
| Breakpoints in class files stay after `set` or `clear` | Restart the server you launched to remove them. | [14](https://github.com/miyako/tool4d-dap-stdio/issues/14) |

## Other commands

| Need | Command |
|---|---|
| Check the installation | `doctor` |
| Session state, supported features | `status`, `capabilities` |
| List or remove breakpoints | `breakpoints list`, `breakpoints remove --file F --line N`, `breakpoints clear [--file F]` |
| Conditional breakpoint | `breakpoints set --file F --line N --condition '$x > 0'` (not tested with 4D) |
| Step | `execution step-over`, `step-into`, `step-out`, each with `--thread N` |
| Stack, status and recent events together | `snapshot` (no variables) |
| Repeatable session from a file | `scenario validate F`, `scenario run F` |
| MCP server for a harness | `mcp` (23 `debug_*` tools, about 1,700 tokens in every request) |
| Stop your own daemon | `daemon stop`, with your `FOURD_DEBUGGER_STATE_DIR` |

`4d-debugger <command> --help` is the authority on options.

## How 4D behaves

- Frame ids and `variablesReference` values belong to one stop. Fetch them
  again after every resume; an old reference makes 4D hang until the timeout.
- The stopped thread is not in `inspect threads`. Take `threadId` from the
  `stopped` event.
- 4D sends no `continued` event, so do not wait for one.
- `DELAY PROCESS` also freezes the debugger until the delay ends. Its unit is
  ticks (1/60 s).
- Type names and some messages come in the system language. Do not compare
  them with English text.

## Reading errors

Use `ok` and `error.code` in the JSON output, not the exit code.

| Code | Meaning | Action |
|---|---|---|
| `SESSION_NOT_FOUND` | No session, or the daemon restarted | Launch or attach again |
| `SESSION_NOT_STOPPED` | The code is running, or the step problem above | Wait for a stop with `--after`; do not step |
| `DAP_REQUEST_TIMEOUT` | No stop happened, 4D is in a delay, or an old reference was used | Check the line, the `--after` value and the trigger |
| `CONNECTION_REFUSED`, `CONNECTION_TIMEOUT` | No debugger port | Check that the target is 4D Server and check the port |
| `CAPABILITY_UNSUPPORTED` | 4D does not offer it | Report it; do not try variants |
| `PERMISSION_DENIED` | A permission profile forbids it | Report it; do not bypass it |

## What not to claim

- Do not say that a breakpoint works because it is `verified`. Only a stop on
  the right line proves it.
- Exception breakpoints, `pause`, conditional breakpoints, log points and
  remote hosts have not been verified with 4D.
- Do not report a cause without the value you read and the line you read it
  on.

## References

- `docs/CLI.md`, `docs/MCP.md`, `docs/4D-DAP-TRANSPORT.md` and
  `docs/DAP-COMPATIBILITY.md` in
  [miyako/tool4d-dap-stdio](https://github.com/miyako/tool4d-dap-stdio).
