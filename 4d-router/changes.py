#!/usr/bin/env python3
"""Compare canonical sources with a previous manifest and say what needs a human.

    python3 4d-router/changes.py --base-manifest old/manifest.json --dist 4d-router/dist
A source diff cannot prove that a card is still complete: every changed source is listed,
and changes that did not alter the card are flagged for review.
"""
import argparse, json, sys
from pathlib import Path


def report(old, new):
    lines = []
    changed = sorted(p for p in set(old["sources"]) | set(new["sources"]) if old["sources"].get(p) != new["sources"].get(p))
    for path in changed:
        skill = path.split("/")[1]
        card = f"cards/{skill}.md"
        state = ("added" if path not in old["sources"] else "removed" if path not in new["sources"] else "changed")
        if old["outputs"].get(card) != new["outputs"].get(card):
            note = "card regenerated; read the card diff"
        else:
            note = "REVIEW: card unchanged, check whether the card or rules.json should reflect this"
        lines.append(f"- `{path}` {state}: {note}")
    if old.get("generator_sha256") != new.get("generator_sha256"):
        lines.append("- generator changed: all cards were rebuilt")
    if old.get("rules_sha256") != new.get("rules_sha256"):
        lines.append("- REVIEW: rules.json changed: rerun the routing evaluation")
    return "\n".join(lines) or "- no change to cards, sources or routing rules"


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--base-manifest", required=True)
    ap.add_argument("--dist", required=True)
    a = ap.parse_args()
    old = json.loads(Path(a.base_manifest).read_text())
    new = json.loads((Path(a.dist) / "manifest.json").read_text())
    print(report(old, new))


if __name__ == "__main__":
    sys.exit(main())
