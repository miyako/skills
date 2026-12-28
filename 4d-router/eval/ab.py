"""With and without the declarations section: same router, same fresh tasks.
usage: ab.py TASKS.json ARMS_DIR OUT.jsonl"""
import json, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "router")]
import host as H, llama, e2e

tasks = json.loads(Path(sys.argv[1]).read_text())
arms = Path(sys.argv[2])
out = Path(sys.argv[3])
done = {(r["model"], r["arm"], r["task"], r["seed"]) for r in map(json.loads, out.open())} if out.exists() else set()
hosts = {a: H.Host(arms / a / "4d-skills", arms / a / "dist") for a in ("control", "treatment")}
for model in llama.MODELS:
    todo = [(seed, t, a) for seed in (1, 2, 3) for t in tasks for a in hosts if (model, a, t["id"], seed) not in done]
    if not todo:
        continue
    print(f"== {model}: {len(todo)}", flush=True)
    with llama.Server(model, out.parent), out.open("a") as fh:
        for seed, task, arm in todo:  # arms interleaved so drift affects both alike
            try:
                rec = H.run(hosts[arm], "routed", model, task["prompt"] + e2e.ASK, task["files"], seed, max_tokens=2500)
                rec.update(e2e.verify(task, rec["answer"]))
            except Exception as e:
                rec = {"status": f"harness_error: {e}"[:300], "selected": [], "compiled": None, "passed": None}
            rec.update(model=model, arm=arm, task=task["id"], seed=seed)
            fh.write(json.dumps(rec, ensure_ascii=False) + "\n")
            fh.flush()
print("DONE")
