"""Static routing-table regressions; these do not evaluate an agent's choices."""
import unittest
from pathlib import Path

ROUTER = Path(__file__).resolve().parents[2] / "4d-skills" / "AGENTS.md"

# Prompt fragment, expected owner, required supporting owners, unrelated owners.
CASES = [
    ("Create a new back-office desktop MVP", "create-new-application-from-brief", (), ("technote-release",)),
    ("`.4DCatalog` (database schema)", "4dcatalog", (), ("4dform",)),
    ("ORDA: queries", "4dorda", (), ("4dcatalog",)),
    ("Design or change form JSON", "4dform", (), ("technote-release",)),
    ("Look up a 4D command", "4dlang", ("4dlsp",), ("4dform",)),
    ("Fix a 4D compiler", "4dcompile-errors", ("4dlang", "4dlsp"), ("technote-release",)),
    ("`C_*` → `var`", "4dmodernise", (), ("4dconversion",)),
    ("Native C/C++ plugin", "4dplugin", (), ("4dform",)),
    ("XLIFF localisation and generation scripts", "4dlocalise", (), ("technote-release",)),
    ("Localise the 4D demo under `demo/`", "technote-localise-4d-project", (), ("demo-localise",)),
    ("Vector-search demo:", "demo-vector-search", (), ("technote-release",)),
    ("Write a form method or object method", "4dform", ("4dlang", "4dlsp", "4dcli"), ("4dmethods",)),
    ("Stage `dependencies.json` components", "4dcomponents", (), ("4dform",)),
]


class RoutingTableTests(unittest.TestCase):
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
