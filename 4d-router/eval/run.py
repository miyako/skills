#!/usr/bin/env python3
"""Run routing evaluations against real llama-server instances; resumable JSONL output."""
import argparse, json, sys, traceback
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "router"))
import host as H, llama


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--set", default="dev")
    ap.add_argument("--models", nargs="+", default=list(llama.MODELS))
    ap.add_argument("--strategies", nargs="+", default=list(H.STRATEGIES))
    ap.add_argument("--seeds", nargs="+", type=int, default=[1])
    ap.add_argument("--out", required=True)
    ap.add_argument("--only", nargs="+", help="task ids")
    a = ap.parse_args()
    out = Path(a.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    tasks = [json.loads(x) for x in (HERE / f"{a.set}.jsonl").read_text().splitlines() if x.strip()]
    if a.only:
        tasks = [t for t in tasks if t["id"] in a.only]
    done = set()
    if out.exists():
        done = {(r["model"], r["strategy"], r["task"], r["seed"]) for r in map(json.loads, out.open())}
    host = H.Host()
    for model in a.models:
        todo = [(s, t, seed) for seed in a.seeds for s in a.strategies for t in tasks
                if (model, s, t["id"], seed) not in done]
        if not todo:
            continue
        print(f"== {model}: {len(todo)} runs", flush=True)
        with llama.Server(model, out.parent) as server:
            meta = {"model_file": llama.MODELS[model], "server_args": server.args[1:], "load_seconds": server.load_seconds,
                    "props": {k: llama.request("/props").get(k) for k in ("build_info", "chat_template_caps")}}
            (out.parent / f"{out.stem}.{model}.server.json").write_text(json.dumps(meta, indent=1))
            with out.open("a") as fh:
                for i, (strategy, task, seed) in enumerate(todo, 1):
                    try:
                        rec = H.run(host, strategy, model, task["prompt"], task["files"], seed)
                    except Exception as e:
                        traceback.print_exc()
                        rec = {"status": f"harness_error: {e}"[:300], "selected": []}
                    rec.update(model=model, strategy=strategy, task=task["id"], seed=seed)
                    fh.write(json.dumps(rec, ensure_ascii=False) + "\n")
                    fh.flush()
                    if i % 25 == 0:
                        print(f"   {i}/{len(todo)}", flush=True)


if __name__ == "__main__":
    main()
