---
name: 4d-debugger
description: >
  Drive a live 4D debugging session through the 4d-debugger bridge
  (DAP over TCP). Launch or attach to a 4D Server / 4D executable with
  debugging enabled, set breakpoints, wait for stops, inspect stack frames
  and variables, evaluate expressions, step and continue, and disconnect
  without terminating the debuggee. Use when a task needs runtime state —
  variable values, call stacks, breakpoint hits — rather than static
  validation; use 4dlsp for compile-time checks and 4dcli for scripted
  runs without a debugger.
---

# 4D Debugger

## Scope

This skill operates a real 4D debug session through `4d-debugger`, a
Rust bridge that speaks the Debug Adapter Protocol to 4D's built-in
debugger and exposes it as a CLI, a daemon with NDJSON IPC, an MCP stdio
server, and an optional local DAP proxy.

Use it when you need **runtime evidence**: why a method took a branch,
what a variable holds at a stop, which caller reached a line, whether a
breakpoint actually binds. Do not use it for syntax validation
([4dlsp](../4dlsp/SKILL.md)) or for compile-and-run scripts
([4dcli](../4dcli/SKILL.md#task-router)).

## When to attach versus launch

| Situation | Command |
|---|---|
| 4D is already running with debugging on (e.g. started by hand, by the 4D app, or by a previous launch) | `attach --port 19815` |
| You need a fresh debuggee from a `.4DProject` | `launch --project <path.4DProject> --transport tcp` |
| A long-running interactive session you will drive repeatedly | `attach`, then keep using the same `--session` id or the daemon's active session |

Launch spawns `<4D Server> --project <path> --dap` and waits for the
debugger port before attaching. It needs a project path; attach needs a
host/port (default `127.0.0.1:19815`, which is `publication_port + 2`
from the project's `settings.4DSettings` — see the project's actual
setting if attach fails). Minimum supported 4D is 20R8; verified live on
4D Server 21.2.

**Single client:** the 4D adapter accepts exactly one DAP client. A
second `initialize` is rejected. The bridge already holds that slot —
`disconnect` before handing the port to another tool, and never run two
bridges against the same debuggee.

## Prerequisites

Before every session, check the target project's
`Project/Sources/dependencies.json` (relative to that project's root)
and follow [4dcomponents](../4dcomponents/SKILL.md) if dependencies need
staging — the debuggee must resolve them at startup.

The bridge binary is `4d-debugger`. Prefer
`tools/4d-debugger/4d-debugger` (or `.exe`) over a system copy; if it
does not exist, provision it via
[4dtools](../4dtools/SKILL.md#4d-debugger-provisioning). Verify with
`4d-debugger --version`.

The 4D side must be a **resident** process for attach: `4D Server.app`
(headless service) or `4D`/`tool4d` started so it stays alive. Ephemeral
runners that exit after `On Startup` close the debug port before you can
attach — launch with `--startup-method=<method>` and
`--opening-mode=interpreted` when you control startup, or use a project
whose startup path idles.

## Command surface

All commands take `-f json` for machine-readable envelopes
(`schemaVersion`/`ok`/`command`/`sessionId`/`data`/`error`). Exit codes:
`0` ok, `1` runtime failure, `2` usage/config, `3` not found,
`4` timeout, `5` unsupported capability, `6` permission denied. When
several sessions could apply, pass `--session <id>` or set it once via
the returned `sessionId`.

```
4d-debugger doctor                     # find 4D installs, daemon status
debug-launch / attach                  # see table above
debug-breakpoints set|list|remove|clear
debug-execution pause|continue|next|step-in|step-out|terminate
debug-inspect stack|scopes|variables|evaluate
debug-events [--follow]
debug-wait --event stopped [--timeout 30s]
debug-snapshot                        # stack+scopes+variables composite
debug-disconnect                      # release debuggee, keep it running
debug-status / debug-capabilities
debug-daemon start|status|stop        # persistent session owner
debug-mcp                              # MCP stdio server (22 tools)
debug-serve --http 127.0.0.1:PORT     # HTTP+SSE front end
debug-proxy --listen 127.0.0.1:19816  # standard-DAP endpoint for editors
```

MCP and HTTP/SSE front ends delegate to the same daemon RPC dispatch —
behavior is identical; prefer the CLI for one-shot agent use.

## Workflow

### 1. Confirm capabilities before claiming support

```
4d-debugger -f json capabilities
```

The negotiated capability set is recorded per session. The real 4D
adapter's surface is narrower than a generic DAP adapter — do not assume
`stepIn` granularity, conditional breakpoints, or exception filters work
just because DAP defines them. If a command returns exit `5`
(`CAPABILITY_UNSUPPORTED`), report that; do not retry variants or claim
the feature. Check `docs/DAP-COMPATIBILITY.md` in the tool repository
for the verified matrix.

### 2. Set breakpoints by source path

```
4d-debugger -f json breakpoints set \
  --source /abs/path/Project/Sources/Methods/Foo.4dm \
  --lines 12,18 --conditions '12: $x > 0'
```

- Paths are **project-absolute or absolute**; on remote/mapped setups
  configure `[[source_mappings]]` so local paths translate (see
  `docs/CONFIGURATION.md`).
- The adapter returns bare `{"verified": true}` entries — the bridge
  merges your requested line/condition back into stored state, so
  `breakpoints list` shows real metadata.
- A breakpoint on a **call-assignment line** (e.g. `$x := Foo()`) may
  not bind; put it on the first statement inside the callee or the next
  line. Verify with `breakpoints list` → `verified`, then confirm with a
  real stop.
- `breakpoints remove --lines ...` and `clear --source ...` work per
  source file.

### 3. Wait for the stop — do not poll blindly

```
4d-debugger -f json wait --event stopped --timeout 60s
```

`wait` returns the `stopped` event payload (reason, threadId,
`stop_generation`). Every stop bumps `stop_generation`; treat stack
frames and `variablesReference`s as valid **only for the current
generation** — after any resume, re-fetch `stack`/`scopes`/`variables`.
Stale references make the adapter hang rather than error.

### 4. Inspect

```
4d-debugger -f json inspect stack --thread 4
4d-debugger -f json inspect scopes --frame <frameId>
4d-debugger -f json inspect variables --ref <variablesReference>
```

- `stack` returns frames newest-first with `name`, `source.path`,
  `line`, and a numeric `id` used as `--frame`.
- `scopes` on a frame returns `Argument`/`Local`/`Process`/
  `Interprocess` containers — pass each scope's `variablesReference` to
  `variables` to expand.
- The **stopped thread may not appear in `threads`** (observed: stopped
  threadId `4`, while `threads` lists `3` AdminWorker). Use the
  `threadId` from the `stopped` event, not from `threads`.

### 5. Evaluate safely

```
4d-debugger -f json inspect evaluate --expression '$x + 1' --thread 4
```

- The adapter accepts `evaluate` **while running** — that is how the
  official extension's "Attach and Run" works. Still prefer evaluating
  at a stop for meaningful values.
- Evaluate is an expression context: it can read variables and call
  side-effect-free expressions, but treat anything with side effects
  (writes, `ALERT`, method calls that mutate) as a debug action, not a
  query. There is no dry-run flag; the `[permissions]` profile can deny
  `allow_evaluate` entirely (`PERMISSION_DENIED`, exit `6`).
- Empty evaluate results are possible on the real adapter — an empty
  `result` is not proof the expression was invalid; check `verified`/
  error fields and prefer `variables` for authoritative state.

### 6. Step and continue

```
4d-debugger -f json execution next --thread 4
4d-debugger -f json execution step-in --thread 4
4d-debugger -f json execution step-out --thread 4
4d-debugger -f json execution continue --thread 4
```

`next`, `stepIn`, `stepOut` and `continue` are all verified live on
4D Server 21.2, including stepping **across method boundaries**
(`stepIn` into a called project method, `stepOut` back to the caller's
call line). After each command, `wait --event stopped` (or `continued`
for continue) before inspecting again.

### 7. Disconnect without terminating

```
4d-debugger -f json disconnect
```

`disconnect` detaches the DAP client and **leaves the 4D process
running** — the debuggee continues to completion. This is the correct
end state for "debug, inspect, release". `execution terminate` exists
but is gated by permissions and kills the debuggee; do not use it
unless termination is the explicit goal.

## Adapter quirks (verified on 4D Server 21.2)

These are real behaviors, not bugs in the bridge — design around them:

- **`DELAY PROCESS` freezes the in-process debugger.** The duration unit
  is *ticks* (1/60 s), not milliseconds — `DELAY PROCESS(300)` sleeps
  ~5 s, `DELAY PROCESS(3600)` ~60 s. While a delay elapses the debug
  adapter cannot answer DAP requests: `continue` into a long delay
  appears to time out client-side even though it succeeded. Keep test
  delays short (e.g. `DELAY PROCESS(60)` = 1 s) or avoid them.
- **Second client rejected.** The adapter allows one DAP client;
  `initialize` from a second connection fails with a localized
  "debugger is already…" error.
- **Stopped thread invisible in `threads`.** The stopped threadId
  (observed `4`) does not appear in `threads` responses; `AdminWorker`
  (id `3`) does. Trust the `stopped` event's threadId.
- **Per-generation references.** `variablesReference`, stack frame ids
  and scopes belong to one stop. After `continue`/`next`, re-inspect
  from scratch; reusing an old ref hangs the adapter.
- **Breakpoint hit on call-assignment lines is unreliable** — see step 2.

## Interpreting common errors

| Symptom | Likely cause | Action |
|---|---|---|
| Attach/launch timeout, port never opens | Project exits early (`tool4d`-style runner), missing data file, `--dap` unsupported on that build | `doctor`; check `settings.4DSettings` `publication_port`; pass `--create-data`; use `4D Server` |
| `PERMISSION_DENIED` (exit 6) | `[permissions]` profile or `--profile` restricts the operation | Check effective profile; do not bypass |
| `CAPABILITY_UNSUPPORTED` (exit 5) | Adapter lacks the capability (e.g. exception breakpoints) | Report the gap; see `docs/DAP-COMPATIBILITY.md` |
| `NOT_FOUND` (exit 3) | No session, or session ended | `status`; re-attach/launch |
| `TIMEOUT` (exit 4) | Debuggee busy in frozen code (long `DELAY PROCESS`), or stale `variablesReference` | Shorten delays; re-fetch references after resume |
| Second `initialize` rejected | Another client holds the single debug slot | `disconnect` the holder first |
| `verified: false` or no stop | Breakpoint didn't bind (call-assignment line, wrong path mapping) | Fix line/path; check `[[source_mappings]]` |

## What not to claim

- Do not claim exception breakpoints, conditional/​logpoint hits, or
  instruction-level stepping work — the adapter's verified surface is
  breakpoints, stack/scopes/variables/evaluate, next/stepIn/stepOut,
  continue, pause (advertised, thin live coverage).
- Do not claim multi-client or remote-attach beyond loopback/`--host`
  TCP — WebSocket and TLS transports are implemented but unverified
  against a real 4D build.
- Do not claim the bridge terminates 4D on `disconnect` — it does not.

## References

- Tool docs (authoritative): `docs/4D-DAP-TRANSPORT.md`,
  `docs/DAP-COMPATIBILITY.md`, `docs/CLI.md`, `docs/MCP.md`,
  `docs/TROUBLESHOOTING.md` in `miyako/tool4d-dap-stdio`.
- Provisioning: [4dtools](../4dtools/SKILL.md#4d-debugger-provisioning).
- Static checks stay with [4dlsp](../4dlsp/SKILL.md); scripted
  compile-and-run stays with [4dcli](../4dcli/SKILL.md#task-router).
