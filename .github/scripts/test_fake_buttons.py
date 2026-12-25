import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[2] / "4d-skills/skills/4dform/scripts/fake_buttons.py"


class FakeButtonsTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.source = Path(self.temp.name) / "form.4DForm"
        self.output = Path(self.temp.name) / "review.4DForm"
        self.objects = {
            "face": {"type": "rectangle", "left": 10, "top": 10, "width": 100, "height": 20},
            "label": {"type": "text", "left": 15, "top": 12, "text": "Save"},
            "button": {"type": "button", "display": False, "left": 10, "top": 10, "width": 100, "height": 20},
        }
        self.write_source()

    def write_source(self):
        self.source.write_text(json.dumps({"pages": [{"objects": self.objects}]},
                                          indent="\t", ensure_ascii=False), encoding="utf-8")

    def run_script(self, *args):
        return subprocess.run([sys.executable, str(SCRIPT), str(self.source), *map(str, args)],
                              capture_output=True, text=True, check=False)

    def test_default_is_dry_run_and_output_preserves_source(self):
        original = self.source.read_bytes()
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("1 proposed (dry run)", result.stdout)
        self.assertEqual(self.source.read_bytes(), original)
        self.assertFalse(self.output.exists())
        result = self.run_script("--output", self.output)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.source.read_bytes(), original)
        objects = json.loads(self.output.read_text())["pages"][0]["objects"]
        self.assertEqual(list(objects), ["button"])
        self.assertEqual(objects["button"]["text"], "Save")

    def test_existing_output_is_not_overwritten(self):
        self.output.write_text("keep", encoding="utf-8")
        original = self.source.read_bytes()
        self.assertNotEqual(self.run_script("--output", self.output).returncode, 0)
        self.assertEqual(self.output.read_text(), "keep")
        self.assertEqual(self.source.read_bytes(), original)
        self.assertNotEqual(self.run_script("--output", self.source).returncode, 0)
        self.assertEqual(self.source.read_bytes(), original)

    def test_shared_or_ambiguous_matches_are_not_removed(self):
        self.objects["button2"] = dict(self.objects["button"])
        self.write_source()
        result = self.run_script("--output", self.output)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("shared label or background", result.stdout)
        objects = json.loads(self.output.read_text())["pages"][0]["objects"]
        self.assertEqual(objects, self.objects)

    def test_requires_exactly_one_background(self):
        del self.objects["face"]
        self.write_source()
        result = self.run_script("--output", self.output)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("0 background(s)", result.stdout)
        self.assertEqual(json.loads(self.output.read_text())["pages"][0]["objects"], self.objects)

    def test_match_shared_with_ambiguous_button_is_not_removed(self):
        self.objects["button2"] = dict(self.objects["button"], left=12)
        self.objects["label2"] = {"type": "text", "left": 111, "top": 12, "text": "Other"}
        self.write_source()
        result = self.run_script("--output", self.output)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("shared label or background", result.stdout)
        self.assertEqual(json.loads(self.output.read_text())["pages"][0]["objects"], self.objects)


if __name__ == "__main__":
    unittest.main()
