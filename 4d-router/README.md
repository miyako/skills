# 4D small-model router

Makes the skills in [`4d-skills/`](../4d-skills) usable by local coding models with a 32K context.
The canonical skills stay authoritative: everything here is either routing code or output generated
from them. Measured results are in [RESULTS.md](RESULTS.md).

To use it, see [INSTALL.md](INSTALL.md). For what was learned, see [SUMMARY.md](SUMMARY.md).

## How it works

1. **Route (host side, separate context).** For each request the host asks the local model to pick at
   most three skills from a one-line index, with output constrained by a JSON schema. Skills that an
   open file's suffix identifies are added. The model cannot skip this step.
   For an explicitly attendee-facing demo, technote skills are excluded unless the request or file
   paths also identify a technote repository; the proxy cannot inspect repository context on its own.
   If the picked skills mean writing 4D code, the `4dlang` card is added too, as a fourth card if needed
   (`companion` in `rules.json`). It is never added when nothing was picked.
2. **Inject.** The compact cards of the picked skills are appended to the system message.
3. **Retrieve.** The model may call `read_section` for bounded, paginated canonical sections of the
   picked skills. If nothing was picked, it gets no guidance and no tools.
4. **Compile (optional).** With `--project` and `--tool4d`, the proxy compiles a copy of the project after
   each change to a `.4dm` file and appends the first errors to that tool's result
   ([`router/compile_check.py`](router/compile_check.py)). Only the newest report stays in the context.
5. **Run a check (optional).** With `--run-check METHOD` as well, the proxy also runs that method of the copy once it
   compiles, and appends whether it passed ([`router/run_check.py`](router/run_check.py)). This executes the
   project's code; see [INSTALL.md](INSTALL.md#run-a-check-after-every-change-that-compiles).

## What costs tokens

| Item | Working context | Separate routing call |
|---|---|---|
| Skill index and router prompt | no | yes, every user message (prefix is cacheable) |
| Cards of picked skills | yes | no |
| `read_section` schema and results | yes | no |
| Skills that were not picked, generator, manifest | no | no |

The routing call is not free: it takes time and processed tokens. RESULTS.md reports both.

## Install

Needs Python 3.10+ (standard library only) and `llama-server` with `--jinja`.

```bash
python3 4d-router/generate.py
```

Start the model, then put the proxy in front of it:

```bash
llama-server -m <model.gguf> -c 32768 -np 1 --jinja --host 127.0.0.1 --port 8931
```

```bash
LLAMA_PORT=8931 python3 4d-router/router/proxy.py --model gpt-oss-20b --listen 8932
```

Point any OpenAI-compatible client at `http://127.0.0.1:8932/v1`. `--model` takes the keys in
[`router/llama.py`](router/llama.py).

- The proxy sets the `X-4D-Skills` response header to what it injected.
- The proxy adds cards only. It does not add `read_section` or run tool calls, because the client
  owns the tool loop; each card names the skill's `SKILL.md` on disk instead.
- The proxy does not see open files, so file-suffix signals come only from paths named in the message.
- If routing fails, the request is forwarded unchanged and the failure is printed to stderr.

Without the proxy, a host can call the CLI and inject its output itself. Running the CLI does nothing
unless your host actually calls it.

```bash
python3 4d-router/router/cli.py route "Make the buttons readable in dark mode" --files Project/Sources/styleSheets.css
```

```bash
python3 4d-router/router/cli.py section 4dform workflow
```

`route` without `--model` uses file and keyword rules only. That is much less accurate (see RESULTS.md).

## Generation and maintenance

`generate.py` writes `dist/` (not committed): `cards/`, `index.json` and `manifest.json`, which records
the source commit, generator and rules hashes, and every source and output hash.

| When this changes | What happens | Who has to look |
|---|---|---|
| Canonical skill text | Card and index regenerate | Read the card diff. CI flags changed sources whose card did not change |
| A section named in `rules.json` `include` is renamed | `--check` fails | Update `rules.json` |
| A skill is added or removed | `--check` fails until `rules.json` matches | Write its one-line hint and signals |
| Hints or rules | Routing behaviour changes | Rerun the evaluation |

Cards are extracted mechanically. A clean diff does not prove a card still says everything that matters.

CI ([`router.yml`](../.github/workflows/router.yml)) runs the tests, checks reproducibility and
coverage, and uploads the package as a workflow artifact. On `main`,
[`publish-dist.yml`](../.github/workflows/publish-dist.yml) also publishes it as the `dist-local`
branch. Neither runs a model or needs an API key.

## Reproducing the evaluation

```bash
export LLAMA_SERVER=/path/to/llama-server GGUF_DIR=/path/to/GGUF
```

```bash
python3 4d-router/eval/route_eval.py --set holdout --out 4d-router/eval/runs/route-holdout.jsonl
```

```bash
python3 4d-router/eval/run.py --set holdout --out 4d-router/eval/runs/holdout.jsonl
```

```bash
python3 4d-router/eval/score.py 4d-router/eval/runs/holdout.jsonl --set holdout
```

```bash
python3 4d-router/eval/e2e.py --split holdout --out 4d-router/eval/runs/e2e-holdout.jsonl
```

`harness.py` runs the same comparison inside Aider, Cline, OpenCode, Pi and Qwen Code (macOS only).
The top of the file says how to install them; `harness_summary.py` prints its tables.

On a 24 GB Apple M5 Pro, Qwen3-Coder does not fit in GPU memory at 32K with llama-server's default
context cache. Add `-ctk q8_0 -ctv q8_0` (effect on code quality untested; see `RESULTS.md`).
`context_memory.py` measures memory and speed by context length.

`repair_tasks.json` holds 26 frozen tasks that repair existing code; `repair_summary.py` prints their tables.
`hint_tasks.json` holds 30 more, for errors that depend on 4D knowledge.
`repair.py` checks that each bug fails and each reference fix passes. Set `TASKS=hint_tasks.json`
for the second file.

`e2e.py` compiles and runs the generated code with `tool4d`. The harness starts its own server, refuses
to run if the port is already serving, and stops the server afterwards.
