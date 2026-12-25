#!/usr/bin/env python3
"""Offline tests for Windows signing archive staging and replacement."""

import importlib.util
import json
from pathlib import Path
import tarfile
import tempfile
import unittest
import zipfile


SPEC = importlib.util.spec_from_file_location(
    "windows_signing", Path(__file__).with_name("windows_signing.py"),
)
signing = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(signing)

FIXTURES = {
    "tool-windows-x64.tar.xz": ("tool.exe",),
    "gui-windows-arm64.zip": ("gui.exe",),
}


class SigningTests(unittest.TestCase):
    def setUp(self):
        self.original = signing.ARCHIVE_EXES
        signing.ARCHIVE_EXES = FIXTURES
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.downloads = self.root / "downloads"
        self.downloads.mkdir()
        archive = self.downloads / "tool-windows-x64.tar.xz"
        with tarfile.open(archive, "w:xz") as target:
            for name, data in (("tool.exe", b"unsigned tool"), ("licenses/LICENSE", b"MIT")):
                info = tarfile.TarInfo(name)
                info.size = len(data)
                target.addfile(info, __import__("io").BytesIO(data))
        bundle = self.downloads / "gui-windows-arm64.zip"
        with zipfile.ZipFile(bundle, "w") as target:
            target.writestr("gui.exe", b"unsigned gui")
            target.writestr("runtime.dll", b"runtime")
        plan_dir = self.downloads / "release-plan"
        plan_dir.mkdir()
        (plan_dir / "plan.json").write_text(json.dumps({
            "manifest": {"tools": {
                "tool": {"archives": ["tool-windows-x64.tar.xz", "tool-linux-x64.tar.xz"]},
                "gui": {"archives": ["gui-windows-arm64.zip"]},
            }},
            "build": {"tool": False, "gui": False},
            "reused": {
                "tool-windows-x64.tar.xz": "old-tool",
                "tool-linux-x64.tar.xz": "old-linux",
                "gui-windows-arm64.zip": "old-gui",
            },
        }))

    def tearDown(self):
        signing.ARCHIVE_EXES = self.original
        self.temp.cleanup()

    def test_stage_uses_archive_scoped_paths(self):
        output = self.root / "unsigned"
        signing.stage(self.downloads, output)
        self.assertEqual((output / "tool-windows-x64/tool.exe").read_bytes(), b"unsigned tool")
        self.assertEqual((output / "gui-windows-arm64/gui.exe").read_bytes(), b"unsigned gui")
        self.assertFalse((output / "tool-windows-x64/licenses/LICENSE").exists())

    def test_apply_replaces_executables_and_invalidates_reuse(self):
        signed = self.downloads / "windows-signed-1-1" / "signed"
        (signed / "tool-windows-x64").mkdir(parents=True)
        (signed / "gui-windows-arm64").mkdir(parents=True)
        (signed / "tool-windows-x64/tool.exe").write_bytes(b"signed tool")
        (signed / "gui-windows-arm64/gui.exe").write_bytes(b"signed gui")
        signing.apply(self.downloads)
        with tarfile.open(self.downloads / "tool-windows-x64.tar.xz", "r:xz") as archive:
            self.assertEqual(archive.extractfile("tool.exe").read(), b"signed tool")
            self.assertEqual(archive.extractfile("licenses/LICENSE").read(), b"MIT")
        with zipfile.ZipFile(self.downloads / "gui-windows-arm64.zip") as archive:
            self.assertEqual(archive.read("gui.exe"), b"signed gui")
            self.assertEqual(archive.read("runtime.dll"), b"runtime")
        plan = json.loads((self.downloads / "release-plan/plan.json").read_text())
        self.assertEqual(plan["build"], {"tool": True, "gui": True})
        self.assertEqual(plan["reused"], {"tool-linux-x64.tar.xz": "old-linux"})

    def test_apply_moves_repacked_reused_archive_out_of_plan(self):
        source = self.downloads / "tool-windows-x64.tar.xz"
        target = self.downloads / "release-plan" / source.name
        source.replace(target)
        signed = self.downloads / "windows-signed-1-1" / "signed"
        (signed / "tool-windows-x64").mkdir(parents=True)
        (signed / "gui-windows-arm64").mkdir(parents=True)
        (signed / "tool-windows-x64/tool.exe").write_bytes(b"signed tool")
        (signed / "gui-windows-arm64/gui.exe").write_bytes(b"signed gui")
        signing.apply(self.downloads)
        moved = self.downloads / "repacked-windows-archives" / source.name
        self.assertFalse(target.exists())
        self.assertEqual(moved.read_bytes()[:4], b"\xfd7zX")
        with tarfile.open(moved, "r:xz") as archive:
            self.assertEqual(archive.extractfile("tool.exe").read(), b"signed tool")


if __name__ == "__main__":
    unittest.main()
