#!/usr/bin/env python3
"""Bug-repair tasks: existing 4D code that compiles and gives a wrong result or a runtime error.

    TOOL4D=... python3 repair.py            check that every bug fails and every reference fix passes
    TOOL4D=a:b:c python3 repair.py          the same, shared between different tool4d builds

A task in repair_tasks.json has `files` (with the bug), `fix` (the corrected file), `check` (a method the
model may see and run: empty text when right, otherwise expected and actual values) and `checks` (hidden
expressions with other values, used to grade). `prompt` states the symptom only, never the place.
The tasks were frozen (repair_tasks.sha256) before the debugger skill was changed; do not edit them.
"""
import concurrent.futures, hashlib, json, os, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "router")]
import compile_check, e2e

TASKS = HERE / os.environ.get("TASKS", "repair_tasks.json")   # hint_tasks.json has the same format


def load():
    data = TASKS.read_bytes()
    if hashlib.sha256(data).hexdigest() != TASKS.with_suffix(".sha256").read_text().split()[0]:
        raise SystemExit(f"{TASKS.name} differs from the frozen version")
    return json.loads(data)


def workspace(root, task, files=None, name="Repair"):
    """The project as the model gets it: the task's files and the visible check.

    tool4d keeps a cache per project name, so projects used at the same time need different names."""
    sources = Path(root) / "Project/Sources"
    for folder in ("Methods", "Classes"):
        (sources / folder).mkdir(parents=True, exist_ok=True)
    (sources.parent / f"{name}.4DProject").write_text('{"compatibilityVersion":2100}')
    for path, text in {**task["files"], **(files or {}), "Methods/check.4dm": task["check"]}.items():
        (sources / path).write_text(text, encoding="utf-8")
    return sources.parent / f"{name}.4DProject"


def grade(task, files, tool4d, name="Repair"):
    """{'compiled', 'visible', 'passed', 'detail'} for the task's project with `files` replaced."""
    with tempfile.TemporaryDirectory() as tmp:
        project = workspace(Path(tmp).resolve(), task, files, name)
        errors = compile_check.compile_copy(project, tool4d)
        if errors:
            return {"compiled": False, "visible": None, "passed": False, "detail": errors[:4]}
        methods = project.parent / "Sources/Methods"
        for helper, text in task.get("helpers", {}).items():
            (methods / f"{helper}.4dm").write_text(text, encoding="utf-8")
        out = {}
        for part, body in (("visible", ["$fail.push(check())", '$fail:=$fail.filter(Formula($1.value#""))']),
                           ("hidden", [line for expr, label in task["checks"]
                                       for line in (f"If (Not({expr}))", f'\t$fail.push("{label}")', "End if")])):
            result = project.parent.parent / f"{part}.json"
            (methods / "onError.4dm").write_text(
                f'File("/PACKAGE/{part}.json").setText(JSON Stringify(["runtime error "+String(Error)+" in "+Error method+'
                '" line "+String(Error line)]))\nQUIT 4D\nABORT\n')
            (methods / "runTest.4dm").write_text("\n".join(
                ["var $fail : Collection:=[]", 'ON ERR CALL("onError")', *body,
                 f'File("/PACKAGE/{part}.json").setText(JSON Stringify($fail))', "QUIT 4D", ""]), encoding="utf-8")
            for _ in range(2):   # tool4d sometimes exits at startup without doing anything
                e2e.TOOL4D = tool4d
                problem = e2e.tool4d(project, "runTest")
                if result.exists() or problem:
                    break
            out[part] = json.loads(result.read_text(encoding="utf-8")) if result.exists() else [problem or "no result"]
        return {"compiled": True, "visible": not out["visible"], "passed": not out["hidden"], "detail": out}


def main():
    tasks, builds = load(), os.environ.get("TOOL4D", e2e.TOOL4D).split(":")
    with concurrent.futures.ProcessPoolExecutor(len(builds)) as pool:
        rows = sorted(r for part in pool.map(_share, [(n, builds) for n in range(len(builds))]) for r in part)
    bad = 0
    for tid, name, g in rows:
        right = g["compiled"] and g["visible"] == g["passed"] == (name == "fix")
        bad += not right
        print("ok " if right else "BAD", tid, name, json.dumps(g["detail"], ensure_ascii=False)[:230])
    print(f"{len(tasks)} tasks, {bad} problem(s)")
    return 1 if bad else 0


def _share(job):
    n, builds = job   # one worker per build: two copies of the same build must not run at once
    return [(t["id"], name, grade(t, files, builds[n], f"Repair{n}"))
            for t in load()[n::len(builds)] for name, files in (("bug", {}), ("fix", t["fix"]))]


if __name__ == "__main__":
    sys.exit(main())
