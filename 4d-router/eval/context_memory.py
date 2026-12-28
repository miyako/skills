#!/usr/bin/env python3
"""GPU memory and speed of each model at several context lengths. No coding tasks.

    context_memory.py                                  # every model at 16K, 32K and 64K
    context_memory.py --models qwen3-coder-30b --ctx 32768 --cache q8_0 --out coder.jsonl

Needs LLAMA_SERVER and GGUF_DIR, like the other scripts here. The filler text is this
repository's skills, so token counts move as they change. Memory is parsed from the
Metal lines of llama-server's log, and footprint/swap use macOS tools.
"""
import argparse, json, re, subprocess, sys, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "router"))
import llama


def swap():
    out = subprocess.run(["sysctl", "-n", "vm.swapusage"], capture_output=True, text=True).stdout
    return float(re.search(r"used = ([\d.]+)M", out).group(1))


def timed(ids, n):
    r = llama.request("/completion", {"prompt": ids, "n_predict": n, "cache_prompt": False,
                                      "ignore_eos": True, "temperature": 0}, timeout=1800)
    t = r["timings"]
    return {"prompt_tokens": t["prompt_n"], "prompt_tps": round(t["prompt_per_second"], 1),
            "gen_tps": round(t["predicted_per_second"], 1),
            "seconds": round((t["prompt_ms"] + t["predicted_ms"]) / 1000, 1)}


def measure(model, ctx, cache, text, logs):
    llama.CTX = ctx
    rec = {"model": model, "ctx": ctx, "cache": cache, "swap_before_mb": swap()}
    srv = llama.Server(model, logs / f"{ctx}-{cache}", ["-lv", "4", "-ctk", cache, "-ctv", cache])
    try:
        with srv:
            rec["load_seconds"] = srv.load_seconds
            ids = llama.request("/tokenize", {"content": text, "add_special": False})["tokens"]
            while len(ids) < ctx:
                ids += ids
            timed(ids[-64:], 16)                       # warm up
            rec["at_8k"] = timed(ids[:8000], 200)      # same prompt at every length
            rec["filled"] = timed(ids[:ctx - 600], 100)
    except Exception as e:
        rec["error"] = str(e)[:400]
    log = srv.log.read_text(errors="replace") if srv.log.exists() else ""
    m = re.search(r"MTL0 \([^)]*\)\s*\|\s*(\d+) = \s*(\d+) \+ \(\s*(\d+) =\s*(\d+) \+\s*(\d+) \+\s*(\d+)\)", log)
    if m:
        rec.update(zip(("device_total", "device_free", "device_self", "model_mib", "context_mib", "compute_mib"),
                       map(int, m.groups())))
    layers = re.findall(r"offloaded (\d+/\d+) layers", log)
    rec["offloaded"] = layers[-1] if layers else None
    rec["swap_after_mb"] = swap()
    return rec


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--models", nargs="+", default=list(llama.MODELS))
    ap.add_argument("--ctx", nargs="+", type=int, default=[16384, 32768, 65536])
    ap.add_argument("--cache", default="f16", help="context cache type, e.g. f16 or q8_0")
    ap.add_argument("--out", default="context.jsonl")
    a = ap.parse_args()
    text = "\n".join(p.read_text(errors="replace")
                     for p in sorted((HERE.parent.parent / "4d-skills").rglob("*.md")))
    out = Path(a.out)
    for model in a.models:
        for ctx in a.ctx:
            rec = measure(model, ctx, a.cache, text, out.resolve().parent / "context-logs")
            with out.open("a") as f:
                f.write(json.dumps(rec) + "\n")
            print(json.dumps(rec), flush=True)
            time.sleep(10)


if __name__ == "__main__":
    main()
