import unittest

import inventory_summary


class InventorySummaryTests(unittest.TestCase):
    def test_summary_sorts_skills_and_totals_reference_bytes(self):
        source = {
            "base_revision": "123",
            "skills": [
                {"name": "z", "path": "4d-skills/skills/z/SKILL.md",
                 "group": "other", "bytes": 12, "lines": 2, "words": 3,
                 "references": [{"bytes": 7}, {"bytes": 11}]},
                {"name": "a", "path": "4d-skills/skills/a/SKILL.md",
                 "group": "other", "bytes": 4, "lines": 1, "words": 1,
                 "references": []},
            ],
        }
        summary = inventory_summary.render(source)
        self.assertIn("Skills: 2. Skill reference files: 2 (18 bytes).", summary)
        self.assertIn("| [z](../4d-skills/skills/z/SKILL.md) | other | 12 | 2 | 3 | 2 | 18 |", summary)
        self.assertLess(summary.index("| [a]"), summary.index("| [z]"))


if __name__ == "__main__":
    unittest.main()
