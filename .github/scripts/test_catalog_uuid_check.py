import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "4d-skills/skills/4dcatalog/scripts/check_catalog_uuids.py"


class CatalogUuidTests(unittest.TestCase):
    def run_catalog(self, source):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "catalog.4DCatalog"
            path.write_text(source, encoding="utf-8")
            return subprocess.run([sys.executable, str(SCRIPT), str(path)],
                                  capture_output=True, text=True)

    def test_definitions_ignore_references_and_external_dtd(self):
        result = self.run_catalog(
            '<!DOCTYPE base SYSTEM "http://127.0.0.1:1/unreachable.dtd">\n'
            '<base uuid="A"><table uuid="B"><field uuid="C"/>'
            '<field_ref uuid="C"/></table></base>')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("No duplicate", result.stdout)

    def test_duplicate_definitions_across_xml_formatting(self):
        result = self.run_catalog(
            "<base uuid='AA'>\n<table\n uuid='bb'>\n"
            '<field name="item"\n uuid="BB"/></table></base>')
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("Duplicate UUID bb:", result.stdout)
        self.assertIn(":2:1: <table>", result.stdout)
        self.assertIn(":4:1: <field>", result.stdout)

    def test_invalid_xml_and_internal_dtd_are_errors(self):
        for source in ("<base>", '<!DOCTYPE base [<!ENTITY x "a">]><base uuid="&x;"/>'):
            with self.subTest(source=source):
                result = self.run_catalog(source)
                self.assertEqual(result.returncode, 2)
                self.assertIn("Cannot check", result.stderr)


if __name__ == "__main__":
    unittest.main()
