#!/usr/bin/env python3
"""Split Pi's first request into its parts, counted with each model's tokenizer.

Captures the request with harness.py's dry run (first task of fresh_tasks.json), then counts
it through llama-server with and without each part. Needs what harness.py needs, plus
LLAMA_SERVER and GGUF_DIR; SKILLS_DIR and DIST_DIR work the same way. Nothing is generated.
"""
import copy, json, re, statistics, tempfile
from pathlib import Path

import harness as h

PARTS = {"native": r"<skills>.*</skills>",                      # the list of all skills
         "router": r"Guidance selected for this request:.*?(?=\n\n<model>|\n\n<cwd>|\Z)"}   # the cards


def capture():
    tasks = json.loads((h.HERE / "fresh_tasks.json").read_text())
    task = (tasks["tasks"] if isinstance(tasks, dict) else tasks)[0]
    host = h.H.Host(h.SKILLS, h.DIST, h.PACKAGE / "rules.json")
    proxy, check = h.serve(h.Proxy), h.serve(h.Checker)
    with tempfile.TemporaryDirectory() as logs:
        return {arm: h.run_one("pi", arm, "mock", task, proxy, check, host, True, Path(logs))[1][0]
                for arm in PARTS}


def count(body, cut=None, task=True):
    m = copy.deepcopy(body["messages"])
    m[0]["content"] = h.text_of(m[0]["content"])
    if cut:
        m[0]["content"], n = re.subn(cut, "", m[0]["content"], flags=re.S)
        assert n == 1, cut
    if not task:
        m[-1]["content"] = ""
    return h.llama.prompt_tokens(m, body.get("tools"))


def main():
    bodies = capture()
    rows = [json.loads(line) for line in (h.HERE / "runs/harness.jsonl").open()]
    full = (h.SKILLS / "skills/4dlang/SKILL.md").read_text()
    h.llama.CTX = 8192                                           # only the tokenizer is used
    with tempfile.TemporaryDirectory() as logs:
        for model in h.llama.MODELS:
            with h.llama.Server(model, logs):
                for arm, cut in PARTS.items():
                    b = bodies[arm]
                    total = count(b)
                    part, task = total - count(b, cut), total - count(b, task=False)
                    route = [r["route_usage"] for r in rows
                             if r["model"] == model and r["harness"] == "pi" and r["route_usage"]]
                    print(json.dumps({
                        "model": model, "arm": arm, "harness_and_tools": total - part - task, "task": task,
                        "skill_list" if arm == "native" else "cards": part, "total": total,
                        "router_call": int(statistics.median(u["prompt_tokens"] + u["completion_tokens"]
                                           for u in route) + 0.5) if arm == "router" else 0,
                        "4dlang_SKILL_md": h.llama.count_tokens(full)}), flush=True)


if __name__ == "__main__":
    main()
