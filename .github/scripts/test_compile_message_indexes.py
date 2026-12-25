import json
import re
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
REFERENCES = ROOT / "4d-skills/skills/4dcompile-errors/references"


def normalize(text):
    return " ".join(text.strip().split()).replace("|", r"\|")


class CompileMessageIndexTests(unittest.TestCase):
    def test_indexes_match_catalog(self):
        catalog = json.loads((REFERENCES / "messages.json").read_text(encoding="utf-8"))
        records = {record["id"]: record for record in catalog["messages"]}
        self.assertEqual(len(records), len(catalog["messages"]), "duplicate catalog IDs")

        for language in catalog["source"]["locales"]:
            suffix = "" if language == "en" else f"-{language}"
            path = REFERENCES / f"message-index{suffix}.md"
            with self.subTest(language=language):
                seen = set()
                family = None
                for line in path.read_text(encoding="utf-8").splitlines():
                    heading = re.match(r"^## .*\(([^()]*)\)$", line)
                    if heading:
                        family = heading.group(1)
                    row = re.match(r"^\|\s*(\d+\.\d+)\s*\|\s*(.*)\s*\|$", line)
                    if not row:
                        continue
                    identifier = row.group(1)
                    self.assertIn(identifier, records)
                    self.assertNotIn(identifier, seen)
                    seen.add(identifier)
                    record = records[identifier]
                    self.assertEqual(family, record["family"], identifier)
                    fields = re.split(r"(?<!\\)\|", row.group(2))
                    self.assertEqual(len(fields), 1 if language == "en" else 2, identifier)
                    self.assertEqual(" ".join(fields[-1].strip().split()),
                                     normalize(record["en"]), identifier)
                    if language != "en":
                        localized = record["localizations"].get(language)
                        expected = localized if localized else record["en"] + " *(English fallback)*"
                        self.assertEqual(" ".join(fields[0].strip().split()),
                                         normalize(expected), identifier)
                self.assertEqual(seen, set(records), f"{language} index IDs")


if __name__ == "__main__":
    unittest.main()
