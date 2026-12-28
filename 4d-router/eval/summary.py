#!/usr/bin/env python3
"""Tables for RESULTS.md from the recorded runs.   python3 4d-router/eval/summary.py"""
import collections, json, statistics as st
from pathlib import Path

from score import judge

RUNS = Path(__file__).resolve().parent / "runs"


def load(name):
    return [json.loads(l) for l in (RUNS / name).read_text().splitlines() if l.strip()]


def group(rows, *keys):
    out = collections.defaultdict(list)
    for r in rows:
        out[tuple(r[k] for k in keys)].append(r)
    return out


def e2e(name):
    print(f"\n### {name}\n\n| model | strategy | runs | compiled | passed | no code | failed status | knowledge tokens | peak | seconds |\n" + "|---" * 10 + "|")
    for (model, strategy), rs in sorted(group(load(name), "model", "strategy").items()):
        ok = [r for r in rs if "knowledge_tokens" in r]
        print(f"| {model} | {strategy} | {len(rs)} | {sum(bool(r['compiled']) for r in rs)} | {sum(bool(r['passed']) for r in rs)} | "
              f"{sum(r.get('detail') == 'no code block' for r in rs)} | {sum(r['status'] != 'ok' for r in rs)} | "
              f"{st.mean(r['knowledge_tokens'] for r in ok):.0f} | {max(r['peak_context'] for r in ok)} | {st.mean(r['seconds'] for r in ok):.1f} |")


def context():
    print("\n### context (held-out tool loop, mean tokens)\n\n| model | strategy | bare task | initial context | peak context mean | router call | processed | calls | truncated answers |\n" + "|---" * 9 + "|")
    for (model, strategy), rs in sorted(group(load("holdout.jsonl"), "model", "strategy").items()):
        ok = [r for r in rs if "peak_context" in r]
        m = lambda f: st.mean(map(f, ok))
        print(f"| {model} | {strategy} | {m(lambda r: r['base_tokens']):.0f} | {m(lambda r: r['initial_context']):.0f} | "
              f"{m(lambda r: r['peak_context']):.0f} | {m(lambda r: r['route']['prompt_tokens'] + r['route']['completion_tokens']):.0f} | "
              f"{m(lambda r: r['processed_tokens']):.0f} | {m(lambda r: len(r['calls'])):.1f} | {sum(r.get('finish') == 'length' for r in ok)} |")


def categories():
    tasks = {t["id"]: t for t in map(json.loads, (RUNS.parent / "holdout.jsonl").read_text().splitlines())}
    print("\n### held-out by prompt category (all six models)\n\n| category | runs | exact: baseline | exact: routed | knowledge tokens: baseline | routed |\n" + "|---" * 6 + "|")
    g = collections.defaultdict(list)
    for r in load("holdout.jsonl"):
        g[(tasks[r["task"]]["category"], r["strategy"])].append(
            (judge(tasks[r["task"]], r["selected"])["exact"], r["knowledge_tokens"]))
    for c in sorted({k[0] for k in g}):
        b, x = g[(c, "baseline")], g[(c, "routed")]
        print(f"| {c} | {len(x)} | {st.mean(i for i, _ in b):.0%} | {st.mean(i for i, _ in x):.0%} | "
              f"{st.mean(i for _, i in b):.0f} | {st.mean(i for _, i in x):.0f} |")


if __name__ == "__main__":
    e2e("e2e-dev.jsonl")
    e2e("e2e-holdout.jsonl")
    context()
    categories()
