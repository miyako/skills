#!/usr/bin/env python3
"""repair_summary.py RUNS.jsonl ...: compare the two setups in the files on the bug-repair tasks.

Each file is one repetition. Pairs are the same model, task and repetition."""
import json, sys
from math import comb
from statistics import median

rows = [{**json.loads(line), "rep": n} for n, path in enumerate(sys.argv[1:], 1) for line in open(path)]
A, B = [arm for arm in ("router-auto", "router-run", "router-hints") if any(r["arm"] == arm for r in rows)]


def sign_test(x, y):
    n = x + y
    return min(1.0, 2 * sum(comb(n, k) for k in range(min(x, y) + 1)) / 2 ** n) if n else 1.0


def outcome(r):
    if r["passed"]:
        return "passed"
    if r["passed"] is None:
        return "not graded"
    if not r["changed"]:
        return "nothing changed"
    if not r["compiled"]:
        return "does not compile"
    return "runtime error" if "runtime error" in json.dumps(r["detail"]) else "wrong result"


def line(name, s):
    ok, total = sum(bool(r["passed"]) for r in s), sum(r["prompt_total"] for r in s)
    med = lambda f: round(median(r[f] for r in s))
    print(f"| {name} | {ok}/{len(s)} | {sum(bool(r['first_edit_right']) for r in s)} | {med('requests')} | {med('prompt_total')} | "
          f"{total // ok if ok else '-'} | {med('completion_total')} | {med('seconds')} | "
          f"{sum('request limit' in str(r['errors']) for r in s)} | {sum(r['timed_out'] for r in s)} |")


print("| setup | passed | first edit in the right file | requests | prompt tokens | per pass | written tokens | seconds | request limit | timed out |")
print("|" + "---|" * 10)
for arm in (A, B):
    line(arm, [r for r in rows if r["arm"] == arm])
for model in dict.fromkeys(r["model"] for r in rows):
    for arm in (A, B):
        line(f"{model} {arm}", [r for r in rows if r["arm"] == arm and r["model"] == model])
print("\noutcomes")
for arm in (A, B):
    got = [outcome(r) for r in rows if r["arm"] == arm]
    print(arm, {k: got.count(k) for k in dict.fromkeys(sorted(got))})
pairs = {}
for r in rows:
    pairs.setdefault((r["rep"], r["model"], r["task"]), {})[r["arm"]] = r
pairs = {k: p for k, p in pairs.items() if len(p) == 2}
gain = [k for k, p in pairs.items() if p[B]["passed"] and not p[A]["passed"]]
loss = [k for k, p in pairs.items() if p[A]["passed"] and not p[B]["passed"]]
print(f"\n{len(pairs)} pairs; {B} gained {len(gain)}, lost {len(loss)}, exact sign test p = {sign_test(len(gain), len(loss)):.3f}")
print("gained", [" ".join(map(str, k)) for k in gain], "\nlost", [" ".join(map(str, k)) for k in loss])
fewer = sum(p[B]["prompt_total"] < p[A]["prompt_total"] for p in pairs.values())
more = sum(p[B]["prompt_total"] > p[A]["prompt_total"] for p in pairs.values())
print(f"prompt tokens: {B} fewer in {fewer}, more in {more}, p = {sign_test(fewer, more):.3f}")
seen = [r for r in rows if r["arm"] == B and "Failed" in (r["last_report"] or "")]
print(f"{B}: last report was a failed check in {len(seen)} runs")
print(f"tasks failed ({A}/{B}):", {t: (sum(not r["passed"] for r in rows if r["task"] == t and r["arm"] == A),
      sum(not r["passed"] for r in rows if r["task"] == t and r["arm"] == B)) for t in sorted({r["task"] for r in rows})})
