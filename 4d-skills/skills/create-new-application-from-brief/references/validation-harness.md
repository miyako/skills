# Validation Harness

Use [`scripts/validation_harness.py`](../scripts/validation_harness.py) when an agent needs one ordered, recorded path through validation. It does not know 4D and does not invent commands. It runs a JSON list of commands that the agent already derived from the owning skills, writes one log per gate and a final report, and returns non-zero if any declared gate fails.

Use it for gates such as:

- LSP / syntax validation;
- form-schema validation where the project has forms;
- project compile;
- the brief's acceptance runtime test;
- a form-to-image or startup-window capture command;
- follow-up checks after a repair.

Do not use it to replace visual inspection. A command that produces a PNG can pass while the window is blank; the agent must still inspect the default first window and key states as required by the challenge prompt.

## Prepare the spec

Write a project-specific `validation.json`. The commands must come from the relevant owning skill (for example `4dcli`, `4dlsp` and `4dform`). Replace the placeholders with the real command for this project and 4D build.

```json
{
  "gates": [
    {
      "name": "lsp-syntax",
      "cmd": ["<exact LSP invocation from 4dlsp>"],
      "expect_exit": 0
    },
    {
      "name": "compile",
      "cmd": ["<exact tool4d or 4D compile invocation>"],
      "expect_exit": 0,
      "expect_stdout": "<expected success marker>",
      "timeout": 1200
    },
    {
      "name": "acceptance",
      "cmd": ["<exact runtime acceptance invocation>"],
      "expect_exit": 0,
      "expect_stdout": "<expected acceptance marker>"
    }
  ]
}
```

Each gate supports:

- `name`: readable gate name, used in the log filename;
- `cmd`: a command string or an argv array;
- `expect_exit`: expected integer exit code, default `0`;
- `expect_stdout`: optional regular expression searched in the combined stdout and stderr;
- `timeout`: optional timeout in seconds, default `1800`;
- `cwd`: optional working directory, default the current directory.

Do not put passwords, tokens or other secret values in the spec or in a command argument. The report and logs preserve the command and output. Keep credentials outside these files.

## Run it

```sh
SKILLSET=".agents"
python3 "$SKILLSET/skills/create-new-application-from-brief/scripts/validation_harness.py" \
  --spec validation.json \
  --out validation
```

Run from the consumer repository root and set `SKILLSET` to the actual
skillset root.

By default the harness stops at the first failed gate. Use `--keep-going` when a complete failure report is more useful. A gate passes only when its exit code matches and its required output pattern is present.

The output directory must be new: the harness refuses an existing directory
and checks the complete specification before running a gate. Results are
written to `validation/validation-report.json`, with one `<gate>.log` per
gate. Use a fresh output directory for each rerun, and preserve earlier
attempts. A command string runs through a shell: use only reviewed, trusted
specifications. A per-command timeout is not a process-tree cleanup or a
substitute for the trial's external deadline controller.

## What the result means

`all_declared_gates_passed: true` means only that the declared commands ran successfully. It does not prove:

- that every mandatory gate was declared;
- that the acceptance criteria cover the brief;
- that a startup window actually rendered;
- that screenshots are truthful or correctly labelled;
- that the final tested commit is the one being reported.

Combine the report with the challenge's own evidence and handoff checks. Do not report a missing gate as passed or skip a command by tightening its expected result.
