import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from unittest import mock


SCRIPT = (Path(__file__).resolve().parents[2] /
          "4d-skills/skills/4dlocalise/scripts/localise_form_json.py")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


class LocaliseFormTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.mapping = self.root / "mapping.json"
        self.mapping.write_text(json.dumps({"Hello": "Greeting"}), encoding="utf-8")
        self.form = self.root / "form.4DForm"
        self.original = json.dumps({"text": "Hello", "labels": ["Hello", "Other"]},
                                   indent="\t", ensure_ascii=False).encode()
        self.form.write_bytes(self.original)

    def run_script(self, forms, *options):
        return subprocess.run(
            [sys.executable, str(SCRIPT), str(self.mapping), *(str(p) for p in forms), *options],
            text=True, capture_output=True, check=False,
        )

    def apply_options(self, forms):
        return ["--apply", "--expect-mapping-sha256", digest(self.mapping),
                *(item for path in forms for item in ("--expect-sha256", digest(path)))]

    def test_dry_run_and_reviewed_apply(self):
        result = self.run_script([self.form])
        self.assertEqual(result.returncode, 0)
        self.assertIn(digest(self.mapping), result.stdout)
        self.assertIn(digest(self.form), result.stdout)
        self.assertIn("'Hello' -> ':xliff:Greeting'", result.stdout)
        self.assertIn("unmatched", result.stdout)
        self.assertEqual(self.form.read_bytes(), self.original)
        result = self.run_script([self.form], *self.apply_options([self.form]))
        self.assertEqual(result.returncode, 0, result.stderr)
        output = json.loads(self.form.read_text())
        self.assertEqual(output["text"], ":xliff:Greeting")
        self.assertEqual(output["labels"], [":xliff:Greeting", "Other"])

    def test_apply_requires_digests_and_rejects_changed_inputs(self):
        self.assertNotEqual(self.run_script([self.form], "--apply").returncode, 0)
        options = self.apply_options([self.form])
        self.mapping.write_text(json.dumps({"Hello": "Changed"}), encoding="utf-8")
        result = self.run_script([self.form], *options)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("mapping changed", result.stderr)
        self.assertEqual(self.form.read_bytes(), self.original)
        options = self.apply_options([self.form])
        self.form.write_text(json.dumps({"text": "Different"}, indent="\t"), encoding="utf-8")
        changed = self.form.read_bytes()
        result = self.run_script([self.form], *options)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("form changed", result.stderr)
        self.assertEqual(self.form.read_bytes(), changed)

    def test_apply_preserves_bom_and_permission_bits(self):
        self.form.write_bytes(b"\xef\xbb\xbf" + self.original)
        if os.name == "posix":
            self.form.chmod(0o640)
        permissions = stat.S_IMODE(self.form.stat().st_mode) & 0o777
        result = self.run_script([self.form], *self.apply_options([self.form]))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(self.form.read_bytes().startswith(b"\xef\xbb\xbf"))
        self.assertEqual(stat.S_IMODE(self.form.stat().st_mode) & 0o777, permissions)

    def test_skipped_form_prevents_all_writes(self):
        other = self.root / "other.4DForm"
        other.write_bytes(self.original + b"\n")
        result = self.run_script([self.form, other], *self.apply_options([self.form, other]))
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("SKIP", result.stdout)
        self.assertEqual(self.form.read_bytes(), self.original)
        self.assertEqual(other.read_bytes(), self.original + b"\n")

    def test_rejects_form_symlink(self):
        link = self.root / "link.4DForm"
        try:
            link.symlink_to(self.form)
        except (OSError, NotImplementedError) as exc:
            self.skipTest(f"file symlinks unavailable: {exc}")
        result = self.run_script([link])
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("refusing form symlink", result.stderr)
        self.assertEqual(self.form.read_bytes(), self.original)

    def test_duplicate_form_paths_are_rejected(self):
        result = self.run_script([self.form, self.form])
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("duplicate form path", result.stderr)
        self.assertEqual(self.form.read_bytes(), self.original)

    def test_partial_apply_failure_reports_written_files(self):
        other = self.root / "other.4DForm"
        other.write_bytes(self.original)
        forms = [self.form, other]
        args = [str(SCRIPT), str(self.mapping), *(str(p) for p in forms),
                *self.apply_options(forms)]
        spec = importlib.util.spec_from_file_location("localise_form_json", SCRIPT)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        replace = os.replace
        calls = 0

        def fail_second(source, target):
            nonlocal calls
            calls += 1
            if calls == 2:
                raise OSError("simulated failure")
            return replace(source, target)

        output = io.StringIO()
        errors = io.StringIO()
        with mock.patch.object(sys, "argv", args), \
                mock.patch.object(module.os, "replace", side_effect=fail_second), \
                redirect_stdout(output), redirect_stderr(errors), \
                self.assertRaises(SystemExit) as failure:
            module.main()
        self.assertNotEqual(failure.exception.code, 0)
        self.assertIn(str(self.form), errors.getvalue())
        self.assertEqual(other.read_bytes(), self.original)
        self.assertNotEqual(self.form.read_bytes(), self.original)
        self.assertFalse(any(self.root.glob(".other.4DForm.*")))


if __name__ == "__main__":
    unittest.main()
