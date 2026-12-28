import json, sys, collections
sys.path[:0] = ["4d-router/eval", "4d-router/router"]
import e2e
tasks = json.load(open("../fresh/tasks.json"))
tasks = {t["id"]: t for t in (tasks["tasks"] if isinstance(tasks, dict) else tasks)}
with open("regraded.jsonl", "w") as out:
    for r in map(json.loads, open("ab.jsonl")):
        a = r.get("answer", "")
        # same rule for both arms: a complete reply that is bare code, without a fence
        if r["detail"] == "no code block" and r.get("finish") == "stop" and a.strip():
            v = e2e.verify(tasks[r["task"]], f"```4d\n{a}\n```")
            r.update(v, regraded=True)
        out.write(json.dumps(r) + "\n")
R = [json.loads(l) for l in open("regraded.jsonl")]
d = collections.defaultdict(list)
for r in R: d[(r["model"], r["arm"])].append(r)
for k, v in sorted(d.items()):
    print(*k, "compiled", sum(bool(r["compiled"]) for r in v), "passed", sum(bool(r["passed"]) for r in v), "regraded", sum(bool(r.get("regraded")) for r in v), "cut_off", sum(r.get("finish") == "length" for r in v))
for a in ("control", "treatment"):
    v = [r for r in R if r["arm"] == a]
    print(a, "compiled", sum(bool(r["compiled"]) for r in v), "passed", sum(bool(r["passed"]) for r in v), "unavailable", sum(r["compiled"] is None for r in v), "knowledge", round(sum(r["knowledge_tokens"] for r in v)/len(v)), "tasks passed at least once", len({r["task"] for r in v if r["passed"]}))
