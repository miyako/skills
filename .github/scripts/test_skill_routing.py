"""Static routing-table regressions; these do not evaluate an agent's choices."""
import unittest
from pathlib import Path
from collections import Counter

import routing_fixture

ROUTER = Path(__file__).resolve().parents[2] / "4d-skills" / "AGENTS.md"

# Prompt fragment, expected owner, required supporting owners, unrelated owners.
CASES = [
    ("Create a new back-office desktop MVP", "create-new-application-from-brief", (), ("technote-release",)),
    ("`.4DCatalog` (database schema)", "4dcatalog", (), ("4dform",)),
    ("ORDA: queries", "4dorda", (), ("4dcatalog",)),
    ("Design or change form JSON", "4dform", (), ("technote-release",)),
    ("Look up a 4D command", "4dlang", ("4dlsp",), ("4dform",)),
    ("Fix a 4D compiler", "4dcompile-errors", ("4dlang", "4dlsp"), ("technote-release",)),
    ("Plan a fixerupper CLI migration", "4dconversion", ("4dtools", "4dmandatory"), ("technote-release",)),
    ("Migrate obsolete enable/disable button calls", "4denablebutton", (), ("4dscrollablearea",)),
    ("Remediate an unsupported legacy scrollable area", "4dscrollablearea", (), ("4denablebutton",)),
    ("`C_*` → `var`", "4dmodernise", (), ("4dconversion",)),
    ("Native C/C++ plugin", "4dplugin", (), ("4dform",)),
    ("XLIFF localisation and generation scripts", "4dlocalise", (), ("technote-release",)),
    ("Localise the 4D demo under `demo/`", "technote-localise-4d-project", (), ("demo-localise",)),
    ("Vector-search demo:", "demo-vector-search", (), ("technote-release",)),
    ("Write a form method or object method", "4dform", ("4dlang", "4dlsp", "4dcli"), ("4dmethods",)),
    ("Stage `dependencies.json` components", "4dcomponents", (), ("4dform",)),
]


class RoutingTableTests(unittest.TestCase):
    def test_scenario_fixture_covers_every_skill(self):
        skill_root = ROUTER.parent / "skills"
        skills = {path.parent.name for path in skill_root.glob("*/SKILL.md")}
        cases = routing_fixture.cases()
        coverage = Counter((case["coverage_for"], case["kind"])
                           for case in cases if "coverage_for" in case)
        prompts = [case["prompt"] for case in cases]
        self.assertEqual(len(prompts), len(set(prompts)))
        for skill in skills:
            self.assertGreaterEqual(coverage[skill, "positive"], 2, skill)
            self.assertGreaterEqual(coverage[skill, "negative"], 1, skill)
        self.assertEqual({owner for owner, _kind in coverage}, skills)
        for case in cases:
            with self.subTest(prompt=case["prompt"]):
                self.assertIn(case["expected_primary"], skills)
                self.assertTrue(set(case["supporting"]) <= skills)
                self.assertTrue(set(case["must_not_load"]) <= skills)
                self.assertNotIn(case["expected_primary"], case["must_not_load"])
                self.assertFalse(set(case["supporting"]) & set(case["must_not_load"]))

    def test_representative_routes(self):
        rows = [line for line in ROUTER.read_text(encoding="utf-8").splitlines()
                if line.startswith("|")]
        for trigger, primary, supporting, excluded in CASES:
            with self.subTest(trigger=trigger):
                matches = [row for row in rows if row.split("|", 2)[1].strip().startswith(trigger)]
                self.assertEqual(len(matches), 1, f"expected one route for {trigger!r}")
                row = matches[0]
                self.assertIn(primary, row)
                for skill in supporting:
                    self.assertIn(skill, row)
                for skill in excluded:
                    self.assertNotIn(skill, row)


if __name__ == "__main__":
    unittest.main()
