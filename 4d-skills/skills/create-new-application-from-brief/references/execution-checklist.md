# Execution Checklist for a New Agent

Use this when the agent has not run the challenge before, has limited context, or needs a deterministic path through the brief. It is a short, gated loop. Do not proceed to the next section until the current checkpoint passes. Read only the owning 4D skill files needed for the next step; do not preload the whole skillset. Keep emerging evidence named according to [evidence naming](evidence-naming.md).

A gate passes only when a command was actually run and its recorded result is success. Your own summary is not evidence.

## 1. Write the trial card

Before editing application code, create `TRIAL-NOTES.md` with:

- the exact brief and one observable acceptance result;
- the operator, daily workflow and deliberately deferred scope;
- the chosen interaction concept and one rejected alternative;
- the skillset commit, 4D version, workspace and absolute deadline;
- the evidence location.

Commit the baseline and the trial card. Checkpoint: `git status` is clean and the acceptance result can be tested without reading source code.

## 2. Prove the smallest vertical slice

Do not design every form before the first build. Build in this order:

1. the catalog and ORDA data layer for the acceptance records;
2. one startup method and one usable form;
3. the acceptance seed data;
4. a real compile;
5. a real launch.

Checkpoint: a clean launch shows the intended first form and its expected content; a headless test can read and write the seeded data; a second launch does not duplicate it. A launch that produces no window, or a blank window, is a failure. If a Web Area is involved, follow the owning `4dform` page/POSIX-path guidance and check the first window again after the fix.

## 3. Grow by small, verified increments

For every feature, finish this loop before starting the next:

1. add the method or data change;
2. run syntax validation and a real compile;
3. run the smallest runtime test that exercises the change;
4. record the command and result in the evidence destination.

Checkpoint: the new feature has a passing runtime result, not just successful compilation. If a gate fails, fix that gate before adding another feature.

## 4. Finish the acceptance path before polish

Run and record all of these against the working project:

- clean first launch and second launch;
- the brief's positive acceptance scenario;
- invalid or rejected input;
- save, close and reopen;
- seed idempotence;
- tutorial skip, resume and replay;
- the useful report or summary;
- a real desktop screenshot of the default first window and key states.

For a `tool4d` restart test, commit a change to a fresh disposable data file, exit, then open that same file in a second process. Before replaying any actions, assert both the expected seed count and a changed value by record ID. Recreating the seed can reproduce the count while losing the edit.

When the brief depends on history, test what current state alone cannot show:

- **Time windows:** For half-open intervals, exclude arrival at the window end and departure at its start. Include a one-second overlap. Test a gap between visits and, for a distinct-object report, count both visits together only once.
- **Issued documents:** Save the original content before correction. Re-read it by ID afterward and compare it with the saved copy. Check that the new edition links to the original and contains the correction.

Checkpoint: the evidence contains commands, expected and actual results, and screenshots that are correctly labelled as runtime captures or static previews (`runtime-` and `preview-` prefixes). A successful compile, runtime suite or plan does not replace inspecting the rendered default first window.

## 5. Hand off with an honest state

Before stopping:

- commit the tested source and confirm the working tree is clean;
- record the tested commit separately from runtime-generated files;
- list pass, fail and not-tested gates separately;
- state the exact next action for an unfinished gate;
- verify the evidence destination is accessible.

Checkpoint: another agent or reviewer can start from the committed repository and reproduce the first launch and acceptance scenario without asking you for hidden context.

## Stop rules and low-context safety

- If a required gate fails, do not describe the feature as complete.
- If two repair attempts do not fix the same compile or runtime failure, reduce scope to the last passing vertical slice.
- Before a long operation or when context is running low, write a five-line resume note: trial ID, current commit, last passing gate, exact next action, first failing command. Commit it if practical.
- A context-exhausted attempt and its continuation are the same trial. Keep the deadline, trial ID, repository and checkpoints unchanged.
- Do not replace a failed check, an inaccessible runtime or missing evidence with a claim. Report the limitation.

## Common failure patterns

These are warning signs, not things to do:

- reading every linked skill before building anything, then running out of context;
- adding many forms before proving one startup window;
- treating an LSP pass, JSON parse, process exit or successful compile as proof of a working screen;
- changing a test or shrinking its acceptance criteria to get green;
- pasting a static form preview as a runtime screenshot;
- continuing after a failing gate because the next feature looks easy;
- stopping at midnight without a resume note or an honest handoff.
