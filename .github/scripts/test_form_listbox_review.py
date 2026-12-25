import json
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
REFERENCE = ROOT / "4d-skills/skills/4dform/references/objects/listbox.md"


class ListboxReviewExampleTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        text = REFERENCE.read_text(encoding="utf-8")
        code = text.split("Read-only candidate scan", 1)[1].split("```python\n", 1)[1].split("\n```", 1)[0]
        namespace = {}
        exec(compile(code, str(REFERENCE), "exec"), namespace)
        cls.review = staticmethod(namespace["review_listboxes"])

    def review_data(self, data, encoding="utf-8"):
        with tempfile.TemporaryDirectory() as directory:
            form = Path(directory) / "form.4DForm"
            form.write_text(json.dumps(data), encoding=encoding)
            return self.review(form)

    def test_schema_allows_empty_page_before_listbox(self):
        candidates = self.review_data({"pages": [None, {"objects": {
            "grid": {"type": "listbox", "columns": [{"footer": {}}]}
        }}]})
        self.assertEqual([entry[2] for entry in candidates],
                         ["resizingMode", "column[0].truncateMode", "footer[0].truncateMode"])

    def test_reads_utf8_bom(self):
        self.assertEqual(self.review_data({"pages": []}, encoding="utf-8-sig"), [])

    def test_rejects_falsey_invalid_containers(self):
        for data in ({"pages": None}, {"pages": ""}, {"pages": [{"objects": None}]},
                     {"pages": [{"objects": {"grid": {"type": "listbox", "columns": None}}}]}):
            with self.subTest(data=data), self.assertRaises(ValueError):
                self.review_data(data)


if __name__ == "__main__":
    unittest.main()
