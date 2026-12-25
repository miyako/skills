#!/usr/bin/env python3
"""Expand the human-authored routing scenarios into individual cases."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / ".github" / "tests" / "routing-cases.json"

COMPOSED = [
    {"prompt": "Create a 4D form with an object method and validate its code.",
     "expected_primary": "4dform", "supporting": ["4dlang", "4dlsp"],
     "must_not_load": ["technote-release"]},
    {"prompt": "Design a catalog and implement its entity queries with ORDA.",
     "expected_primary": "4dcatalog", "supporting": ["4dorda"],
     "must_not_load": ["technote-release"]},
    {"prompt": "Diagnose this compiler message and check the corrected method.",
     "expected_primary": "4dcompile-errors", "supporting": ["4dlang", "4dlsp"],
     "must_not_load": ["technote-release"]},
    {"prompt": "In a technote localization repository review figures and replace screenshot text.",
     "expected_primary": "technote-review-figures",
     "supporting": ["technote-localise-screenshots"], "must_not_load": ["4dplugin"]},
]


def cases():
    groups = json.loads(SOURCE.read_text(encoding="utf-8"))
    result = []
    for group in groups:
        owner = group["skill"]
        unrelated = "technote-release" if owner == "4dplugin" else "4dplugin"
        for prompt in group["positive"]:
            result.append({"prompt": prompt, "expected_primary": owner,
                           "supporting": [], "must_not_load": [unrelated],
                           "kind": "positive", "coverage_for": owner})
        prompt, primary = group["negative"]
        result.append({"prompt": prompt, "expected_primary": primary,
                       "supporting": [], "must_not_load": [owner],
                       "kind": "negative", "coverage_for": owner})
    return result + COMPOSED


if __name__ == "__main__":
    print(json.dumps(cases(), indent=2, ensure_ascii=False))
