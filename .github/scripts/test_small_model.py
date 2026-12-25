"""Reproducibility, routing and bounded retrieval tests, not model evaluations."""
import hashlib
import io
import json
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

import build_small_model
import small_model_read


class SmallModelTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.payload = build_small_model.build("HEAD")
        cls.archive = zipfile.ZipFile(io.BytesIO(cls.payload))
        cls.manifest = json.loads(cls.archive.read("MANIFEST.json"))

    def test_reproducible_and_manifest(self):
        self.assertEqual(self.payload, build_small_model.build("HEAD"))
        for item in self.manifest["files"]:
            data = self.archive.read(item["path"])
            self.assertEqual(item["bytes"], len(data), item["path"])
            self.assertEqual(item["sha256"], hashlib.sha256(data).hexdigest(), item["path"])
            mode = self.archive.getinfo(item["path"]).external_attr >> 16 & 0o777
            self.assertEqual(item["mode"], f"{mode:04o}")
        source = zipfile.ZipFile(io.BytesIO(build_small_model.skill_bundle.build("HEAD")))
        for info in source.infolist():
            if info.filename != "MANIFEST.json":
                packaged = self.archive.getinfo(f"canonical/{info.filename}")
                self.assertEqual(packaged.external_attr >> 16, info.external_attr >> 16)
                self.assertEqual(self.archive.read(packaged), source.read(info))

    def test_routing_fixture_and_cards(self):
        router = self.archive.read("AGENTS.md").decode()
        cases = {
            "4dproject": ".4DProject", "4dcatalog": ".4DCatalog",
            "4dorda": "ORDA:", "4dform": ".4DForm", "4dlang": "4D command",
            "4dlsp": ".4dm", "4dcli": "Running tool4d",
            "4dcompile-errors": "Compiler / Check Syntax", "4dmodernise": "C_*",
        }
        for skill, trigger in cases.items():
            rows = [line for line in router.splitlines()
                    if trigger in line and f"| {skill} |" in line]
            self.assertEqual(len(rows), 1, skill)
            self.assertIn(f"canonical/skills/{skill}/SKILL.md", rows[0])
            self.assertIn(f"cards/{skill}.md", self.archive.namelist())
        self.assertEqual(len(cases), len(self.manifest["skills"]))
        self.assertIn("cards/pitfalls.md", self.archive.namelist())
        self.assertIn("4dref", self.archive.read("canonical/skills/4dlang/SKILL.md").decode())
        self.assertIn("XLIFF", router)
        self.assertIn("(4dlocalise)", router)
        self.assertIn(".4DSettings", router)
        self.assertIn("(4dsettings)", router)
        self.assertIn("not by the source line numbers shown in a listing", router)

    def test_section_retrieval_and_cap(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / "test.md").write_text(
                "# Top\nintro\n```\n## fake\n```\n## First\none\n### Child\ntwo\n"
                "## Second\n" + "x" * 9000 + "\n", encoding="utf-8")
            with patch.object(small_model_read, "ROOT", root):
                listing = small_model_read.select("test.md", listing=True)
                self.assertNotIn("fake", listing)
                self.assertIn("First", listing)
                self.assertIn("two", small_model_read.select("test.md", "First"))
                self.assertEqual(small_model_read.select("test.md", "First"),
                                 small_model_read.select("test.md", "## First"))
                self.assertNotIn("Second", small_model_read.select("test.md", "First"))
                self.assertIn("First", small_model_read.select("test.md", start=2, count=1, listing=True))
                self.assertIn("[More available:", small_model_read.select("test.md", "First", count=1))
                with self.assertRaises(ValueError):
                    small_model_read.select("test.md", start=1000)
                with self.assertRaises(ValueError):
                    small_model_read.select("test.md", "Second")
                with self.assertRaises(ValueError):
                    small_model_read.select("../test.md")
                with self.assertRaises(ValueError):
                    small_model_read.select("test.md", "missing")

    def test_cli_cap_is_exact_and_fails_closed(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / "canonical").mkdir()
            reader = root / "small_model_read.py"
            reader.write_bytes(Path(small_model_read.__file__).read_bytes())
            target = root / "canonical" / "test.md"
            target.write_bytes(b"x" * 8192)
            result = subprocess.run([sys.executable, str(reader), "test.md"],
                                    capture_output=True)
            self.assertEqual(result.returncode, 0)
            self.assertEqual(len(result.stdout), 8192)
            target.write_bytes(b"x" * 8193)
            result = subprocess.run([sys.executable, str(reader), "test.md"],
                                    capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(result.stdout, b"")
            self.assertIn(b"exceeds 8192 bytes", result.stderr)


if __name__ == "__main__":
    unittest.main()
