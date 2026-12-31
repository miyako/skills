# 4D skills for local models

This is the **router distribution** of [miyako/skills](https://github.com/miyako/skills), for coding
models that run on your own machine with a small (32K) context. **If you use a frontier model, do not
use this: use the [`dist`](https://github.com/miyako/skills/tree/dist) branch.**

A small proxy sits between your coding tool and `llama-server`. For each request it asks the model
which skills apply, then adds a short "card" for those skills only. Your tool never has to read the
list of all skills.

Read what this can and cannot do first:
[summary](https://github.com/miyako/skills/blob/main/4d-router/SUMMARY.md).

## You need

- Python 3.10 or later (standard library only)
- [llama.cpp](https://github.com/ggml-org/llama.cpp)'s `llama-server` and a GGUF model
- a coding tool that talks to an OpenAI-compatible API

## Get it

Clone it **outside** your 4D project's `.agents` folder, so your tool does not also load every skill.

```bash
git clone -b dist-local https://github.com/miyako/skills.git ~/4d-skills-local
```

## Run it

Start the model:

```bash
llama-server -m /path/to/model.gguf -c 32768 -np 1 --jinja --host 127.0.0.1 --port 8931
```

In a second terminal, start the router proxy:

```bash
LLAMA_PORT=8931 python3 ~/4d-skills-local/4d-router/router/proxy.py --model qwen4-35b --listen 8932
```

Then point your coding tool at `http://127.0.0.1:8932/v1`, with any model name and any API key.

Remove the 4D skills from the tool's own skills folder. Otherwise it sends the whole list as well.

`--model` sets how the router asks your model to choose: `qwen4-35b`, `qwen3.6-35b`, `gemma4-26b`,
`qwen3-coder-30b`, `lfm2.5-24b` or `gpt-oss-20b`. Any other name uses default settings, which have
not been tested.

**Qwen3-Coder on a 24 GB Mac:** add `-ctk q8_0 -ctv q8_0` to `llama-server`, or it does not fit in
GPU memory at 32K. The effect on code quality has not been tested.

## Check that it works

The proxy prints `routed: ['4dlang']` (or similar) for each request, and sets the same in the
`X-4D-Skills` response header. `ROUTING FAILED` means the request went through without guidance.

## Compile after every change

Local models often write 4D code that does not compile. Give the proxy your project and a tool4d, and it
compiles after each change to a `.4dm` file and shows the model the first errors:

```bash
LLAMA_PORT=8931 python3 ~/4d-skills-local/4d-router/router/proxy.py --model qwen4-35b --listen 8932 \
  --project ~/MyApp --tool4d "/Applications/4D 21 R5/tool4d.app/Contents/MacOS/tool4d"
```

- `--project` is the folder that contains `Project`. Use the tool4d of the 4D version your project targets.
- A copy of the project is compiled. Your files are not changed and your code is not run.
- It works with tools that edit files themselves and send the result back to the model, such as Pi,
  OpenCode and Cline. Aider applies edits without telling the model; use its own `--test-cmd` instead.
- Errors that were there before the proxy started are not repeated to the model.
- The proxy prints `compiled:` after each check. `COMPILE CHECK FAILED` means the model got no report.
- The proxy also tells the model to write to files and continue until there are no errors.
- In our test, correct answers rose from 16 to 29 of 50 (five models, small tasks), using about twice the
  prompt tokens per task. See [RESULTS.md](https://github.com/miyako/skills/blob/main/4d-router/RESULTS.md#compiling-after-every-change).
- Code that compiles can still be wrong. Test it.

To try the setup without a model, list the project's current errors:

```bash
python3 ~/4d-skills-local/4d-router/router/compile_check.py ~/MyApp "/Applications/4D 21 R5/tool4d.app/Contents/MacOS/tool4d"
```

## Run a check after every change that compiles

Code can compile and still be wrong. Name one method of your project, and the proxy also runs it after each
change that compiles, and shows the model the result:

```bash
LLAMA_PORT=8931 python3 ~/4d-skills-local/4d-router/router/proxy.py --model qwen4-35b --listen 8932 \
  --project ~/MyApp --tool4d "/Applications/4D 21 R5/tool4d.app/Contents/MacOS/tool4d" --run-check check
```

**This runs your project's code with your user rights.** It is off unless you name a method. It uses a copy of
the project, a new empty data file, and no On Startup. But code that writes to a fixed path, calls a server or
starts a program does so for real. Do not name a method that leads to such code.

Write the method yourself, without parameters. It should return an empty text when all is well, and otherwise
what is wrong:

```4d
#DECLARE() : Text
var $got : Real
$got:=invoiceTotal([{price: 2; qty: 3}; {price: 5; qty: 1}])
If ($got#11)
	return "invoiceTotal: expected 11, got "+String($got)
End if
return ""
```

- Also a failure: a runtime error, a failed `ASSERT`, the result `False`, a collection that is not empty, and a
  method that does not finish in 30 seconds. A runtime error is shown with its file, line and statement.
- The method is used as it was when the proxy started. If the model changes it, that change is not used. Restart
  the proxy after you change it yourself.
- `Components`, `Plugins` and `Resources` are copied too, so large folders make each check slower.
- The proxy prints `ran:` with each result. In our test, correct repairs rose from 197
  to 223 of 260 (five models, small tasks). See
  [RESULTS.md](https://github.com/miyako/skills/blob/main/4d-router/RESULTS.md#running-a-check-after-a-change-that-compiles).

## Hints with the errors

When the compiler does not know a command, or the check stops with a runtime error, the proxy adds a line with
what to write instead, for example how to store an object in `Storage`. This is on whenever `--project` is used;
`--no-hints` turns it off. The text comes from `4dlang/references/runtime-errors.md`, so a new row there becomes a
hint in the next release. In our test, correct repairs rose from 120 to 134 of 150. A hint needs an error: code that
runs but gives a wrong result gets none. See
[RESULTS.md](https://github.com/miyako/skills/blob/main/4d-router/RESULTS.md#hints-with-the-errors).

## Good to know

- The cards name each skill's `SKILL.md` on your disk, so a tool that may read outside the project can
  open the full text.
- Ask for one thing at a time, and name the file you mean.
- Compile and test what the model writes. It is often wrong.

## Update

```bash
git -C ~/4d-skills-local pull
```
