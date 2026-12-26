#!/usr/bin/env python3
"""Score runs: route accuracy (relevant in, irrelevant out) and measured tokens."""
import argparse, json, statistics as st, sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent


def judge(task, selected):
    req, acc, sel = set(task["required"]), set(task["acceptable"]), set(selected)
    irrelevant = sel - req - acc
    recall = len(sel & req) / len(req) if req else 1.0
    precision = (len(sel) - len(irrelevant)) / len(sel) if sel else (0.0 if req else 1.0)
    f1 = 2 * precision * recall / (precision + recall) if precision + recall else 0.0
    return {"recall": recall, "precision": precision, "f1": f1, "irrelevant": len(irrelevant),
            "exact": recall == 1 and not irrelevant, "bad": not req}


def aggregate(rows, tasks, keys=("model", "strategy")):
    groups = defaultdict(list)
    for r in rows:
        groups[tuple(r[k] for k in keys)].append(r)
    out = []
    for key, rs in sorted(groups.items()):
        j = [(r, judge(tasks[r["task"]], r["selected"])) for r in rs]
        good, bad = [x for x in j if not x[1]["bad"]], [x for x in j if x[1]["bad"]]
        mean = lambda xs: round(st.mean(xs), 3) if xs else None
        out.append({**dict(zip(keys, key)), "runs": len(rs),
                    "exact": mean([x[1]["exact"] for x in j]),
                    "recall": mean([x[1]["recall"] for x in good]),
                    "precision": mean([x[1]["precision"] for x in good]),
                    "f1": mean([x[1]["f1"] for x in good]),
                    "irrelevant_per_prompt": mean([x[1]["irrelevant"] for x in j]),
                    "bad_clean": mean([not x[1]["irrelevant"] for x in bad]),
                    "knowledge_tokens": mean([r.get("knowledge_tokens", 0) for r in rs]),
                    "knowledge_good": mean([x[0].get("knowledge_tokens", 0) for x in good]),
                    "knowledge_bad": mean([x[0].get("knowledge_tokens", 0) for x in bad]),
                    "peak_max": max(r.get("peak_context", 0) for r in rs),
                    "processed_tokens": mean([r.get("processed_tokens", 0) for r in rs]),
                    "seconds": mean([r.get("seconds", 0) for r in rs]),
                    "failures": sum(r["status"] != "ok" for r in rs)})
    return out


def table(rows):
    if not rows:
        return "(no rows)"
    cols = list(rows[0])
    return "\n".join(["| " + " | ".join(cols) + " |", "|" + "---|" * len(cols)] +
                     ["| " + " | ".join(str(r[c]) for c in cols) + " |" for r in rows])


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("runs", nargs="+")
    ap.add_argument("--set", default="dev")
    ap.add_argument("--by", nargs="+", default=["model", "strategy"])
    ap.add_argument("--errors", action="store_true", help="list imperfect runs")
    a = ap.parse_args()
    tasks = {t["id"]: t for t in map(json.loads, (HERE / f"{a.set}.jsonl").read_text().splitlines())}
    rows = [json.loads(x) for f in a.runs for x in open(f)]
    if a.errors:
        for r in rows:
            j = judge(tasks[r["task"]], r["selected"])
            if not j["exact"] or r["status"] != "ok":
                print(r["model"][:8], r["strategy"], r["task"], r["selected"], "need", tasks[r["task"]]["required"],
                      r.get("route", {}).get("method"), "" if r["status"] == "ok" else r["status"][:80])
        return
    print(table(aggregate(rows, tasks, tuple(a.by))))


if __name__ == "__main__":
    sys.exit(main())
