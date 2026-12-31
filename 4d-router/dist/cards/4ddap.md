## 4ddap
Drive a live 4D debugging session through the 4d-debugger command (DAP over TCP): launch or attach to 4D Server, set breakpoints, wait for a stop, read the stack and variables, evaluate expressions, and release the process. Use when 4D code compiles but gives a wrong result or an unexplained runtime error, and running it is not enough to see why. Use 4dlsp for syntax checks and 4dcli to compile or run code.
Essential facts (extracted):
- Form of every command: `4d-debugger -f json <command>`, for example `4d-debugger -f json status`
- 1. Launch: `launch --executable "<4D Server>" --project "<copy>.4DProject" --arg=--headless --arg=--create-data`
- 2. Break: `breakpoints set --file "<full path>/total.4dm" --line 5`
- 3. Last event: `events` (note the highest `event_id`)
- 4. Trigger: `inspect evaluate --context repl --expression "check()"`
- 5. Wait: `wait --event stopped --after <event_id> --timeout 30s` (gives `threadId`)
- 6. Stack: `inspect stack` (gives the line and the frame `id`)
- 7. Read a value: `inspect evaluate --frame <id> --expression '$sum'`
- 8. Resume: `execution continue --thread <threadId>`
- 9. Release: `disconnect`, then stop the server you launched by its process id
- `continue` without `--thread` disables all later breakpoints: Always pass `--thread <threadId>`.
- `wait` without `--after` misses a stop that has already happened: Always pass `--after <event_id>`.
- After a step, or `continue` to a nearby breakpoint, `inspect` fails with `SESSION_NOT_STOPPED`: Do not step. Read values at the first stop, then resume, move the breakpoint and trigger again.
- The stop is one line early if `#DECLARE` is in line 1 or 2: Ask for the next line, and check the line in the stack.
- A failed `launch` can leave the server running: Find it by the path of your project copy. If the port was missed, pass `--port`.
- `scenario run` says `ok: true` even if a step failed: Read the result of each step.
- Breakpoints in class files stay after `set` or `clear`: Restart the server you launched to remove them.
Rules (extracted):
- 2. **Run it first.** Reduce the problem to one expression that fails, and write down the expected and the actual value, for example `check()` returns 5, expected 11. Run it with [4dcli](../4dcli/SKILL.md#task-router). If the error message or one `LOG EVENT` explains it, you do not need a debugger.
- Debug a **copy of the project** with a new, empty data file. Never attach to a server that has production data.
- `disconnect` leaves 4D running. Stop the server **you launched** by its own process id. Never stop a 4D process or a daemon you did not start.
- Set `FOURD_DEBUGGER_STATE_DIR` to a folder of your own in every command, so that you do not share a daemon with another session.
- 4D sends no `continued` event, so do not wait for one.
- Type names and some messages come in the system language. Do not compare them with English text.
More: read_section("4ddap", id). Sections: before-you-debug, safety, prerequisites, session-steps, step-details, known-problems-in-0-2-0, other-commands, how-4d-behaves, reading-errors, what-not-to-claim, references
