# Hand-off: raising the success rate of local models on 4D code

For the next session on [`4d-router`](../4d-router/README.md). It says what still fails, why, and what to try, in order.
Skills `main` is at `2957df5` (2026-12-31), published as v0.1.12. Method and records: [RESULTS.md](../4d-router/RESULTS.md).

## Read this first

1. **Most of the remaining failures in the newest test were cut off by our own limits.** With hints on, 16 of 150 runs
   failed. 8 hit the 4,096-token limit for one reply and 6 the limit of 20 requests. Of the 134 runs that ended
   normally, 132 passed. Look at this before adding any more knowledge.
2. **The model matters more than any technique.** Qwen4 passed 29 of 30 and 26 of 26 repairs. The average hides this.
3. **The repair tasks are now too easy for the best model.** Without harder tasks, further progress cannot be measured.
4. **Writing new code is the weak spot**: 29 of 50, against 86 to 89% for repairs that come with a check.

## Where we stand

The tests differ in tasks, models and setup. Do not compare or multiply the rows.

| Work | Setup | Passed |
|---|---|---|
| New method or class, no check supplied | Pi, compile check | 29/50 (58%) |
| Repair with a check that shows the bug | Pi, compile and run check | 223/260 (86%) |
| Repair that needs a 4D fact, plus controls | The same, with hints | 134/150 (89%) |
| New method or class, before the compile check | Pi, Cline, OpenCode, Qwen Code | 132/384 (34%) |
| Choosing exactly the right skills | Router, by model | 62 to 92% |
| - requests needing several skills | Router, six models | 59% |
| ORDA against a real database | Cards only, no compile check | 3/72. Not retested ([issue 273](https://github.com/miyako/skills/issues/273)) |
| Real project, forms, several files | | **Never measured** ([issue 258](https://github.com/miyako/skills/issues/258)) |

By model, with the best setup in each test:

| | New code (of 10) | Repairs, round 2 (of 26) | 4D facts (of 30) |
|---|---|---|---|
| Qwen4-35B | 6 | 26 | 29 |
| Qwen3.6-35B | 5 | 23 | 28 |
| Gemma4-26B | 6 | 20 | 23 |
| Qwen3-Coder-30B | 7 | 21 | 26 |
| GPT-OSS-20B | 5 | 21 | 28 |

One or two runs per cell: differences of two or three are noise.

## Why runs still fail

How each run ended, from the run logs:

| | Hints test, hints on | Hints test, hints off | Repairs, round 2 |
|---|---|---|---|
| Runs | 150 | 150 | 130 |
| **Failed** | **16** | **30** | **19** |
| - reply cut off at 4,096 tokens | 8 | 7 | 3 |
| - stopped at 20 requests | 6 | 20 | 8 |
| - ended normally, but wrong | 2 | 3 | 8 |
| Passed after a normal end | 132 of 134 | 114 of 117 | 107 of 115 |

- **Cut-off replies:** 6 of the 8 are Gemma4. In 5 of the 8 the model had not changed any file. Successful runs needed
  a median of 1,524 output tokens in total, so a single reply of 4,096 is probably runaway reasoning. The logs do not
  record the text, so **this is not confirmed**. Qwen3-Coder does not reason and was cut off once too.
- **No change, no feedback:** in 8 of the 16 failures no file was different at the end, and 7 never got a single report.
  The compile check, run check and hints all start after a change, so those 7 runs got no help.
- **The proxy already has the missing information.** At startup it runs the check on the unchanged project
  (`now` in `router/proxy.py`), but prints the result only to its own console.
- **Quietly wrong results get no hint.** Hints are looked up by error code or unknown name. `@` as a wildcard (h12) and
  the first day of the week (h19) make 6 of the 16 failures, and the original code raises no error.
- **New code:** 21 of 50 failed. 9 compiled but were wrong, 10 did not compile (7 at the request limit), 2 wrote no
  file. Nothing checked the results, because nobody supplied a check.
- **Routing leaves skills out; it rarely adds wrong ones.** On requests that need several skills, a needed skill was
  missing in 68 of 126 runs. Most often: `4dstartup` 18, `4dform` 17, `4dorda` 13, `4dcatalog` 11.
- **Invented command names are now a small part:** 45 of the 536 runs with a report.

## What to try

### Step 0. Measure the limits (no new technique)

Rerun `router-hints` on the 30 hint tasks with three settings: as now; 16,384 output tokens and 40 requests; as now plus
a reasoning budget. The installed `llama-server` has `--reasoning-budget N` and `--reasoning-budget-message`. Record
`reasoning_content`, the finish reason and the last message in each run record, which are missing today.

- Run **all** tasks, not only the ones that failed. Failed runs improve on a rerun by chance alone.
- If a longer reply passes more: recommend the setting in `INSTALL.md`; no code needed.
- If it only burns tokens: a budget is the fix, and technique 2 is worth more.
- `MAX_OUTPUT` and `MAX_REQUESTS` are constants in `eval/harness.py`. The installed proxy sets no such limits; the
  user's coding tool does.

### Refine what we have

| | Change | Evidence for it | Cost |
|---|---|---|---|
| **1. Start with the evidence** | Show the compile and check result of the **unchanged** project with the first request | 7 of 16 failures never saw a report. The result is already computed | Small |
| **2. Do not let it stop early** | If a reply is cut off, or the model ends while the check fails, continue once: "The check still fails. Change the file now." With reasoning off or limited | 8 of 16 failures ended this way, all by a cut-off reply | Medium. The proxy must see the end of a streamed reply |
| **3. Hints from the source** | When a check fails without an error, look for known traps in the changed or failing file: `Day number`, `=` on text | 6 of 16 failures are two such traps | Small. Extend `router/hints.py`; the facts stay in `4dlang` |
| **4. Companion skills** | Ask the router to split the request into parts and choose for each. Add tested pairs in `rules.json`, such as a startup dialog needing `4dstartup` and `4dform` | 68 of 126 misses are omissions; pairing `4dlang` worked before | Small, some routing tokens |

### New techniques

**5. A fresh second attempt.** If the check still fails at the end, restore the files and start again with an empty
context, giving only the last error. Replaying the two recorded repair rounds, choosing by the *visible* check:

| | One attempt | Second attempt if the check fails |
|---|---|---|
| Passed, of 130 | 112 and 111 | 118 and 118 |
| Prompt tokens per task (mean) | 38,100 | 46,100 |

12 of 130 runs needed the second attempt. This is a replay, not a test: the rounds were separate runs of the same setup.
Six or seven answers per round still passed the visible check and failed the hidden ones, which no retry fixes.

**6. Hand over to a stronger model.** The same replay on the hint tasks, with Qwen4 taking over when the check fails:
the other four models go from 105 to 118 of 120. But Qwen4 alone passes 29 of 30, and a 24 GB machine must unload one
model to load another. For most users the honest advice is simpler: **use Qwen4**. The idea is worth more where the
second model is a frontier model that is paid only for the hard cases. That has not been measured.

**7. Checks for new code, written first.** New code is the weakest area because nothing tells the model it is wrong. In a
separate small call, turn the request into three to five calls with expected results, show them to the user to confirm,
save them as the check method, then use the existing run check. Test the first half alone before building the rest: on
the 20 recorded new-code tasks, how often are the generated expectations correct? Below about 90%, wrong checks would
do more harm than good.

**8. Verified examples close to the request.** Knowledge moved the numbers most so far: 0 to 68 of 288 for "Writing a method
or class file", 17 to 39 of 100 for the syntax card. Add one or two short examples that compile, chosen by what the
request needs (loop over a collection, computed attribute, date to text). There are 449 distinct passing answers over 76
tasks to learn from. They must not go into the examples of a test that uses the same tasks.

**9. Facts about the open project.** On real work the model must know the project's method parameters, classes, tables and
fields. The proxy knows the project folder, so it can add a short digest of the relevant ones. There is no evidence yet,
because no test has a real project. Build it together with the tasks of issue 258.

**10. Parameter order of commands.** When an error names a command, or a real command is used wrongly, show its syntax line.
Small gain expected (invented names are in 45 of 536 runs), but it also helps with new code.

### Leave for later, or drop

- **Training (LoRA).** 76 small tasks are too few, and it must be repeated for every model. Try after 5, 7 and 8.
- **Constraining output to a 4D grammar.** The code sits inside JSON tool calls, and syntax is no longer the main failure.
- **More work on the debugger for local models.** Only 2 of the 16 failures ended normally with a wrong result. It
  remains useful for people and larger models.
- **Longer cards.** The ORDA card grew by 660 tokens without a shown gain. Settle issue 273 first.

## Suggested order

| Step | Work | Decide |
|---|---|---|
| A | Step 0, limits | Which limits every later test uses |
| B | Harder tasks: at least 40 new ones, frozen first. Half new code without a check, half in a real project (ORDA, forms, several files). Aim for Qwen4 at 40 to 70% | Covers issues 258 and 273 |
| C | 1, 2 and 3 together, against the current setup | Keep if better; then remove one at a time |
| D | 5, then 7 | Separately |
| E | 8 and 9 | Separately, on the real-project half |
| F | 4, with a new frozen routing set of at least 25 requests needing several skills | The old set has 7 such requests and has been studied |

## How to measure

- **The hint and repair tasks are now development data.** This document studied their failures. Use them for tuning, never
  for a final claim.
- Freeze tasks and their checksums before writing the change (`eval/hint_tasks.sha256` shows how).
- Compare pairs (same model and task) with an exact sign test. With 150 pairs, about 10 points is the smallest difference
  that shows reliably. Run two rounds when it matters.
- Report passes, tokens per passed task, and **how each run ended**. Give Qwen4 its own line.
- A round of 150 runs took 2.5 to 3 hours per setup on this machine. Pilot on 10 tasks and two models first.
- `eval/harness.py` has its own proxy. Put techniques 1, 2 and 5 in shared code, and test the installed proxy
  (`router/proxy.py`) as well.

```bash
python3 4d-router/eval/harness.py --harnesses pi --arms router-run router-hints \
    --tasks 4d-router/eval/hint_tasks.json --out runs/limits.jsonl
```

`LLAMA_SERVER`, `GGUF_DIR`, `TOOL4D` and `HARNESS_HOME` select the server, the models, tool4d and the work folder.

## Rules that stay in force

- Generate cards and hints from the canonical skills. Never keep a second copy, and never cut the canonical text to save tokens.
- Do not change model files, `main`, `dist` or `dist-local` directly. Merging and publishing need the owner's approval.
- Start and stop only your own servers. Never run two model servers at once on this machine.
- If a technique does not help, say so and record it.

## Also open

- [Issue 258](https://github.com/miyako/skills/issues/258) real projects, [260](https://github.com/miyako/skills/issues/260)
  writing guidance in other skills, [261](https://github.com/miyako/skills/issues/261) context length,
  [262](https://github.com/miyako/skills/issues/262) serving sections, [273](https://github.com/miyako/skills/issues/273) ORDA retest.
- [Debugger pull request 15](https://github.com/miyako/tool4d-dap-stdio/pull/15) fixes issues 8 to 14. After a release that
  contains it, remove the matching rows from "Known problems in 0.2.0" in `4ddap`.
