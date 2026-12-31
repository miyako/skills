#!/usr/bin/env python3
"""OpenAI-compatible pass-through that injects routed guidance in front of llama-server.

    llama-server ... --port 8931
    LLAMA_PORT=8931 python3 4d-router/router/proxy.py --model gpt-oss-20b --listen 8932
Point the coding client at http://127.0.0.1:8932/v1. Routing is decided here, per user
message; the model cannot skip it. Guidance is appended to the system message.

With --project and --tool4d, the proxy also compiles a copy of the 4D project after each change to
a .4dm file and appends the first errors to the tool result (see compile_check.py). With --run-check
METHOD it also runs that method of the copy when it compiles, and appends the result (see run_check.py).
"""
import argparse, json, re, sys, urllib.request, urllib.error
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import compile_check, run_check, hints, host as H, llama, guidance

MAX_CARDS = 3


def text_of(content):
    if isinstance(content, list):
        return "\n".join(p.get("text", "") for p in content if isinstance(p, dict))
    return content or ""


def card(h, name):
    """A card ends by naming read_section; a client behind the proxy lacks it, so name the file."""
    path = (h.root / "skills" / name / "SKILL.md").resolve()
    return re.sub(r'More: read_section\("[^"]+", id\)\. Sections:', lambda _: f"More: read the file {path}. Sections:",
                  h.lib.card(name))


def inject(h, model, body, cache):
    """Route every user message (cached, so earlier turns cost nothing), newest first."""
    messages = list(body.get("messages") or [])
    picked = []
    for m in reversed([m for m in messages if m.get("role") == "user"]):
        text = text_of(m.get("content"))
        if text not in cache:
            cache[text] = guidance.select(h, model, text)["skills"]
        picked += [s for s in cache[text] if s not in picked]
    picked = picked[:MAX_CARDS]
    if picked:
        block = "Guidance selected for this request:\n\n" + "\n".join(card(h, s) for s in picked)
        if messages and messages[0].get("role") in ("system", "developer"):
            messages[0] = {**messages[0], "content": text_of(messages[0].get("content")) + "\n\n" + block}
        else:
            messages.insert(0, {"role": "system", "content": block})
    return {**body, "messages": messages}, picked


class Handler(BaseHTTPRequestHandler):
    def forward(self, data):
        req = urllib.request.Request(llama.url(self.path), data=data, headers={"Content-Type": "application/json"})
        try:
            resp = urllib.request.urlopen(req, timeout=900)
        except urllib.error.HTTPError as e:
            resp = e
        self.send_response(resp.status if hasattr(resp, "status") else resp.code)
        self.send_header("Content-Type", resp.headers.get("Content-Type", "application/json"))
        if self.picked is not None:
            self.send_header("X-4D-Skills", ",".join(self.picked))
        self.end_headers()
        while chunk := resp.read1(65536):
            self.wfile.write(chunk)
            self.wfile.flush()

    def checked(self, body):
        watcher = self.server.watcher
        if not watcher:
            return body
        runs = watcher.runs
        try:
            body = watcher.apply(body)
        except Exception as e:  # never block the request because the check failed; say so
            print(f"COMPILE CHECK FAILED, nothing added: {e}", file=sys.stderr, flush=True)
        if watcher.runs != runs:
            lines = (watcher.note or ("", "no report"))[1].splitlines()
            print("compiled:", lines[0], file=sys.stderr, flush=True)
            for line in lines:
                if line.startswith("[Check "):
                    print("ran:", line, file=sys.stderr, flush=True)
            if watcher.runner and watcher.runner.problem:
                print(f"RUN CHECK FAILED TO RUN: {watcher.runner.problem}", file=sys.stderr, flush=True)
        return body

    def do_GET(self):
        self.picked = None
        self.forward(None)

    def do_POST(self):
        self.picked = None
        data = self.rfile.read(int(self.headers.get("Content-Length") or 0))
        if self.path.endswith("/chat/completions"):
            try:
                body, self.picked = inject(self.server.host, self.server.model, json.loads(data), self.server.cache)
                data = json.dumps(self.checked(body)).encode()
                print("routed:", self.picked or "none", file=sys.stderr, flush=True)
            except Exception as e:  # never block the request because routing failed; say so
                print(f"ROUTING FAILED, forwarding unchanged: {e}", file=sys.stderr, flush=True)
        self.forward(data)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--model", required=True,
                    help=f"sets how routing is asked: one of {', '.join(llama.MODELS)}; another name uses defaults")
    ap.add_argument("--listen", type=int, default=8932)
    ap.add_argument("--root", default=str(HERE.parent.parent / "4d-skills"))
    ap.add_argument("--dist", default=str(HERE.parent / "dist"))
    ap.add_argument("--project", help="folder of the 4D project to compile after each change (needs --tool4d)")
    ap.add_argument("--tool4d", help="the tool4d executable of the 4D version the project uses")
    ap.add_argument("--run-check", metavar="METHOD",
                    help="also RUN this project method on a copy after each change that compiles (needs --project)")
    ap.add_argument("--no-hints", action="store_true", help="show compiler and runtime errors without the advice for them")
    a = ap.parse_args()
    if bool(a.project) != bool(a.tool4d):
        ap.error("--project and --tool4d go together")
    if a.run_check and not a.project:
        ap.error("--run-check needs --project and --tool4d")
    srv = ThreadingHTTPServer(("127.0.0.1", a.listen), Handler)
    srv.host, srv.model, srv.cache = H.Host(a.root, a.dist), a.model, {}
    srv.watcher = None
    advice = None if a.no_hints else hints.load(a.dist)
    if a.project:
        runner = a.run_check and run_check.Runner(compile_check.find_project(a.project), a.tool4d, a.run_check, hints=advice)
        try:
            srv.watcher = compile_check.Watcher(a.project, a.tool4d, runner=runner, hints=advice)
            now = runner.result()[1] if runner and not srv.watcher.before else None
        except compile_check.CheckFailed as e:
            ap.error(f"the compile check does not work: {e}")
        print(f"compiling {srv.watcher.project} after changes; {len(srv.watcher.before)} error(s) before any change",
              file=sys.stderr, flush=True)
        if runner:
            print(f"RUNNING {a.run_check} of a copy of the project after changes that compile. Now: "
                  f"{now or 'not run, the project has errors'}", file=sys.stderr, flush=True)
    print(f"proxy on 127.0.0.1:{a.listen} -> llama-server :{llama.PORT}", file=sys.stderr, flush=True)
    srv.serve_forever()


if __name__ == "__main__":
    main()
