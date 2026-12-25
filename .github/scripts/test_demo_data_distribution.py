import os
import shutil
import subprocess
import tempfile
import unittest
import zipfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
SKILL = ROOT / "4d-skills/skills/demo-data-distribution/SKILL.md"


@unittest.skipUnless(shutil.which("ditto") and shutil.which("unzip"),
                     "macOS ditto and unzip are required")
class DemoDataDistributionTests(unittest.TestCase):
    def run_example(self, work):
        source = SKILL.read_text(encoding="utf-8")
        package_section = source.split("## Package\n", 1)[1]
        script = package_section.split("```sh\n", 1)[1].split("\n```", 1)[0]
        env = os.environ.copy()
        env["TMPDIR"] = str(work)
        return subprocess.run(["/bin/sh"], input=script, text=True, cwd=work,
                              env=env, capture_output=True)

    def test_selects_data_without_overwriting_existing_output(self):
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            data = work / "Data"
            data.mkdir()
            (data / "data.4DD").write_bytes(b"fixture")
            (data / "data.4DIndx").write_bytes(b"index")
            (data / "Logs").mkdir()
            (data / "Logs" / "secret.journal").write_bytes(b"secret")
            existing = work / "Data.zip"
            existing.write_bytes(b"existing")

            result = self.run_example(work)
            self.assertEqual(result.returncode, 0, result.stderr)
            archives = list(work.glob("4d-data-package.*/Data.zip"))
            self.assertEqual(len(archives), 1)
            with zipfile.ZipFile(archives[0]) as archive:
                self.assertEqual(set(archive.namelist()),
                                 {"Data/", "Data/data.4DD", "Data/data.4DIndx"})
            self.assertEqual(existing.read_bytes(), b"existing")

    def test_rejects_excluded_files_inside_companion_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            index = work / "Data/data.4DVI"
            index.mkdir(parents=True)
            (work / "Data/data.4DD").write_bytes(b"fixture")
            (index / "unexpected.journal").write_bytes(b"secret")

            result = self.run_example(work)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("Review excluded", result.stderr)
            self.assertFalse(list(work.glob("4d-data-package.*/Data.zip")))


if __name__ == "__main__":
    unittest.main()
