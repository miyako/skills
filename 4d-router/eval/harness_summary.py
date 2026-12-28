#!/usr/bin/env python3
"""Print the harness tables in RESULTS.md from eval/runs/harness.jsonl."""
import json
from collections import defaultdict
from pathlib import Path
from statistics import median

rows = [json.loads(line) for line in (Path(__file__).parent / "runs/harness.jsonl").open()]
passed = lambda s: sum(bool(r.get("passed")) for r in s)


def by(key):
    groups = defaultdict(list)
    for r in rows:
        groups[key(r)].append(r)
    return sorted(groups.items())


def med(s, field):
    return int(median(r[field] for r in s if r.get(field)))


print("harness arm | passed/runs | compiled | hit request limit | context overflow | timed out | "
      "first / peak / total prompt tokens (median) | prompt tokens per pass")
for (harness, arm), s in by(lambda r: (r["harness"], r["arm"])):
    total = sum(r.get("prompt_total") or 0 for r in s)
    print(f"{harness} {arm} | {passed(s)}/{len(s)} | {sum(bool(r.get('compiled')) for r in s)} | "
          f"{sum('request limit' in str(r['errors']) for r in s)} | "
          f"{sum('exceed_context' in str(r['errors']) for r in s)} | {sum(r['timed_out'] for r in s)} | "
          f"{med(s, 'first_prompt_tokens')} / {med(s, 'peak_prompt_tokens')} / {med(s, 'prompt_total')} | "
          f"{total // passed(s) if passed(s) else 'none passed'}")

print("\nmodel arm | passed/runs")
for (model, arm), s in by(lambda r: (r["model"], r["arm"])):
    print(f"{model} {arm} | {passed(s)}/{len(s)}")

print("\nskill routing, counting 4dlang as the skill every task needs")
for arm, field in (("native", "loaded"), ("router", "selected")):
    s = [r for r in rows if r["arm"] == arm]
    hit = [r for r in s if "4dlang" in r[field]]
    miss = [r for r in s if "4dlang" not in r[field]]
    print(f"{arm} ({field}): 4dlang in {len(hit)}/{len(s)} runs, {len(hit)}/{sum(len(r[field]) for r in s)} "
          f"of skills {field}; passed {passed(hit)}/{len(hit)} with it, {passed(miss)}/{len(miss)} without")

routing = [r["route_usage"] for r in rows if r.get("route_usage")]
print(f"\nrouter side call, median tokens: {median(u['prompt_tokens'] for u in routing):.0f} in, "
      f"{median(u['completion_tokens'] for u in routing):.0f} out")
