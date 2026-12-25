#!/usr/bin/env python3
"""Render a Markdown skill-size summary from the generated inventory."""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def render(inventory):
    skills = sorted(inventory["skills"], key=lambda skill: skill["name"])
    references = [reference for skill in skills for reference in skill["references"]]
    lines = [
        "# Skill inventory summary",
        "",
        "Generated from [INVENTORY.json](INVENTORY.json); regenerate rather than edit.",
        "Sizes are bytes, not tokens. Reference totals exclude shared schemas and",
        "do not establish semantic completeness or ownership.",
        "",
        f"Recorded base revision: `{inventory['base_revision']}`",
        "",
        f"Skills: {len(skills)}. Skill reference files: {len(references)} "
        f"({sum(item['bytes'] for item in references):,} bytes).",
        "",
        "| Skill | Group | Entry bytes | Lines | Words | References | Reference bytes |",
        "|---|---|---:|---:|---:|---:|---:|",
    ]
    for skill in skills:
        refs = skill["references"]
        lines.append(
            f"| [{skill['name']}](../{skill['path']}) | {skill['group']} | "
            f"{skill['bytes']:,} | {skill['lines']:,} | {skill['words']:,} | "
            f"{len(refs)} | {sum(item['bytes'] for item in refs):,} |"
        )
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("inventory", type=Path, nargs="?",
                        default=ROOT / "docs" / "INVENTORY.json")
    args = parser.parse_args()
    print(render(json.loads(args.inventory.read_text(encoding="utf-8"))), end="")


if __name__ == "__main__":
    main()
