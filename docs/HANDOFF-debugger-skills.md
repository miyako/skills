# Hand-off: debugger skills for 4D coding harnesses

For a new session that adds debugging to the 4D skills, for local and frontier models. It builds on the
small-model router in [`4d-router`](../4d-router/README.md) and on
[tool4d-dap-stdio](https://github.com/miyako/tool4d-dap-stdio), whose command is `4d-debugger`.

State on 2026-12-30: skills `main` at `1303d97`, debugger `main` at `d1ff94a` (0.2.0, no release published).

## Read this first

1. The debugger works end to end against **4D Server 21.2**. It does **not** work with `tool4d`.
2. It has defects that would mislead a model. The worst: breakpoints can stop **two lines early** while being
   reported as verified. Fix these before writing a skill (Phase 0).
3. In the last test, at most 9 of 50 runs failed in a way a debugger could help with. Ten failed because the code
   did not compile. The gain on small tasks is therefore limited, and needs harder tasks to show.
4. The first thing to beat is not "no debugger". It is simply running the code and showing the result.

## Part 1. What the router work found

### The problem

"Flat" skills means that the harness lists all 49 skills in every request, and the model must choose and open them.
Frontier models cope. Open models on a 24 GB laptop, with a 32K context, had four separate problems:

| Problem | Evidence |
|---|---|
| The list uses up the context | 5,000 to 10,000 tokens per request. `AGENTS.md` adds 6,300 to 6,700, a full `SKILL.md` up to 15,000 |
| The model does not open the right skill | `4dlang` was opened in 43% of native harness runs, although every task needed it |
| The skill did not answer the question | Nothing in `4dlang/SKILL.md` said how to write a method or class file |
| The model does not know 4D | It writes `End function`, `self`, `<>`, `$n++`, or calls commands that do not exist (`Format`, `IsEmpty`) |

The first two are loading problems. The last two are knowledge problems, and loading less does not solve them.

### What each part does and what it gained

The tests differ in tasks, models and setup. **Do not add or multiply these figures.**

| Part | Purpose | Measured effect | Limits |
|---|---|---|---|
| **Cards** | Replace a full skill by a short extract, generated from the canonical text | With the router: 6.5 to 8.9 times less guidance in the context | A card leaves things out. The `4dlang` card had to grow from 3,690 to 5,149 characters |
| **Router** | Choose skills in a separate small call, so the list never enters the working context | Exactly the right skills: 43–88% → 62–92% by model. In Pi the first request fell from 10,754 to 2,531 tokens | Costs about 1,000 tokens per message. Weak on long pasted text and on requests needing several skills |
| **Router and cards in real harnesses** | The same, inside Pi, Cline, OpenCode and Qwen Code | Passed 49/384 → 132/384 | Many runs hit the 20-request limit, so the gap could be smaller with a higher limit |
| **"Writing a method or class file"** in `4dlang` | Close the knowledge gap | Passed 0/288 → 68/288 | Small tasks |
| **Syntax card** | Correct the mistakes counted in real answers | New tasks: 17/100 → 39/100 | Most answers still wrong |
| **Pairing** | Add `4dlang` whenever the chosen skills mean writing code | 32/80 → 40/80. Where it changed the prompt: 2/13 → 10/13 | Changed 13 of 80 runs |
| **Compile check** in the proxy | Compile after each change and show the first errors | New tasks: 16/50 → 29/50, at about twice the tokens of no check | Level with telling the model to run a check itself (30/50), with about 40% fewer tokens |
| **ORDA card** | Cover classic `QUERY` conversion and data model classes | 0/36 → 1/36. **No improvement shown** | Basic syntax failed first |

Details, methods and records: [RESULTS.md](../4d-router/RESULTS.md). Plain summary: [SUMMARY.md](../4d-router/SUMMARY.md).

### Conclusions to carry over

- **Let the program do it, not the model.** Routing, pairing and compiling became reliable when the proxy did them.
  Skills the model had to remember to open were often not opened.
- **Fix the earliest failure first.** The ORDA card could not help while the syntax was wrong.
- **Short, specific feedback works.** At most five errors, with the source line, and only the newest report kept.
- **Say when the work is finished.** The first compile check omitted this, and models stopped early.
- **These models are still not dependable 4D programmers.** For real work, a frontier model with the full skills
  remains the recommendation. No frontier model was measured in this work.

### What is left for a debugger to fix

Failures in the last round (50 runs per setup, five models, small tasks):

| | Does not compile | Runtime error | Wrong result | No file |
|---|---|---|---|---|
| No compiler | 30 | 0 | 1 | 3 |
| Automatic compile check | 10 | 3 | 6 | 2 |

Compiling moves failures from "does not compile" to "compiles but is wrong". Only the runtime errors and wrong
results, 9 of 50, are within reach of running or debugging the code.

## Part 2. The debugger today

`4d-debugger` is a Rust program. A background daemon owns the connection to 4D. A CLI with JSON output, an MCP
server and a scenario runner all use that daemon. Read `docs/AGENT-INTEGRATION.md`, `docs/CLI.md` and
`docs/4D-DAP-TRANSPORT.md` in its repository first.

### Checked for this document

Tested on macOS on a throwaway project, with a debug build of 0.2.0.

| Check | Result |
|---|---|
| 4D Server 21.2 `--headless`: launch, breakpoint, trigger, stop | Works. Stopped at the breakpoint about 2 seconds after launch |
| Stack, scopes, local variables, stepping | Work. Stepping showed `$sum` being overwritten instead of added to, which was the planted bug |
| `tool4d --dap` on 21.3, 21 R4 and 21 R5 | **No debugger port was ever opened**, with or without a data file or a startup method. It exits normally. 21 R4 crashed once |
| `tool4d --lsp --dap` together (21 R5) | Stays running, but only the language server connects |
| MCP tool list | 23 tools, about 1,700 tokens in every request (characters ÷ 4) |
| Finding the bug one CLI call at a time | 36 calls and about 11,000 characters of JSON, about 2,800 tokens before counting repeated history |

`tool4d --help` lists `--dap`, and the binary contains the `DAP_READY` text, so ask 4D whether this is meant to work.
If it did, no 4D Server licence or install would be needed.

### Defects to fix before writing a skill

1. **Breakpoints stop on the wrong line if the file has no `//%attributes` first line.** All were reported as
   `verified: true`.

   | File | Asked for | Stopped at |
   |---|---|---|
   | First line is `//%attributes = {}` | 3, 5, 8 | 3, 5, 8 |
   | No such line | 5, 7 | 3, 5 |
   | No such line, CRLF line ends | 3, 5, 8 | 1, 3, 6 |
   | No such line, another small method | 3, 5, 8 | never stopped |

   The local variables confirmed the real position. Models normally write files without that line. The cause of the
   "never stopped" case is unknown. Class files, form methods and other builds were not tested. Either correct the
   line in the bridge or debug a copy of the project in which every method has the header. Always compare the stack's
   line with the one requested.
2. **`--wait` returns an old stop.** `step-over --wait` and `continue --wait` wait from event 0
   (`src/daemon/rpc.rs`, `after` defaults to 0), so each call returns the first stop again. Until fixed, pass the last
   event id to `wait --after`. The default should be the newest event at the time of the call.
3. **After `continue`, `status` still says stopped.** 4D did not send a `continued` event, and the state changes only
   on that event.
4. **`evaluate` without `--frame` returns an empty result with `ok: true`.** With `--frame` the values are right.
   While stopped, it should use the top frame.
5. **Scenarios cannot launch 4D.** The runner calls `session.launch_stdio`, not the TCP launch that 4D uses.
6. **Text to correct:** `TROUBLESHOOTING.md` says that only stdio launch is supported, and the MCP `debug_attach`
   schema gives `websocket` as the default transport.

Filed in the debugger repository, in the same order: [1](https://github.com/miyako/tool4d-dap-stdio/issues/2), [2](https://github.com/miyako/tool4d-dap-stdio/issues/3), [3](https://github.com/miyako/tool4d-dap-stdio/issues/4), [4](https://github.com/miyako/tool4d-dap-stdio/issues/5), [5](https://github.com/miyako/tool4d-dap-stdio/issues/6), [6](https://github.com/miyako/tool4d-dap-stdio/issues/7).
Defect 5 was found by reading the code, not by running a scenario.

### Other limits

- One debugger client at a time, normally on port 19815. An open 4D or VS Code debug session will conflict.
- `disconnect` leaves the server running. Whoever launched it must stop that process, by its own process id.
- `evaluate` runs real code. A method with side effects changes real data.
- Arguments that start with a dash need `--arg=--headless`, not `--arg --headless`.
- Type names come back in the system language, for example `実数`. Do not match on them.
- `DELAY PROCESS` also freezes the debugger until the delay ends.

### Reproduce the line defect

```text
4d-debugger launch --executable "<4D Server>" --project "<copy>/Project/App.4DProject" \
    --arg=--headless --arg=--create-data --arg=--opening-mode=interpreted
4d-debugger -f json events                                    # note the last event_id
4d-debugger breakpoints set --file "<full path>/total.4dm" --line 5
4d-debugger inspect evaluate --context repl --expression "check()" &
4d-debugger -f json wait --event stopped --after <event_id>
4d-debugger -f json inspect stack                             # compare "line" with 5
```

Here `check` calls `total`, and `total.4dm` has no `//%attributes` line. Set `FOURD_DEBUGGER_STATE_DIR` to a folder of
your own so that you do not share a daemon with another session.

## Part 3. Plan

### Goal

Raise the share of 4D tasks solved, or lower the tokens per solved task, by letting the harness see what the code
does when it runs. Test local and frontier models separately.

### Phase 0. Make the tool trustworthy (debugger repository)

- Fix defects 1 to 5, each with a test against a real 4D Server.
- Publish a release with checksums. Until then `4dtools` cannot install it.
- Test the full 4D application as a target. Only 4D Server has been verified.
- **Done when** a scripted session finds the planted bug on a file without the attributes line, on macOS and Windows.

### Phase 1. Run the code, without a debugger (this repository)

Extend the proxy's compile step. When the project compiles, run a check named by the user with `tool4d`, and show the
result in the same short form: the runtime error with its line, or expected and actual values.

- This needs no licence, no server and no port. `4d-router/router/compile_check.py` already copies the project,
  attaches a report to the tool result and removes the older one.
- Running code is new. The current check only compiles. Make it a separate option, off by default, on a copy of the
  project and with an empty data file.
- It may remove most of the need for a debugger on small tasks. That would be a good result.

### Phase 2. One command that traces (debugger repository)

Local models did poorly with long tool loops, so do not give them 23 tools. Add one command that does the whole
session and prints a short text:

```text
4d-debugger trace --project P --call "check()" --break total.4dm:5 --watch '$sum' --watch '$item.price' --max-stops 6

stop  line                             $sum  $item.price
1     5 $sum:=$item.price*$item.qty    0     2
2     5 $sum:=$item.price*$item.qty    6     5
result: 5
```

This output is a proposal, not something that exists. Aim for under 300 tokens. The command should copy the project,
start and stop its own server, check the stopped line, and have a time limit.

### Phase 3. The skill (this repository)

Add `4d-skills/skills/4ddebug/SKILL.md`. The debugger's design document suggests the name `4d-debugger`; `4ddebug`
matches the other skills here. Contents, in this order:

1. When to use it: the code compiles, and the result is wrong or the cause of a runtime error is unclear. Not for
   syntax errors (`4dcompile-errors`), and not when one `LOG EVENT` would answer the question (`4dcli`).
2. Reproduce first: one expression that fails, with its expected value.
3. The `trace` command, with one worked example.
4. State a cause before changing code. Run the same trace again after the change.
5. Safety: a copy of the project, never production data, `evaluate` runs code, stop what you started.
6. The step-by-step CLI or MCP session, in `references/`, for frontier models.

Also needed:

- `4dtools`: provisioning entry. Follow what
  [#267](https://github.com/miyako/skills/pull/267) did for `tool4d-lsp-stdio`.
- `4d-router/rules.json`: a one-line hint, and `4ddebug` in `companion` so that `4dlang` comes with it. Update the
  routing tests, then replay the recorded choices to check that no other route gets worse.
- Links from `4dcli` (`references/testing-and-diagnostics.md`), `4dlsp` and `AGENTS.md`.
- `4dlang` or `4dmethods`: mention the `//%attributes` line only if defect 1 cannot be fixed in the tool.

### Phase 4. Measure

Compare these setups on the same tasks:

| Setup | What it tests |
|---|---|
| A. Router and compile check | The current state |
| B. A, plus the run result (Phase 1) | Is running enough? |
| C. B, plus the trace added by the proxy when a check fails | Does automatic debugging add anything? |
| D. B, plus the `4ddebug` skill, used when the model decides | Does the model use it well? |

- **The debugger is worth shipping only if C or D beats B.**
- **Local models:** the five used before. LFM2.5 is excluded because it spends its answer limit without writing code.
- **Frontier models:** full skills without the router, setups B and D. These runs cost money, so agree a budget with
  the user first.
- **Tasks:** at least 20 repairs of existing code with a planted bug that compiles. Vary them: wrong operator, wrong
  loop bound, null attribute, wrong parameter order, shared-object errors, class state, a bug two calls away from the
  symptom, and several files. State the symptom, never the location. This also covers part of
  [issue 258](https://github.com/miyako/skills/issues/258).
- Freeze the tasks before writing the skill, and check that each reference fix passes and each bug fails. After any
  change made because of the results, use new tasks.
- Record passes, tokens per task and per pass, requests, time, and whether the first edit was in the right method.
- Run at least two seeds. With 50 runs per setup, differences of a few answers are noise.

`4d-router/eval/harness.py` runs Pi, OpenCode, Cline, Qwen Code and Aider, counts tokens, and resumes after a stop.
`eval/compile_tasks2.json` shows the task format. New setups go next to `router-auto`.

### Risks

| Risk | What to do |
|---|---|
| 4D Server is needed, and may need a licence | Ask 4D about `tool4d --dap`. Do Phase 1 first, which needs only `tool4d` |
| Running code changes data | Copy the project, use an empty data file, never attach to production |
| Debug output fills a 32K context | One command, short output, only the newest report kept |
| The model trusts a wrong line | Check the stopped line in the tool, and report a mismatch as an error |
| Another debug session is open | Use a free port and a separate state folder. Never stop a process you did not start |

## Working rules from this project

- Work in a separate worktree and branch. Do not change `main` or the `dist` branches directly, and do not merge or
  release without the user's approval. A push to `main` publishes `dist` and `dist-local`.
- The canonical skills are the only authority. Cards are generated, never edited.
- Do not run two copies of the same `tool4d` build at once. Startup sometimes crashes, so retry once.
- Run one local model at a time. Start Qwen3-Coder-30B with `-ctk q8_0 -ctv q8_0` on a 24 GB machine.
- Do not change the model files. Stop only servers you started.
- Report results that show no improvement as clearly as the others.

Checks before a pull request:

```text
python3 .github/scripts/validate_skills.py
python3 .github/scripts/check_skill_integrity.py
python3 4d-router/generate.py --check
python3 -m unittest discover -s 4d-router/tests
```

## First steps for the new session

1. Read this file, `4d-router/SUMMARY.md`, and the three debugger documents named in Part 2.
2. Ask the user whether other work is active in the debugger repository, whether 4D Server may be required, and what
   budget the frontier runs have.
3. Check which of the filed defects are still open, reproduce defect 1, and start Phase 0.
4. Write and freeze the repair tasks before the skill.
