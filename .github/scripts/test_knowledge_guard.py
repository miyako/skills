import unittest
import tempfile
from pathlib import Path

import knowledge_guard


class KnowledgeGuardTests(unittest.TestCase):
    def test_detects_content_mode_addition_and_deletion(self):
        before = {"same": (b"a", False), "changed": (b"b", False),
                  "mode": (b"c", False), "removed": (b"d", False)}
        after = {"same": (b"a", False), "changed": (b"B", False),
                 "mode": (b"c", True), "added": (b"e", False)}
        result = {item["path"]: item for item in knowledge_guard.compare(before, after)}
        self.assertEqual({name: row["status"] for name, row in result.items()},
                         {"same": "unchanged", "changed": "changed", "mode": "changed",
                          "removed": "removed", "added": "added"})
        self.assertNotEqual(result["changed"]["baseline_sha256"], result["changed"]["current_sha256"])
        self.assertNotEqual(result["mode"]["baseline_executable"], result["mode"]["current_executable"])

    def test_ledger_requires_changed_sources_and_never_excuses_removal(self):
        records = [{"path": "documented", "status": "changed"},
                   {"path": "unlisted", "status": "changed"},
                   {"path": "removed", "status": "removed"},
                   {"path": "new", "status": "added"}]
        with tempfile.TemporaryDirectory() as directory:
            ledger = Path(directory) / "ledger.csv"
            ledger.write_text("original source\n"
                              "documented\n"
                              "removed\n", encoding="utf-8")
            self.assertEqual(knowledge_guard.unaccounted_changes(records, ledger),
                             ["unlisted", "removed"])


if __name__ == "__main__":
    unittest.main()
