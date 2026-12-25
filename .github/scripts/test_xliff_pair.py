import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET


SCRIPT = (Path(__file__).resolve().parents[2] /
          "4d-skills/skills/4dlocalise/scripts/xliff_pair.py")


class XliffPairTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.table = self.root / "strings.json"
        self.resources = self.root / "Resources"

    def run_generator(self, table):
        self.table.write_text(json.dumps(table, ensure_ascii=False), encoding="utf-8")
        return subprocess.run(
            [sys.executable, str(SCRIPT), str(self.table), str(self.resources)],
            text=True, capture_output=True, check=False,
        )

    def test_create_and_reuse_identical_outputs(self):
        table = {"_languages": ["en", "ja"], "menu": [["Greeting", "Hello\nworld", "こんにちは"]]}
        self.assertEqual(self.run_generator(table).returncode, 0)
        english = self.resources / "en.lproj/menuEN.xlf"
        japanese = self.resources / "ja.lproj/menuJA.xlf"
        self.assertIn("Hello&#13;world", english.read_text(encoding="utf-8"))
        self.assertIn("こんにちは", japanese.read_text(encoding="utf-8"))
        before = english.stat().st_mtime_ns
        self.assertEqual(self.run_generator(table).returncode, 0)
        self.assertEqual(english.stat().st_mtime_ns, before)

    def test_collision_prevents_all_writes(self):
        japanese = self.resources / "ja.lproj/menuJA.xlf"
        japanese.parent.mkdir(parents=True)
        japanese.write_text("existing", encoding="utf-8")
        result = self.run_generator({"menu": [["Greeting", "Hello", "こんにちは"]]})
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("refusing to overwrite", result.stderr)
        self.assertEqual(japanese.read_text(encoding="utf-8"), "existing")
        self.assertFalse((self.resources / "en.lproj/menuEN.xlf").exists())

    def test_language_attributes_are_escaped(self):
        table = {"_languages": ["en&x"], "menu": [["Greeting", "Hello"]]}
        self.assertEqual(self.run_generator(table).returncode, 0)
        document = ET.parse(self.resources / "en&x.lproj/menuEN&X.xlf")
        file_element = document.getroot().find("{urn:oasis:names:tc:xliff:document:1.2}file")
        self.assertEqual(file_element.attrib["target-language"], "en&x")

    def test_rejects_traversal_and_portable_path_collisions(self):
        for table in (
            {"../outside": [["Greeting", "Hello", "こんにちは"]]},
            {"_languages": ["en-US", "en_US"], "menu": [["Greeting", "Hello", "Hi"]]},
        ):
            with self.subTest(table=table):
                result = self.run_generator(table)
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse(self.resources.exists())

    def test_rejects_output_directory_symlink(self):
        self.resources.mkdir()
        outside = self.root / "outside"
        outside.mkdir()
        try:
            (self.resources / "en.lproj").symlink_to(outside, target_is_directory=True)
        except (OSError, NotImplementedError) as exc:
            self.skipTest(f"directory symlinks unavailable: {exc}")
        result = self.run_generator({"menu": [["Greeting", "Hello", "こんにちは"]]})
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("not a safe output directory", result.stderr)
        self.assertEqual(list(outside.iterdir()), [])

    def test_rejects_output_file_symlink(self):
        english = self.resources / "en.lproj/menuEN.xlf"
        english.parent.mkdir(parents=True)
        outside = self.root / "existing.xlf"
        outside.write_text("existing", encoding="utf-8")
        try:
            english.symlink_to(outside)
        except (OSError, NotImplementedError) as exc:
            self.skipTest(f"file symlinks unavailable: {exc}")
        result = self.run_generator({"menu": [["Greeting", "Hello", "こんにちは"]]})
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("refusing output symlink", result.stderr)
        self.assertEqual(outside.read_text(encoding="utf-8"), "existing")


if __name__ == "__main__":
    unittest.main()
