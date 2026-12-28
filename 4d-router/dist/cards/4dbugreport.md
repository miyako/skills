## 4dbugreport
Prepare a bug report for 4D that 4D can act on: a title, summary, environment (platform, OS version and build, architecture, 4D version and build number), description, steps to reproduce, expected and actual results, notes, workaround and what was not tested, plus a ready-to-test standalone reproduction project.
Rules (extracted):
- Use it after the problem has been seen in a real project. Use the 4D skill for the area (`4dlang`, `4dorda`, `4dform`, `4dcli`, ...) to understand the expected behaviour first: a report must cite what 4D documents, not what was assumed.
- Capture it; do not type it from memory.
- `Project/Sources/dependencies.json` must exist** (`{"version":2100,"dependencies":{}}`): without it headless 4D can stop at the component import dialog and never run the startup method.
- Each case is one statement** returning a value, so the actual result is printed even when the case is wrong. Catch errors per case (`Try/Catch`) and print them as the actual value; one error must not hide the other cases.
More: read_section("4dbugreport", id). Sections: scope, procedure, what-4d-expects, environment, reproduction-project, isolating-the-trigger, wording, packaging, checklist. Reference files: references/example-cluster-index-in-subquery.md, references/report-template.md
