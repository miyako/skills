"""Compare two 4dlang cards on syntax_tasks.py; ORDA tasks also get the same 4dorda card in both arms.

    python3 4d-router/eval/syntax_ab.py --old DIR --new DIR --out runs/syntax-ab.jsonl --models gpt-oss-20b
DIR holds generated cards (4dlang.md, 4dorda.md). Finished rows are skipped, so a stopped run can be resumed.
"""
import argparse, json, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "router")]
import host, llama
import syntax_tasks as S

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("--old", required=True)
p.add_argument("--new", required=True)
p.add_argument("--out", required=True)
p.add_argument("--models", nargs="+", default=list(llama.MODELS))
p.add_argument("--fresh", action="store_true", help="use the second task set")
p.add_argument("--seeds", nargs="+", type=int, default=[1, 2])
o = p.parse_args()
read = lambda d, n: (Path(d) / f"{n}.md").read_text()
cards = {"old": read(o.old, "4dlang"), "new": read(o.new, "4dlang")}
orda, out = read(o.new, "4dorda"), Path(o.out)
done = {(r["model"], r["seed"], r["arm"], r["task"]) for r in map(json.loads, out.open())} if out.exists() else set()


def finish(future, rec):
    rec["ok"], rec["detail"] = future.result()
    with out.open("a") as fh:
        fh.write(json.dumps(rec, ensure_ascii=False) + "\n")


for m in o.models:
    todo = [(s, t, a) for s in o.seeds for t in (S.FRESH if o.fresh else S.TASKS) for a in cards if (m, s, a, t[0]) not in done]
    if not todo:
        continue
    extra = ("-ctk", "q8_0", "-ctv", "q8_0") if m == "qwen3-coder-30b" else ()
    with llama.Server(m, out.parent, extra), ThreadPoolExecutor(1) as ex:  # one grader: runs of one tool4d build must not overlap
        jobs = []
        for s, t, a in todo:
            text = "You are a 4D developer. Use these notes.\n\n" + cards[a] + ("\n" + orda if t[7] else "")
            user = (S.SCHEMA + "\n" if t[7] else "") + t[2] + S.ASK
            r = llama.chat([{"role": "system", "content": text}, {"role": "user", "content": user}],
                           temperature=0.2, seed=s, max_tokens=3000, **host.FAST.get(m, {}))
            ans = r["choices"][0]["message"].get("content") or ""
            jobs.append((ex.submit(S.grade, t, ans), dict(model=m, seed=s, arm=a, task=t[0], area=t[1], usage=r["usage"], answer=ans)))
            while jobs and jobs[0][0].done():
                finish(*jobs.pop(0))
        for j in jobs:
            finish(*j)
    print(m, "done", flush=True)
