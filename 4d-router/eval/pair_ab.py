"""Does pairing the 4dlang card with other skills improve answers? Real routing and tool loop, pairing off and on.

    python3 4d-router/eval/pair_ab.py --out runs/pair-ab.jsonl --models gpt-oss-20b
When the model already selected 4dlang the two prompts are identical, so the answer is counted once for both arms
("same": true). Finished rows are skipped, so a stopped run can be resumed.
"""
import argparse, json, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "router")]
import host as H, llama
import pair_tasks as P
from orda_tasks import SCHEMA, ASK

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("--out", required=True)
p.add_argument("--models", nargs="+", default=list(llama.MODELS))
p.add_argument("--seeds", nargs="+", type=int, default=[1, 2])
o = p.parse_args()
hosts = {"off": H.Host(), "on": H.Host()}
hosts["off"].router.companion = dict(hosts["off"].router.companion, skill=None)
out = Path(o.out)
done = {(r["model"], r["seed"], r["task"], r["arm"]) for r in map(json.loads, out.open())} if out.exists() else set()


def save(job):
    future, recs = job
    ok, detail = future.result()
    with out.open("a") as fh:
        for rec in recs:
            fh.write(json.dumps(dict(rec, ok=ok, detail=detail), ensure_ascii=False) + "\n")


for m in o.models:
    todo = [(s, t) for s in o.seeds for t in P.TASKS if any((m, s, t[0], a) not in done for a in hosts)]
    if not todo:
        continue
    extra = ("-ctk", "q8_0", "-ctv", "q8_0") if m == "qwen3-coder-30b" else ()
    with llama.Server(m, out.parent, extra), ThreadPoolExecutor(1) as ex:  # runs of one tool4d build must not overlap
        jobs = []
        for s, t in todo:
            prompt = (SCHEMA + "\n" if t[7] else "") + t[2] + ASK
            for a in hosts:
                r = H.run(hosts[a], "routed", m, prompt, [], s, max_tokens=3000)
                rec = dict(r, model=m, seed=s, task=t[0], area=t[1])
                same = a == "off" and ("4dlang" in r["selected"] or not r["selected"])
                recs = [dict(rec, arm=x, same=same) for x in (hosts if same else [a]) if (m, s, t[0], x) not in done]
                jobs.append((ex.submit(P.grade, t, r["answer"] or ""), recs))
                if same:
                    break
            while jobs and jobs[0][0].done():
                save(jobs.pop(0))
        for j in jobs:
            save(j)
    print(m, "done", flush=True)
