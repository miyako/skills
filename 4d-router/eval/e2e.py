#!/usr/bin/env python3
"""Generate code with each strategy, then compile and execute it with tool4d."""
import argparse, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "router")]
import host as H, llama
from e2e_tasks import TASKS, HELPERS

TOOL4D = os.environ.get("TOOL4D", "/Applications/tool4d/tool4d/21R5B/100227/tool4d.app/Contents/MacOS/tool4d")
CODE = re.compile(r"```[\w.-]*[ \t]*\n(.*?)```", re.S)
ASK = "\n\nReply with the complete source of that one file in a single code block."


def tool4d(project, method):
    try:
        subprocess.run([TOOL4D, "--project", str(project), f"--startup-method={method}", "--dataless", "--skip-onstartup"],
                       capture_output=True, timeout=90)
        return None
    except subprocess.TimeoutExpired:
        return "tool4d timeout"


def verify(task, answer):
    blocks = CODE.findall(answer)
    if not blocks:
        return {"compiled": False, "passed": False, "detail": "no code block"}
    code = max(blocks, key=len)
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        methods, classes = root / "Project/Sources/Methods", root / "Project/Sources/Classes"
        methods.mkdir(parents=True)
        classes.mkdir()
        project = root / "Project/E2E.4DProject"
        project.write_text('{"compatibilityVersion":2100}')
        (classes if task["kind"] == "class" else methods).joinpath(task["name"] + ".4dm").write_text(code)
        for name, src in HELPERS.items():
            if any(name + "(" in c for c, _ in task["checks"]):
                (methods / f"{name}.4dm").write_text(src)
        (methods / "compileTest.4dm").write_text(
            'MESSAGES OFF\nvar $r : Object:=Compile project({targets: ["arm64_macOS_lib"]})\n'
            'File("/PACKAGE/compile.json").setText(JSON Stringify($r))\nQUIT 4D\n')
        problem = tool4d(project, "compileTest")
        report = root / "compile.json"
        if problem or not report.exists():
            return {"compiled": None, "passed": None, "detail": problem or "no compile report"}
        errors = [e["message"] for e in json.loads(report.read_text()).get("errors", []) if e.get("isError")]
        if errors:
            return {"compiled": False, "passed": False, "detail": errors[:4]}
        body = ['ON ERR CALL("onError")', "var $fail : Collection:=[]"]
        for expr, label in task["checks"]:
            body += [f"If(Not({expr}))", f'\t$fail.push("{label}")', "End if"]
        body += ['File("/PACKAGE/result.json").setText(JSON Stringify($fail))', "QUIT 4D", ""]
        (methods / "runTest.4dm").write_text("\n".join(body))
        (methods / "onError.4dm").write_text(
            'File("/PACKAGE/result.json").setText(JSON Stringify(["runtime error "+String(Error)]))\nABORT\nQUIT 4D\n')
        problem = tool4d(project, "runTest")
        result = root / "result.json"
        if not result.exists():
            return {"compiled": True, "passed": False, "detail": problem or "no result (runtime abort)"}
        fails = json.loads(result.read_text())
        return {"compiled": True, "passed": not fails, "detail": fails}


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--split", default="dev")
    ap.add_argument("--models", nargs="+", default=list(llama.MODELS))
    ap.add_argument("--strategies", nargs="+", default=["baseline", "cards", "det", "hybrid", "routed"])
    ap.add_argument("--seeds", nargs="+", type=int, default=[1])
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    out = Path(a.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    done = set()
    if out.exists():
        done = {(r["model"], r["strategy"], r["task"], r["seed"]) for r in map(json.loads, out.open())}
    host = H.Host()
    for model in a.models:
        todo = [(s, t, seed) for seed in a.seeds for s in a.strategies for t in TASKS
                if t["split"] == a.split and (model, s, t["id"], seed) not in done]
        if not todo:
            continue
        print(f"== {model}: {len(todo)}", flush=True)
        with llama.Server(model, out.parent), out.open("a") as fh:
            for strategy, task, seed in todo:
                try:
                    rec = H.run(host, strategy, model, task["prompt"] + ASK, task["files"], seed, max_tokens=2500)
                    rec.update(verify(task, rec["answer"]))
                except Exception as e:
                    rec = {"status": f"harness_error: {e}"[:300], "selected": [], "compiled": None, "passed": None}
                rec.update(model=model, strategy=strategy, task=task["id"], seed=seed)
                fh.write(json.dumps(rec, ensure_ascii=False) + "\n")
                fh.flush()


if __name__ == "__main__":
    main()
