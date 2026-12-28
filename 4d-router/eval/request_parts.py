#!/usr/bin/env python3
"""Split each harness's first request into its parts, counted with each model's tokenizer.

Captures the requests with harness.py's dry run (first task of fresh_tasks.json), then counts
them through llama-server. Needs what harness.py needs, plus LLAMA_SERVER and GGUF_DIR;
SKILLS_DIR and DIST_DIR work the same way. Nothing is generated.

The router arm installs no skills, so its request minus the cards and the task is the harness's
own share. The skill list is what the native request adds on top of that (for Aider, nothing).
"""
import copy, json, re, statistics, tempfile
from pathlib import Path

import harness as h


def capture():
    tasks = json.loads((h.HERE / "fresh_tasks.json").read_text())
    task = (tasks["tasks"] if isinstance(tasks, dict) else tasks)[0]
    host = h.H.Host(h.SKILLS, h.DIST, h.PACKAGE / "rules.json")
    proxy, check = h.serve(h.Proxy), h.serve(h.Checker)
    bodies, prompts = {}, {}
    with tempfile.TemporaryDirectory() as logs:
        for harness in h.HARNESSES:
            for arm in h.arms(harness):
                bodies[harness, arm] = h.run_one(harness, arm, "mock", task, proxy, check, host, True, Path(logs))[1][0]
    rel = h.target(Path("/ws"), task).relative_to("/ws").as_posix()
    prompt = (f"{task['prompt']}\n\nThis is a 4D project. Write the code in the file {rel}. "
              "Then run ./check.sh, which compiles the project, and fix any errors until it prints OK.")
    return bodies, prompt


def count(body, drop_cards=False):
    m = copy.deepcopy(body["messages"])
    if drop_cards:
        m[0]["content"], n = re.subn(r"\s*Guidance selected for this request:.*", "",
                                     h.text_of(m[0]["content"]), flags=re.S)
        assert n == 1
    return h.llama.prompt_tokens(m, body.get("tools"))


def main():
    bodies, prompt = capture()
    rows = [json.loads(line) for line in (h.HERE / "runs/harness.jsonl").open()]
    full = (h.SKILLS / "skills/4dlang/SKILL.md").read_text()
    h.llama.CTX = 8192                                           # only the tokenizer is used
    with tempfile.TemporaryDirectory() as logs:
        for model in h.llama.MODELS:
            with h.llama.Server(model, logs):
                task = h.llama.count_tokens(prompt)
                for harness in h.HARNESSES:
                    without, with_ = h.arms(harness)
                    native, router = bodies[harness, without], bodies[harness, with_]
                    total_n, total_r = count(native), count(router)
                    cards = total_r - count(router, drop_cards=True)
                    own = total_r - cards - task
                    mine = [r for r in rows if r["model"] == model and r["harness"] == harness]
                    route = [r["route_usage"] for r in mine if r["route_usage"]]
                    recorded = {arm: [r["first_prompt_tokens"] for r in mine
                                      if r["arm"] == arm and r["task"] == "f01"][0] for arm in (without, with_)}
                    print(json.dumps({
                        "model": model, "harness": harness, "harness_and_tools": own, "task": task,
                        "skill_list": total_n - own - task, "cards": cards,
                        "without_router": total_n, "with_router": total_r,
                        "router_call": int(statistics.median(u["prompt_tokens"] + u["completion_tokens"]
                                                             for u in route) + 0.5),
                        "recorded_without": recorded[without], "recorded_with": recorded[with_],
                        "4dlang_SKILL_md": h.llama.count_tokens(full)}), flush=True)


if __name__ == "__main__":
    main()
