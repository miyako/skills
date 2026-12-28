#!/usr/bin/env python3
"""route  -> print the guidance block the host should inject (deterministic unless --model given)
card / section -> bounded retrieval (what a tool call returns)."""
import argparse, json, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import host as H, guidance


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--root", default=str(HERE.parent.parent / "4d-skills"), help="skillset root (or .agents)")
    ap.add_argument("--dist", default=str(HERE.parent / "dist"))
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("route")
    r.add_argument("task")
    r.add_argument("--files", nargs="*", default=[])
    r.add_argument("--model", help="one of llama.MODELS; enables the model fallback (server must be running)")
    r.add_argument("--json", action="store_true")
    c = sub.add_parser("card")
    c.add_argument("skill")
    s = sub.add_parser("section")
    s.add_argument("skill")
    s.add_argument("section")
    s.add_argument("--page", default=1)
    a = ap.parse_args()
    h = H.Host(a.root, a.dist)
    if a.cmd == "card":
        out = h.lib.card(a.skill)
    elif a.cmd == "section":
        out = h.lib.section(a.skill, a.section, a.page)
    else:
        res = guidance.select(h, a.model, a.task, a.files, strategy="routed" if a.model else "det")
        out = json.dumps(res, ensure_ascii=False, indent=1) if a.json else res["block"]
    print(out)
    return 2 if out.startswith("ERROR") else 0


if __name__ == "__main__":
    sys.exit(main())
