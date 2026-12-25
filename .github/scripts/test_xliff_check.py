from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = (Path(__file__).resolve().parents[2] /
          "4d-skills/skills/4dlocalise/scripts/xliff_check.py")
XLIFF = """<?xml version="1.0" encoding="UTF-8"?>
<xliff xmlns="urn:oasis:names:tc:xliff:document:1.2" version="1.2">
  <file><body><trans-unit id="Greeting"/></body></file>
</xliff>
"""


class XliffCheckTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        translations = self.root / "Resources/en.lproj"
        translations.mkdir(parents=True)
        (translations / "stringsEN.xlf").write_text(XLIFF, encoding="utf-8")

    def run_checker(self):
        return subprocess.run([sys.executable, str(SCRIPT), str(self.root)],
                              text=True, capture_output=True, check=False)

    def test_missing_sources_is_not_a_clean_result(self):
        result = self.run_checker()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("project sources directory not found", result.stderr)

    def test_invalid_source_encoding_is_reported(self):
        sources = self.root / "Project/Sources"
        sources.mkdir(parents=True)
        (sources / "bad.4dm").write_bytes(b'\xffLocalized string("Greeting")')
        result = self.run_checker()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("invalid UTF-8", result.stderr)
        self.assertIn("bad.4dm", result.stderr)

    def test_valid_project_still_checks_references(self):
        sources = self.root / "Project/Sources"
        sources.mkdir(parents=True)
        method = sources / "method.4dm"
        method.write_text('Localized string("Greeting")', encoding="utf-8")
        result = self.run_checker()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("1 referenced IDs", result.stdout)
        method.write_text('Localized string("Missing")', encoding="utf-8")
        result = self.run_checker()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("MISSING Missing", result.stdout)


if __name__ == "__main__":
    unittest.main()
