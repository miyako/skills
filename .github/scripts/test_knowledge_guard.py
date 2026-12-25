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

    def test_baseline_markdown_mentions_do_not_claim_rule_coverage(self):
        baseline = {"4d-skills/AGENTS.md": (b"", False),
                    "4d-skills/skills/a/SKILL.md": (b"", False),
                    "4d-skills/schema.json": (b"", False)}
        with tempfile.TemporaryDirectory() as directory:
            ledger = Path(directory) / "ledger.csv"
            ledger.write_text("original source\n4d-skills/AGENTS.md\n"
                              "4d-skills/new.md\n", encoding="utf-8")
            report = knowledge_guard.baseline_markdown_mentions(baseline, ledger)
        self.assertEqual(report["baseline_files"], 2)
        self.assertEqual(report["files_with_any_source_entry"], 1)
        self.assertEqual(report["files_without_source_entry"], ["4d-skills/skills/a/SKILL.md"])
        self.assertIn("not proof", report["limitations"])

    def test_section_candidates_ignore_fences_and_preserve_unmatched_locations(self):
        baseline = {
            "4d-skills/a.md": (
                b"# Title\n\n## **Recorded**\n````md\n## not a heading\n```\n"
                b"## still fenced\n````\n### Unmatched\n## Recorded\n", False),
            "4d-skills/b.json": (b"# not markdown\n", False),
        }
        with tempfile.TemporaryDirectory() as directory:
            ledger = Path(directory) / "ledger.csv"
            ledger.write_text("original source,original heading\n"
                              "4d-skills/a.md,recorded\n", encoding="utf-8")
            report = knowledge_guard.section_candidates(baseline, ledger)
        self.assertEqual(report["atx_headings"], 4)
        self.assertEqual(report["headings_with_matching_ledger_text"], 2)
        self.assertEqual(report["unmatched_candidates"], [
            {"path": "4d-skills/a.md", "line": 1, "heading": "Title"},
            {"path": "4d-skills/a.md", "line": 9, "heading": "Unmatched"},
        ])
        self.assertIn("not rule coverage", report["limitations"])

    def test_heading_candidates_keep_literal_hash_and_strip_closing_marker(self):
        baseline = {"4d-skills/a.md": (b"## C#\n## Topic ###\n", False)}
        with tempfile.TemporaryDirectory() as directory:
            ledger = Path(directory) / "ledger.csv"
            ledger.write_text("original source,original heading\n"
                              "4d-skills/a.md,Topic\n", encoding="utf-8")
            report = knowledge_guard.section_candidates(baseline, ledger)
        self.assertEqual(report["headings_with_matching_ledger_text"], 1)
        self.assertEqual(report["unmatched_candidates"], [
            {"path": "4d-skills/a.md", "line": 1, "heading": "C#"},
        ])


if __name__ == "__main__":
    unittest.main()
