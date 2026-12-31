#!/usr/bin/env python3
"""Run 4D coding tasks through real coding harnesses against local models.

Arms: "native" (the harness with the skills installed in its own skill folder; Aider has
no skill support, so its arm is "bare") and "router" (no skills installed; a proxy adds the
routed cards to the system message). Every model request goes through that proxy, which
counts tokens with the model's own template. In both, the prompt tells the model to run
./check.sh, which compiles the project. Two more arms (--arms) leave that out: "router-nocheck"
has no compiler at all, as for a user without a check script, and in "router-auto" the proxy
compiles after each change and adds the errors to the tool result (router/compile_check.py).
"router-hints" is "router-run" with advice added to the errors (router/hints.py).
"router-run" also runs the project's `check` method once it compiles (router/run_check.py). It is for the
bug-repair tasks: --tasks repair_tasks.json, whose prompts state the symptom and never the file.
The harness runs under sandbox-exec: network
to localhost only, no reads of the user's home folder, writes only inside the run folder.

    harness.py --mock      # dry run, no model needed
    harness.py             # the real run; resumable

The harnesses are not part of this repository. HARNESS_HOME (default
~/.cache/4d-harness-eval) must hold them, and receives the run logs:

    npm install --prefix "$HARNESS_HOME/npm" opencode-ai@1.19.6 \
        @earendil-works/pi-coding-agent@1.12.0 cline@3.0.77 @qwen-code/qwen-code@0.32.0
    uv venv "$HARNESS_HOME/aider"
    VIRTUAL_ENV="$HARNESS_HOME/aider" uv pip install aider-chat==0.86.2

SKILLS_DIR and DIST_DIR choose the skills and their generated cards. The recorded run
used the 4d-skills of commit ea8d303:

    git archive ea8d303 4d-skills | tar -x -C DIR
    python3 generate.py --root DIR/4d-skills --out DIR/dist
    SKILLS_DIR=DIR/4d-skills DIST_DIR=DIR/dist python3 eval/harness.py

sandbox-exec makes this macOS only.
"""
import argparse, json, os, re, shutil, signal, subprocess, sys, tempfile, threading, time
import urllib.error, urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HERE = Path(__file__).resolve().parent
PACKAGE = HERE.parent
ROOT = Path(os.environ.get("HARNESS_HOME") or "~/.cache/4d-harness-eval").expanduser().resolve()
SKILLS = Path(os.environ.get("SKILLS_DIR") or PACKAGE.parent / "4d-skills").resolve()
DIST = Path(os.environ.get("DIST_DIR") or PACKAGE / "dist").resolve()
sys.path[:0] = [str(HERE), str(PACKAGE / "router")]
import compile_check as auto, run_check, hints, host as H, llama, guidance, e2e, repair
from e2e_tasks import HELPERS

TIMEOUT = int(os.environ.get("RUN_TIMEOUT", "600"))
MAX_REQUESTS = 20
MAX_OUTPUT = 4096
HARNESSES = ("aider", "pi", "opencode", "qwen", "cline")
NPM = ROOT / "npm/node_modules/.bin"
STATE = {}          # the single run in progress
LOCK = threading.Lock()


def arms(harness):
    return ("bare" if harness == "aider" else "native", "router")


def target(ws, task):
    return ws / "Project/Sources" / ("Classes" if task["kind"] == "class" else "Methods") / f"{task['name']}.4dm"


# ---------------------------------------------------------------- compile check

def compile_check(ws):
    """Compile (never execute) a copy of the workspace sources; return 'OK' or error lines."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        if (ws / "Project").is_dir():
            shutil.copytree(ws / "Project", root / "Project", symlinks=False)
        methods = root / "Project/Sources/Methods"
        methods.mkdir(parents=True, exist_ok=True)
        (methods / "compileTest.4dm").write_text(
            'MESSAGES OFF\nvar $r : Object:=Compile project({targets: ["arm64_macOS_lib"]})\n'
            'File("/PACKAGE/compile.json").setText(JSON Stringify($r))\nQUIT 4D\n')
        problem = e2e.tool4d(root / "Project/E2E.4DProject", "compileTest")
        report = root / "compile.json"
        if problem or not report.exists():
            return f"checker unavailable: {problem or 'no report'}"
        out = []
        for e in json.loads(report.read_text()).get("errors", []):
            if e.get("isError"):
                code = e.get("code") or {}
                where = code.get("methodName") or code.get("path") or code.get("type") or "?"
                out.append(f"{where} line {e.get('lineInFile', e.get('line', '?'))}: {e['message']}")
        return "\n".join(out[:8]) or "OK"


class Checker(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        STATE["checks"] += 1
        result = compile_check(STATE["ws"])
        STATE["last_check"] = result
        data = (result + "\n").encode()
        self.send_response(200)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)


# ---------------------------------------------------------------- model proxy

def text_of(c):
    return "\n".join(p.get("text", "") for p in c if isinstance(p, dict)) if isinstance(c, list) else (c or "")


def cards_block():
    """Route the task once, as the shipped proxy does; point 'read more' at real files."""
    if STATE.get("block") is None:
        h, model = STATE["host"], STATE["model"]
        if STATE["mock"]:
            picked = ["4dlang"]
        else:
            got = guidance.select(h, model, STATE["task"]["prompt"])
            picked, STATE["route_usage"] = got["skills"], got["route"]
        STATE["selected"] = picked
        for s in picked:   # only the routed skills are readable, as in the routed recipe
            shutil.copytree(SKILLS / "skills" / s, STATE["ws"] / "4d-skills" / s, dirs_exist_ok=True)
        cards = [re.sub(r'More: read_section\("([^"]+)", id\)\. Sections:',
                        r"More: read the file 4d-skills/\1/SKILL.md. Sections:", h.lib.card(s)) for s in picked]
        STATE["block"] = "Guidance selected for this request:\n\n" + "\n".join(cards) if picked else ""
    return STATE["block"]


class Proxy(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def reply(self, code, data, ctype="application/json"):
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        if self.path.rstrip("/").endswith("/models"):
            return self.reply(200, json.dumps({"object": "list", "data": [
                {"id": "local", "object": "model", "owned_by": "local", "context_length": llama.CTX}]}).encode())
        self.reply(404, b'{"error":"not found"}')

    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("Content-Length") or 0))
        if not self.path.endswith("/chat/completions"):
            STATE["other_paths"].add(self.path)
            return self.reply(404, b'{"error":"not found"}')
        with LOCK:
            try:
                self.chat(json.loads(raw))
            except (BrokenPipeError, ConnectionResetError):
                pass
            except Exception as e:
                STATE["errors"].append(f"proxy: {e!r}"[:300])
                try:
                    self.reply(500, json.dumps({"error": {"message": str(e)[:300]}}).encode())
                except Exception:
                    pass

    def chat(self, body):
        STATE["requests"] += 1
        if STATE["requests"] > MAX_REQUESTS:
            STATE["errors"].append("request limit")
            return self.reply(400, b'{"error":{"message":"request limit for this run reached"}}')
        messages = body.get("messages") or []
        note_loaded(messages)
        if STATE["arm"].startswith("router"):
            block = cards_block()
            if block:
                if messages and messages[0].get("role") in ("system", "developer"):
                    messages[0] = {**messages[0], "content": text_of(messages[0].get("content")) + "\n\n" + block}
                else:
                    messages.insert(0, {"role": "system", "content": block})
        if STATE["watcher"]:
            if STATE["first_edit"] is None:   # which files did the first change touch?
                now, start = STATE["watcher"].snapshot(), STATE["watcher"].start
                STATE["first_edit"] = sorted(f for f in {*now, *start} if now.get(f) != start.get(f)) or None
            try:
                body = STATE["watcher"].apply({**body, "messages": messages})
                messages = body["messages"]
                note = STATE["watcher"].note
                if note and note[1] not in STATE["reports"][-1:]:
                    STATE["reports"].append(note[1])
            except auto.CheckFailed as e:
                STATE["errors"].append(f"compile check: {e}"[:200])
        body["model"] = "local"
        for k in ("max_tokens", "max_completion_tokens"):
            if body.get(k):
                body[k] = min(body[k], MAX_OUTPUT)
        if not body.get("max_tokens") and not body.get("max_completion_tokens"):
            body["max_tokens"] = MAX_OUTPUT
        if STATE.get("dump") is not None:
            STATE["dump"].append(body)
        if STATE["mock"]:
            return self.mock(body)
        stream = bool(body.get("stream"))
        if stream:
            body["stream_options"] = {"include_usage": True}
        body["cache_prompt"] = True
        try:
            size = llama.prompt_tokens(messages, body.get("tools"))
        except Exception as e:
            size = None
            STATE["errors"].append(f"count: {e}"[:200])
        STATE["prompt_sizes"].append(size)
        req = urllib.request.Request(llama.url("/v1/chat/completions"), data=json.dumps(body).encode(),
                                     headers={"Content-Type": "application/json"})
        try:
            resp = urllib.request.urlopen(req, timeout=TIMEOUT)
        except urllib.error.HTTPError as e:
            data = e.read()
            STATE["errors"].append(f"server {e.code}: {data.decode('utf-8', 'replace')[:250]}")
            return self.reply(e.code, data)
        if not stream:
            data = resp.read()
            usage(json.loads(data))
            return self.reply(200, data)
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.end_headers()
        for line in resp:
            if line.startswith(b"data: {"):
                usage(json.loads(line[6:]))
            self.wfile.write(line)
            self.wfile.flush()

    # -- dry run: exercise each harness's file writing without a model
    def mock(self, body):
        task, tools = STATE["task"], {t["function"]["name"]: t["function"] for t in body.get("tools") or []}
        path, code = str(target(STATE["ws"], task)), "#DECLARE() : Integer\nreturn 1\n"
        turns = sum(1 for m in body["messages"] if m.get("role") == "tool")
        done = turns > 0
        msg = {"role": "assistant", "content": "Done."}
        name = next((n for n in ("write", "write_file", "write_to_file", "editor") if n in tools), None)
        if name and not done:
            props = tools[name]["parameters"].get("properties", {})
            args = {}
            for p in props:
                if p in ("path", "filePath", "file_path", "absolute_path"):
                    args[p] = path
                elif p in ("content", "file_text", "new_text"):
                    args[p] = code
                elif p == "command":
                    args[p] = "create"
            msg = {"role": "assistant", "content": None, "tool_calls": [{"index": 0, "id": "call_1",
                   "type": "function", "function": {"name": name, "arguments": json.dumps(args)}}]}
        shell = next((n for n in ("bash", "run_shell_command", "run_commands") if n in tools), None)
        end = "submit_and_exit" if "submit_and_exit" in tools else None
        call = None
        if done and turns == 1 and shell:
            props = tools[shell]["parameters"].get("properties", {})
            call = (shell, {p: (["./check.sh"] if props[p].get("type") == "array" else "./check.sh")
                            for p in props if p in ("command", "commands")}
                    | ({"description": "compile"} if "description" in props else {}))
        elif done and end:
            call = (end, {p: (True if d.get("type") == "boolean" else "done")
                          for p, d in tools[end]["parameters"].get("properties", {}).items()})
        if call:
            msg = {"role": "assistant", "content": None, "tool_calls": [{"index": 0, "id": f"call_{turns + 1}",
                   "type": "function", "function": {"name": call[0], "arguments": json.dumps(call[1])}}]}
        elif not tools:
            msg["content"] = f"{path.split(str(STATE['ws']) + '/')[1]}\n```\n{code}```\n"
        finish = "tool_calls" if msg.get("tool_calls") else "stop"
        use = {"prompt_tokens": len(json.dumps(body)) // 4, "completion_tokens": 10, "total_tokens": 0}
        base = {"id": "mock", "created": 0, "model": "local"}
        STATE["prompt_sizes"].append(use["prompt_tokens"])
        if not body.get("stream"):
            return self.reply(200, json.dumps({**base, "object": "chat.completion", "usage": use, "choices": [
                {"index": 0, "message": msg, "finish_reason": finish}]}).encode())
        chunks = [{"choices": [{"index": 0, "delta": msg, "finish_reason": None}]},
                  {"choices": [{"index": 0, "delta": {}, "finish_reason": finish}]},
                  {"choices": [], "usage": use}]
        data = "".join(f"data: {json.dumps({**base, 'object': 'chat.completion.chunk', **c})}\n\n" for c in chunks)
        self.reply(200, (data + "data: [DONE]\n\n").encode(), "text/event-stream")


def note_loaded(messages):
    """Skills the model itself opened: a skill tool call, or any call naming a file under skills/<name>/."""
    for m in messages:
        for c in m.get("tool_calls") or []:
            f = c.get("function") or {}
            args = str(f.get("arguments") or "")
            found = re.findall(r"skills/([\w-]+)/", args)
            if f.get("name") in ("skill", "skills", "use_skill"):
                found += [n for n in STATE["host"].names if re.search(rf"(?<![\w-]){n}(?![\w-])", args)]
            STATE["loaded"].update(n for n in found if n in STATE["host"].names)


def usage(obj):
    u = obj.get("usage") or {}
    STATE["prompt_total"] += u.get("prompt_tokens", 0)
    STATE["completion_total"] += u.get("completion_tokens", 0)
    for c in obj.get("choices") or []:
        calls = (c.get("delta") or c.get("message") or {}).get("tool_calls") or []
        STATE["tool_calls"] += sum(1 for t in calls if (t.get("function") or {}).get("name"))


def serve(handler):
    srv = ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv.server_address[1]


# ---------------------------------------------------------------- harness setup

def put(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(data if isinstance(data, str) else json.dumps(data, indent=1))


def command(harness, arm, ws, home, base, task, prompt):
    """(argv, extra environment) and the config files each harness reads."""
    rel = target(ws, task).relative_to(ws).as_posix()
    native = arm == "native"
    skills = SKILLS / "skills"

    def install(at):
        if native:
            shutil.copytree(skills, at)

    if harness == "aider":
        argv = [str(ROOT / "aider/bin/aider"), "--model", "openai/local", "--openai-api-base", base,
                "--openai-api-key", "none", "--yes-always", "--no-git", "--no-show-model-warnings",
                "--no-check-update", "--analytics-disable", "--no-show-release-notes", "--map-tokens", "0",
                "--no-suggest-shell-commands", "--no-detect-urls", "--test-cmd", str(ws / "check.sh"), "--auto-test",
                "--message", prompt, rel]
        return argv, {}
    if harness == "pi":
        agent = home / ".pi/agent"
        put(agent / "models.json", {"providers": {"local": {"baseUrl": base, "api": "openai-completions",
            "apiKey": "none", "models": [{"id": "local", "contextWindow": llama.CTX, "maxTokens": MAX_OUTPUT}]}}})
        install(agent / "skills")
        return [str(NPM / "pi"), "-p", "--provider", "local", "--model", "local", "--no-session",
                "--approve", "--", prompt], {"PI_OFFLINE": "1"}
    if harness == "opencode":
        conf = home / ".config/opencode"
        put(conf / "opencode.json", {
            "autoupdate": False, "share": "disabled", "model": "local/local", "small_model": "local/local",
            "permission": "allow",
            "provider": {"local": {"npm": "@ai-sdk/openai-compatible", "options": {"baseURL": base, "apiKey": "none"},
                                   "models": {"local": {"tool_call": True, "limit": {
                                       "context": llama.CTX, "output": MAX_OUTPUT}}}}}})
        install(conf / "skills")
        return [str(NPM / "opencode"), "run", "--auto", "--model", "local/local", "--title", "t", prompt], {
            "OPENCODE_DISABLE_AUTOUPDATE": "1", "OPENCODE_DISABLE_MODELS_FETCH": "1",
            "OPENCODE_DISABLE_LSP_DOWNLOAD": "1", "OPENCODE_DISABLE_DEFAULT_PLUGINS": "1"}
    if harness == "qwen":
        put(home / ".qwen/settings.json", {
            "privacy": {"usageStatisticsEnabled": False}, "telemetry": {"enabled": False},
            "security": {"auth": {"selectedType": "openai"}},
            "general": {"disableAutoUpdate": True, "disableUpdateNag": True},
            "model": {"name": "local"}})
        install(home / ".qwen/skills")
        return [str(NPM / "qwen"), "--approval-mode", "yolo", "--auth-type", "openai", "--openai-base-url", base,
                "--openai-api-key", "none", "--model", "local", "-p", prompt], {
            "OPENAI_API_KEY": "none", "OPENAI_BASE_URL": base, "OPENAI_MODEL": "local"}
    if harness == "cline":
        install(home / ".cline/skills")
        data = home / ".cline/data"
        env = {"CLINE_TELEMETRY_DISABLED": "1", "CLINE_TRUST_WORKSPACE": "1", "CLINE_NO_AUTO_UPDATE": "1"}
        auth = [str(NPM / "cline"), "auth", "openai-compatible", "-k", "none", "-m", "local", "-b", base,
                "--data-dir", str(data)]
        return [str(NPM / "cline"), "--data-dir", str(data), "-c", str(ws), "-P", "openai-compatible",
                "-m", "local", "--auto-approve", "true", "-t", str(TIMEOUT - 20), prompt], {**env, "_SETUP": auth}
    raise ValueError(harness)


def sandbox_profile(run):
    home = Path.home()
    return f"""(version 1)
(allow default)
(deny network*)
(allow network-bind network-inbound (local ip "localhost:*"))
(allow network-outbound (remote ip "localhost:*"))
(allow network* (remote unix-socket))
(allow network* (local unix-socket))
(deny file-read* (subpath "{home}"))
(allow file-read-metadata (subpath "{home}"))
(allow file-read* (subpath "{ROOT}") (subpath "{home}/.local/share/uv/python"))
(deny file-write*)
(allow file-write* (subpath "{run}") (subpath "/dev"))
"""


def launch(argv, env, ws, profile, log, timeout):
    p = subprocess.Popen(["/usr/bin/sandbox-exec", "-f", str(profile), *argv], cwd=ws, env=env,
                         stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    try:
        return p.wait(timeout), False
    except subprocess.TimeoutExpired:
        return None, True
    finally:
        try:
            os.killpg(p.pid, signal.SIGKILL)   # also ends anything the harness left behind
        except ProcessLookupError:
            pass


def run_one(harness, arm, model, task, proxy_port, check_port, host, mock, logs):
    run = Path(tempfile.mkdtemp(prefix="h4d-")).resolve()
    ws, home = run / "ws", run / "home"
    for d in (ws / "Project/Sources/Methods", ws / "Project/Sources/Classes", home, run / "tmp"):
        d.mkdir(parents=True)
    fixing = "bug_file" in task
    if fixing:
        repair.workspace(ws, task, name="E2E")
    (ws / "Project/E2E.4DProject").write_text('{"compatibilityVersion":2100}')
    for name, src in HELPERS.items():
        if any(name + "(" in c for c, _ in task["checks"]):
            (ws / f"Project/Sources/Methods/{name}.4dm").write_text(src)
    self_check = arm in ("bare", "native", "router")
    check = ws / "check.sh"
    check.write_text("#!/bin/sh\n# Compiles the 4D project. Prints OK, or the errors and exits 1.\n"
                     f"out=$(curl -s --max-time 120 http://127.0.0.1:{check_port}/check)\n"
                     'echo "$out"\n[ "$out" = "OK" ]\n')
    check.chmod(0o755)
    if not self_check:
        check.unlink()
    rel = target(ws, task).relative_to(ws).as_posix()
    prompt = (f"{task['prompt']}\n\nThis is a 4D project. Write the code in the file {rel}."
              + " Then run ./check.sh, which compiles the project, and fix any errors until it prints OK." * self_check)
    if fixing:
        prompt = f"{task['prompt']}\n\nThis is a 4D project. Its source files are in Project/Sources."
    watcher = None
    if arm in ("router-auto", "router-run", "router-hints"):
        advice = hints.load(DIST) if arm == "router-hints" else None
        runner = run_check.Runner(auto.find_project(ws), e2e.TOOL4D, "check", hints=advice) if arm != "router-auto" else None
        watcher = auto.Watcher(ws, e2e.TOOL4D, runner=runner, hints=advice)
    STATE.clear()
    STATE.update(ws=ws, task=task, arm=arm, model=model, host=host, mock=mock, checks=0, last_check=None,
                 requests=0, errors=[], other_paths=set(), prompt_sizes=[], prompt_total=0, completion_total=0,
                 tool_calls=0, loaded=set(), block=None, selected=[], route_usage=None, dump=[] if mock else None,
                 watcher=watcher, first_edit=None, reports=[])
    base = f"http://127.0.0.1:{proxy_port}/v1"
    argv, extra = command(harness, arm, ws, home, base, task, prompt)
    setup = extra.pop("_SETUP", None)
    env = {"PATH": "/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin", "HOME": str(home), "TMPDIR": str(run / "tmp"),
           "XDG_CONFIG_HOME": str(home / ".config"), "XDG_DATA_HOME": str(home / ".local/share"),
           "XDG_CACHE_HOME": str(home / ".cache"), "XDG_STATE_HOME": str(home / ".local/state"),
           "NO_PROXY": "127.0.0.1,localhost", "TERM": "dumb", "LANG": "en_US.UTF-8", **extra}
    profile = run / "sandbox.sb"
    profile.write_text(sandbox_profile(run))
    logfile = logs / f"{harness}-{arm}-{model}-{task['id']}.log"
    started = time.time()
    with open(logfile, "w") as log:
        if setup:
            launch(setup, env, ws, profile, log, 60)
        code, timed_out = launch(argv, env, ws, profile, log, TIMEOUT)
    seconds = round(time.time() - started, 1)
    out = target(ws, task)
    text = out.read_text(errors="replace") if out.is_file() else ""
    if mock:
        result = {"compiled": None, "passed": None, "detail": "mock"}
    elif fixing:
        sources = ws / "Project/Sources"
        files = {p.relative_to(sources).as_posix(): p.read_text(errors="replace") for d in ("Methods", "Classes")
                 for p in (sources / d).glob("*.4dm") if p.stem != "check"}
        changed = sorted(f for f in files if files[f] != task["files"].get(f))
        try:
            result = repair.grade(task, files, e2e.TOOL4D)
        except auto.CheckFailed as e:
            result = {"compiled": None, "visible": None, "passed": None, "detail": str(e)}
        first = STATE["first_edit"] or [f"Sources/{f}" for f in changed]
        result.update(changed=changed, first_edit=first, first_edit_right=first == [f"Sources/{task['bug_file']}"],
                      last_report=(watcher.note or ("", None))[1] if watcher else None, reports=STATE["reports"])
    elif text.strip():
        result = e2e.verify(task, f"```4d\n{text}\n```")
    else:
        result = {"compiled": False, "passed": False, "detail": "file not written"}
    rec = {"harness": harness, "arm": arm, "model": model, "task": task["id"], "seconds": seconds,
           "exit": code, "timed_out": timed_out, "wrote_file": bool(text.strip()), **result,
           "requests": STATE["requests"], "tool_calls": STATE["tool_calls"], "checks": STATE["checks"],
           "auto_checks": STATE["watcher"].runs if STATE["watcher"] else 0,
           "selected": STATE["selected"], "loaded": sorted(STATE["loaded"]), "route_usage": STATE["route_usage"],
           "first_prompt_tokens": next((s for s in STATE["prompt_sizes"] if s), None),
           "peak_prompt_tokens": max([s for s in STATE["prompt_sizes"] if s], default=None),
           "prompt_total": STATE["prompt_total"], "completion_total": STATE["completion_total"],
           "errors": STATE["errors"][:5], "other_paths": sorted(STATE["other_paths"]), "code": text[:4000]}
    dump = STATE["dump"]
    shutil.rmtree(run, ignore_errors=True)
    return rec, dump, logfile


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--mock", action="store_true")
    ap.add_argument("--out", default=str(ROOT / "runs/harness.jsonl"))
    ap.add_argument("--models", nargs="+", default=list(llama.MODELS))
    ap.add_argument("--harnesses", nargs="+", default=list(HARNESSES))
    ap.add_argument("--block", type=int, default=4, help="tasks per model load")
    ap.add_argument("--tasks", default=str(HERE / "fresh_tasks.json"))
    ap.add_argument("--arms", nargs="+", help="run these arms instead of the harness's two")
    a = ap.parse_args()
    arms_of = (lambda h: a.arms) if a.arms else arms
    tasks = json.loads(Path(a.tasks).read_text())
    tasks = tasks["tasks"] if isinstance(tasks, dict) else tasks
    for t in tasks:
        if "bug_file" in t:
            folder, file = t["bug_file"].split("/")
            t.update(kind="class" if folder == "Classes" else "method", name=file[:-4])
    out = Path(a.out)
    logs = out.parent / ("mock-logs" if a.mock else "logs")
    logs.mkdir(parents=True, exist_ok=True)
    proxy_port, check_port = serve(Proxy), serve(Checker)
    host = H.Host(SKILLS, DIST, PACKAGE / "rules.json")
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))

    if a.mock:
        for h in a.harnesses:
            for arm in arms_of(h):
                rec, dump, log = run_one(h, arm, "mock", tasks[0], proxy_port, check_port, host, True, logs)
                first = dump[0] if dump else {}
                blob = json.dumps(first)
                print(json.dumps({k: rec[k] for k in ("harness", "arm", "exit", "timed_out", "wrote_file",
                                                      "requests", "checks", "auto_checks", "first_prompt_tokens", "errors")}))
                print("   last check:", STATE["last_check"], "| auto:", rec["auto_checks"],
                      (STATE["watcher"].note or ("", None))[1] if STATE["watcher"] else "")
                print("   tools:", [t["function"]["name"] for t in first.get("tools") or []])
                print("   skill names in first request:", sum(f"{n}" in blob for n in host.names),
                      "| cards injected:", "Guidance selected for this request" in blob, "| log:", log)
        return

    done = set()
    if out.exists():
        done = {(r["harness"], r["arm"], r["model"], r["task"]) for r in map(json.loads, out.open())}
    for start in range(0, len(tasks), a.block):
        for model in a.models:
            todo = [(h, arm, t) for t in tasks[start:start + a.block] for h in a.harnesses for arm in arms_of(h)
                    if (h, arm, model, t["id"]) not in done]
            if not todo:
                continue
            print(f"== {model}: tasks {start + 1}+, {len(todo)} runs", flush=True)
            try:
                extra = ("-ctk", "q8_0", "-ctv", "q8_0") if model == "qwen3-coder-30b" and a.arms else ()  # fits 32K
                with llama.Server(model, out.parent, extra):
                    for h, arm, t in todo:
                        rec, _, _ = run_one(h, arm, model, t, proxy_port, check_port, host, False, logs)
                        with out.open("a") as f:
                            f.write(json.dumps(rec) + "\n")
                        print(f"{model} {h:8} {arm:6} {t['id']} compiled={rec['compiled']} passed={rec['passed']} "
                              f"req={rec['requests']} {rec['seconds']}s", flush=True)
            except RuntimeError as e:
                print(f"!! {model}: {e}", flush=True)
    print("DONE", flush=True)


if __name__ == "__main__":
    main()
