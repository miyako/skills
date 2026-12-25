import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "export_component.py"
FAKE_4D = """#!/usr/bin/env python3
import json, pathlib, re, sys
structure = pathlib.Path(next(x.split("=", 1)[1] for x in sys.argv if x.startswith("--project=")))
method = structure.parent / "Components/ConversionExport.4dbase/Project/Sources/Methods/ConversionExport.4dm"
text = method.read_text()
destination = pathlib.Path(json.loads(re.search(r'Convert path POSIX to system\\((.*)\\)', text)[1]))
result = pathlib.Path(json.loads(re.search(r'File\\((.*); fk posix path\\)', text)[1]))
(destination / "Project").mkdir(parents=True)
(destination / "Project/Test.4DProject").write_text("{}")
result.write_text(json.dumps({"success": SUCCESS, "messages": []}))
"""


class ExportComponentTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.package = self.root / "working.4dbase"
        self.package.mkdir()
        self.structure = self.package / "database.4DB"
        self.structure.write_text("test")
        self.data = self.package / "data.4DD"
        self.data.write_text("test")
        self.binary = self.root / "fake4d"
        self.destination = self.root / "output"
        self.result = self.root / "result.json"

    def tearDown(self):
        self.tmp.cleanup()

    def run_helper(self, success=True, writes_result=True, **paths):
        fake = FAKE_4D.replace("SUCCESS", str(success)) if writes_result else "#!/usr/bin/env python3\n"
        self.binary.write_text(fake)
        self.binary.chmod(0o755)
        return subprocess.run([
            sys.executable, str(SCRIPT), "--full-4d", str(self.binary),
            "--working-structure", str(self.structure),
            "--copied-data", str(paths.get("data", self.data)),
            "--destination", str(paths.get("destination", self.destination)),
            "--result", str(paths.get("result", self.result)),
            "--confirm-isolated-copy",
        ], capture_output=True, text=True)

    def test_success_and_component_collision(self):
        run = self.run_helper()
        self.assertEqual(run.returncode, 0, run.stderr)
        record = json.loads(run.stdout)
        self.assertTrue(record["exportResult"]["success"])
        self.assertEqual(len(record["projects"]), 1)
        metadata = self.package / "Components/ConversionExport.4dbase/Project/DerivedData/methodAttributes.json"
        self.assertTrue(json.loads(metadata.read_text())["methods"]["ConversionExport"]["attributes"]["shared"])
        before = metadata.read_bytes()
        retry = self.run_helper(destination=self.root / "output2", result=self.root / "result2.json")
        self.assertNotEqual(retry.returncode, 0)
        self.assertEqual(metadata.read_bytes(), before)

    def test_failed_export_is_not_reported_as_success(self):
        run = self.run_helper(success=False)
        self.assertEqual(run.returncode, 1)
        self.assertFalse(json.loads(run.stdout)["exportResult"]["success"])
        self.assertTrue(self.result.is_file())

    def test_refuses_data_outside_copy_and_existing_output(self):
        external = self.root / "external.4DD"
        external.write_text("test")
        run = self.run_helper(data=external)
        self.assertNotEqual(run.returncode, 0)
        self.assertFalse((self.package / "Components").exists())
        self.destination.mkdir()
        run = self.run_helper()
        self.assertNotEqual(run.returncode, 0)
        self.assertFalse((self.package / "Components").exists())

    def test_missing_result_and_symlink_are_failures(self):
        link = self.root / "link"
        link.symlink_to(self.root / "nonexistent")
        run = self.run_helper(destination=link)
        self.assertNotEqual(run.returncode, 0)
        self.assertFalse((self.package / "Components").exists())
        run = self.run_helper(writes_result=False)
        self.assertEqual(run.returncode, 1)
        self.assertEqual(json.loads(run.stdout)["resultError"], "export method did not write a result")


if __name__ == "__main__":
    unittest.main()
