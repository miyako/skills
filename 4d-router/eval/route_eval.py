#!/usr/bin/env python3
"""Routing only (no tool loop): score router variants on a prompt set for each model.

    python3 4d-router/eval/route_eval.py --set dev --models gpt-oss-20b --out eval/runs/route-dev.jsonl
Variants are derived from one classifier call per prompt plus the deterministic router.
"""
import argparse, json, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "router"), str(HERE)]
import llama
from host import Host, SHORT_CIRCUIT, scope_attendee_demo
from score import judge


def variants(det, picked, model, task, task_files):
    """det = deterministic result, picked = classifier result."""
    files = [s for s in det["skills"] if any(w.startswith("file ") for w in det["why"][s])]
    others = [s for s in det["scores"] if s not in files]
    union = list(dict.fromkeys(picked + files))[:3]
    selections = {"routed": det["skills"] if det["confident"] and model in SHORT_CIRCUIT else (union if picked else files),
                  "det": det["skills"], "llm": picked, "hybrid": det["skills"] if det["confident"] else picked,
                  "union": union if picked else files,
                  "gate": files if files and not others else (union if picked else files)}
    return {name: scope_attendee_demo(skills, task, task_files) for name, skills in selections.items()}


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--set", default="dev")
    ap.add_argument("--models", nargs="+", default=list(llama.MODELS))
    ap.add_argument("--seeds", nargs="+", type=int, default=[1])
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    tasks = [json.loads(l) for l in (HERE / f"{a.set}.jsonl").read_text().splitlines() if l.strip()]
    h = Host()
    out = Path(a.out)
    done = {(r["model"], r["seed"], r["task"]) for r in map(json.loads, out.read_text().splitlines())} if out.exists() else set()
    with open(out, "a") as f:
        for model in a.models:
            if all((model, seed, t["id"]) in done for seed in a.seeds for t in tasks):
                continue
            with llama.Server(model, HERE / "runs"):
                for seed in a.seeds:
                    for t in tasks:
                        if (model, seed, t["id"]) in done:
                            continue
                        text, files = t.get("prompt", t.get("task")), t.get("files", [])
                        picked, usage, err = h.classify(model, text, files, seed)
                        det = h.router.route(text, files)
                        f.write(json.dumps({"model": model, "seed": seed, "task": t["id"], "det": det, "llm": picked,
                                            "usage": usage, "error": err}) + "\n")
                        f.flush()
    rows = [json.loads(l) for l in open(a.out)]
    by = {t["id"]: t for t in tasks}
    print("| model | variant | exact | recall | precision | irrelevant/prompt | bad_clean | router_tokens | errors |\n" + "|---" * 9 + "|")
    for model in dict.fromkeys(r["model"] for r in rows):
        rs = [r for r in rows if r["model"] == model]
        for v in ("routed", "det", "llm", "hybrid", "union", "gate"):
            js = [judge(by[r["task"]], variants(r["det"], r["llm"], model,
                                                by[r["task"]].get("prompt", by[r["task"]].get("task")),
                                                by[r["task"]].get("files", []))[v]) for r in rs]
            good, bad = [j for j in js if not j["bad"]], [j for j in js if j["bad"]]
            m = lambda xs, k: sum(x[k] for x in xs) / max(1, len(xs))
            cost = 0 if v == "det" else sum(
                r["usage"]["prompt_tokens"] + r["usage"]["completion_tokens"] for r in rs
                if not (r["det"]["confident"] and (v == "hybrid" or (v == "routed" and model in SHORT_CIRCUIT)))) / len(rs)
            print(f"| {model} | {v} | {m(js,'exact'):.3f} | {m(good,'recall'):.3f} | {m(good,'precision'):.3f} | "
                  f"{m(js,'irrelevant'):.3f} | {m(bad,'exact'):.3f} | {cost:.0f} | {sum(bool(r['error']) for r in rs)} |")


if __name__ == "__main__":
    main()
