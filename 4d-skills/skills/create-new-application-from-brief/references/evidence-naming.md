# Evidence Naming Convention

Use this convention so a reviewer can tell what was run and whether an image is a real runtime capture or a static form preview.

## Suggested layout

One evidence root per trial:

```text
evidence/
  final-lsp.log
  final-compile.log
  final-compile.json
  final-acceptance.log
  final-acceptance.json
  runtime-first-window.png
  runtime-<state>.png
  preview-<form>-static.png
  summary.md
```

If the evidence is too large or contains machine-specific paths, store it outside the source repository and link to it from the handoff summary. If it is committed, commit only after reviewing it for secrets and transient paths.

## Prefixes

- `runtime-` — a screenshot or capture taken from the running application. Include the default first window and each important state you inspected.
- `preview-` — a Form Editor image or other static rendering. Never rename or describe this as a runtime screenshot.
- `final-` — the last successful run for the submitted commit. Keep earlier attempts under their own names instead of overwriting them.
- `attempt-` — an earlier failed or superseded attempt. Include the date or attempt number when the same command ran more than once.

Use lowercase names with hyphens and no spaces. Keep screenshots at the real capture resolution; do not crop away the window title or state that makes the check meaningful.

## Required content

The handoff summary or README should record:

- trial ID and the exact tested commit;
- 4D version, platform and command runner;
- each gate, the command, expected result, actual result and evidence path;
- which results are runtime, which are static previews and which are not tested;
- unresolved failures and the exact next action;
- that user and 4D developer reviews remain pending unless they actually happened.

A filename and a screenshot are evidence of what was captured, not proof that the underlying scenario passed. The summary must state what was actually checked.
