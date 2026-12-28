---
name: 4dbugreport
description: >
  Prepare a bug report for 4D that 4D can act on: a title, summary,
  environment (platform, OS version and build, architecture, 4D version and
  build number), description, steps to reproduce, expected and actual
  results, notes, workaround and what was not tested, plus a ready-to-test
  standalone reproduction project. Covers isolating the real trigger with
  variants and controls, running the repro headless on selected installed 4D
  builds with run_repro.py, capturing environment facts for privacy review,
  and packaging. Use when 4D (the language, ORDA, SQL, a command, the
  compiler, a form) behaves differently from its documentation and the user
  wants to report it.
---

# Reporting a Bug to 4D

## Scope

This skill turns an observed misbehaviour of 4D into a report 4D can
reproduce: a Markdown report and a zip with a minimal 4D project, the results
of running it, and the environment it ran in. The agent prepares the files;
**the user files the report**. Never submit a report, post to a forum or open
a ticket on the user's behalf.

Use it after the problem has been seen in a real project. Use the 4D skill
for the area (`4dlang`, `4dorda`, `4dform`, `4dcli`, ...) to understand the
expected behaviour first: a report must cite what 4D documents, not what was
assumed.

## Procedure

1. **Isolate the trigger.** Try reproducing without the project's components,
   plugins, external tools and network services. If the behavior disappears,
   report the dependency or interaction rather than asserting a 4D defect.
2. **Build a minimal reproduction** from
   [`assets/repro-template/`](assets/repro-template) (see
   [Reproduction project](#reproduction-project)).
3. **Isolate the trigger** with variants and controls (see
   [Isolating the trigger](#isolating-the-trigger)). If the matrix does not
   establish one condition, preserve the observations and state the ambiguity.
4. **Run authorized available 4D builds** with
   [`scripts/run_repro.py`](scripts/run_repro.py). Review the repro code before
   execution: an isolated project copy is not a sandbox and code can still
   access external files or services. Record builds not run.
5. **Write the report** from
   [`references/report-template.md`](references/report-template.md). Fill in
   every section; write "not tested" rather than leaving one out.
6. **Hand over** the report and the zip with a one-paragraph summary. The user
   decides whether, where and how to file it.

[`references/example-cluster-index-in-subquery.md`](references/example-cluster-index-in-subquery.md)
is a complete report produced with this procedure.

## What 4D expects

| Item | Content |
| --- | --- |
| Title | The wrong behaviour and its condition, in one line: *what* goes wrong *when*. Not "bug in SQL". |
| Summary | Two to four sentences: the call, the condition, what happens instead, and whether it is silent. |
| Environment | Platform and OS version **with build**; architecture (and native or Rosetta on Apple silicon); 4D product, version **and build number**; standalone, server or remote; interpreted or compiled; GUI or headless. |
| Description | The data, the relevant structure (fields, index types, relations), and why the result is wrong, citing the documentation. |
| Steps to reproduce | Numbered, starting from the attached project; both the GUI way (run a method) and the headless command. |
| Expected result | What the documentation or the controls say should happen. |
| Actual result | Exact values or error codes; a table when several variants are involved. |
| Notes | Observations that narrow the cause: what does and does not trigger it, entry points that agree, versions that agree. |
| Workaround | Only a verified one. |
| Not tested | Platforms, versions, modes and variants that were not run. |
| Attachment | The ready-to-test reproduction project (zip). |

## Environment

Capture it; do not type it from memory.

* **4D version and build** from 4D itself:
  `Application version($build; *)` returns the long version string (for
  example `F0012102`) and fills `$build` with the build number. The template
  prints both as the first line of its output, so a run on 4D's side records
  its own build too.
* **Mode** from 4D: `Application type`, `Is compiled mode`.
* **OS and architecture** from the host: `sw_vers -productVersion`,
  `sw_vers -buildVersion`, `uname -m` and `sysctl -n machdep.cpu.brand_string`
  on macOS (`sysctl -n sysctl.proc_translated` is `1` under Rosetta);
  `ver` and `%PROCESSOR_ARCHITECTURE%` on Windows. `run_repro.py` does this.
* **Never include personal data**: host, machine, network or user names,
  account names, paths under a home folder, serial numbers or licence
  details. `Get system info` returns several of those, so do not dump it.
  It also returned empty values for `osVersion` and `processor` in headless
  4D 21.2 on macOS, and iterating its keys did not return in two runs, so
  prefer the host commands above.

## Reproduction project

* **Standalone where possible.** Avoid components, plugins, external tools,
  network services and data from the original project. Recreate only the
  tables, fields, indexes and relations the cases need, in `catalog.4DCatalog`.
  If a dependency is essential to reproduce the interaction, identify and
  minimize it, obtain authorization before using or sharing it, and record
  any part that cannot be reproduced or packaged safely.
* **`Project/Sources/dependencies.json` must exist**
  (`{"version":2100,"dependencies":{}}`): without it headless 4D can stop at the
  component import dialog and never run the startup method.
* **Seeds its own data** deterministically on first run (`Repro_seed`), so a
  new empty data file is enough.
* **One entry point, `Repro`**, that runs every case and prints the version
  line, a tab-separated table `result / case / expected / actual` and
  `N wrong of M`, between `REPRO-BEGIN` and `REPRO-END` on standard output.
  It also writes the table to `repro-results.tsv` next to the project folder.
  From the GUI, running `Repro` shows the result without quitting; headless,
  `--user-param=quit` makes it quit.
* **Each case is one statement** returning a value, so the actual result is
  printed even when the case is wrong. Catch errors per case (`Try/Catch`) and
  print them as the actual value; one error must not hide the other cases.
* **Use full 4D, not tool4d, when the case needs it**: tool4d has no SQL
  commands, no Label editor and no windows (see `4dcli`, "Choosing the Right
  Engine"). Run with `--headless` unless the bug needs a window.

## Isolating the trigger

The first explanation is often wrong. A report that names the wrong
condition sends 4D to the wrong code. Before writing:

* **Vary one property at a time** and keep everything else equal: the same
  values in fields that differ only by index type, by relation, by type, by
  being the primary key.
* **Give every suspected cause a control without it.** If the suspect is "a
  relation field", test a relation field *without* an index and an indexed
  field *without* a relation. A control that differs in two ways proves
  nothing.
* **Compare relevant entry points where available and authorized**:
  ORDA `query()`, classic `QUERY`, `QUERY BY FORMULA`, `QUERY BY SQL`,
  `SQL EXECUTE`, the SQL server, REST. Use isolated test resources and do
  not enable or contact services without authorization. Agreement between
  entry points is evidence consistent with shared behavior; disagreement
  narrows it. Record entry points not tested.
* **Check the inverse operation** (`NOT IN` for `IN`, `#` for `=`, descending
  for ascending): a mirror-image wrong result is a strong clue.
* **Run authorized available 4D builds**, LTS and feature release; list
  unavailable or untested builds.
* **Report the narrowest condition the matrix supports**, with the table that
  supports it.

## Wording

* "Looks like a bug" or "appears to", until 4D confirms it.
* State observations, not guesses about 4D's internals. Label a hypothesis
  as one, or leave it out.
* A possible wider impact (for example "may also affect ORDA") goes under
  **Not tested** as a question unless a case in the matrix tests it.
* A workaround is listed only if a case in the matrix verifies it.

## Packaging

`run_repro.py` copies the project into a private temporary directory and runs
each build on a fresh copy. It requires a **new output directory outside the
project** and never overwrites an existing output directory. It packages the
unmodified copied project without known data, logs, Git metadata and
`userPreferences.*`, plus `environment.md`, one `results-run-<number>.tsv`
per successful run and the optional report:

```sh
SKILLSET=".agents"
OUTPUT="$PWD/Repro-output"
python3 "$SKILLSET/skills/4dbugreport/scripts/run_repro.py" \
  --project Repro/Project/Repro.4DProject \
  --out "$OUTPUT" \
  --app "/Applications/4D 21.2/4D.app/Contents/MacOS/4D" \
  --app "/Applications/4D 21 R5/4D.app/Contents/MacOS/4D" \
  --report BUG-REPORT.md
```

Without `--app` it runs every 4D found under `/Applications/4D*` (macOS) or
`%ProgramFiles%\4D\*` (Windows); specify `--app` unless every discovered build
is authorized. The default output directory is a new sibling named
`<project>-repro-output`. A timeout may indicate a dialog, hang or missing
`QUIT 4D`; the runner reports failures and saves available diagnostics
locally, outside the zip. It rejects symlinks in copied project content and
requires the template's stdout markers, `4D` version line, tab-separated
header and case rows, and consistent nonzero case counts. Case values must
not contain newlines. A completed run can report wrong cases; it does not
validate the case logic.

Excluding known files is **not sanitization**: project source, report,
environment and results may still contain personal or confidential data.
Inspect every packaged file and all result content before sharing; do not
include secrets or personal data. Preserve any irreplaceable results in a
verified independent location outside disposable worktrees.

## Checklist

* [ ] Isolation attempts and any required components, plugins or services recorded
* [ ] Minimal project with `dependencies.json`, seeded data, one `Repro`, and any essential dependencies documented
* [ ] Every suspected cause has a control; the trigger is the narrowest supported condition
* [ ] Relevant entry points and authorized available builds run; omissions recorded
* [ ] Environment captured: OS version and build, architecture, 4D version and build, mode
* [ ] No personal data in the report, results or zip
* [ ] All template sections filled; "not tested" listed
* [ ] Report and zip handed to the user, not filed by the agent
