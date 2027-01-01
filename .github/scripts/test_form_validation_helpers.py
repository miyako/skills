import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile
import textwrap
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
SKILL = ROOT / "4d-skills/skills/4dform"
SCRIPTS = SKILL / "scripts"
HELPERS = ("check_object_methods.py", "check_documented_rules.py", "form_audit.py")


class FormValidationHelpersTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.forms = self.root / "Project/Sources/Forms"
        self.form = self.forms / "Example"
        self.form.mkdir(parents=True)
        self.write_form({"menuBar": "Main", "pages": [{"objects": {}}, {"objects": {}}]})

    def write_form(self, content):
        (self.form / "form.4DForm").write_text(json.dumps(content), encoding="utf-8")

    def run_helper(self, name, *paths):
        return subprocess.run([sys.executable, str(SCRIPTS / name), *map(str, paths)],
                              cwd=self.root, capture_output=True, text=True)

    def test_helpers_accept_forms_root_form_directory_and_form_file(self):
        form_file = self.form / "form.4DForm"
        targets = (self.forms, self.form, form_file)
        for name in HELPERS:
            for path in targets:
                with self.subTest(helper=name, path=path):
                    result = self.run_helper(name, path)
                    self.assertEqual(result.returncode, 0, result.stderr)
        self.write_form({"menuBar": "Main", "pages": [{"objects": {"field": {"type": "input"}}}]})
        for name in ("check_documented_rules.py", "form_audit.py"):
            for path in targets:
                with self.subTest(helper=name, path=path):
                    result = self.run_helper(name, path)
                    self.assertEqual(result.returncode, 1, result.stderr)
                    self.assertIn("multiline", result.stdout)
        methods = self.form / "ObjectMethods"
        methods.mkdir()
        (methods / "orphan.4dm").write_text("", encoding="utf-8")
        for path in targets:
            with self.subTest(helper="check_object_methods.py", path=path):
                result = self.run_helper("check_object_methods.py", path)
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertIn("orphan.4dm", result.stdout)

    def test_form_audit_accepts_arbitrary_4dform_filename(self):
        standalone = self.root / "custom.4DForm"
        standalone.write_text(
            json.dumps({"menuBar": "Main", "pages": [{"objects": {}}]}), encoding="utf-8"
        )
        result = self.run_helper("form_audit.py", standalone)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("1 form(s) audited, 0 finding(s)", result.stdout)

    def test_picture_inputs_need_no_multiline(self):
        self.write_form({"menuBar": "Main", "pages": [{"objects": {
            "chart": {"type": "input", "dataSourceTypeHint": "picture"}}}]})
        for name in ("check_documented_rules.py", "form_audit.py"):
            with self.subTest(helper=name):
                result = self.run_helper(name, self.form)
                self.assertEqual(result.returncode, 0, result.stdout)

    def test_form_audit_flags_wrapping_text_forced_to_one_line(self):
        for multiline, expected in (("no", 1), ("yes", 0)):
            with self.subTest(multiline=multiline):
                self.write_form({"menuBar": "Main", "pages": [{"objects": {
                    "note": {"type": "input", "multiline": multiline, "wordwrap": "normal"}}}]})
                result = self.run_helper("form_audit.py", self.form)
                self.assertEqual(result.returncode, expected, result.stdout)

    def test_print_forms_and_picture_inputs_are_not_reported(self):
        picture = {"type": "input", "dataSourceTypeHint": "picture"}
        self.write_form({"markerBody": 20, "pages": [{"objects": {"figure": picture}}]})
        (self.root / "Project/Sources/menus.json").write_text(
            json.dumps({"bars": [{"name": "Main"}]}), encoding="utf-8")
        for name in ("check_documented_rules.py", "form_audit.py"):
            with self.subTest(helper=name):
                result = self.run_helper(name, self.form)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertNotIn("menu", result.stdout.lower())
                self.assertNotIn("multiline", result.stdout)

    def test_form_audit_names_clipping_when_the_scroll_bar_is_hidden(self):
        listbox = {"type": "listbox", "width": 100, "scrollbarHorizontal": "hidden",
                   "columns": [{"name": "c", "width": 200}]}
        self.write_form({"menuBar": "Main", "pages": [{"objects": {"list": listbox}}]})
        result = self.run_helper("form_audit.py", self.form)
        self.assertIn("clipped", result.stdout)

    def test_helpers_reject_missing_and_empty_inputs(self):
        empty = self.root / "empty"
        empty.mkdir()
        note = self.root / "notes.txt"
        note.write_text("not a form", encoding="utf-8")
        for name in HELPERS:
            for paths in ((self.root / "missing",), (empty,), (note,), (self.form, empty)):
                with self.subTest(helper=name, paths=paths):
                    result = self.run_helper(name, *paths)
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertIn("ERROR:", result.stderr)

    def test_helpers_do_not_ignore_a_disappeared_form(self):
        for module in ("check_object_methods", "check_documented_rules"):
            with self.subTest(helper=module):
                result = subprocess.run(
                    [sys.executable, "-c",
                     f"import sys; sys.path.insert(0, sys.argv[1]); "
                     f"import {module} as helper; helper.check(sys.argv[2])",
                     str(SCRIPTS), str(self.root / "missing")],
                    capture_output=True, text=True,
                    env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1"))
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("FileNotFoundError", result.stderr)

    def test_form_audit_rejects_missing_inputs(self):
        form_file = self.form / "form.4DForm"
        for args in ((), ("--project",), (str(self.root / "missing"),),
                     (str(form_file), "--project", str(self.root / "missing"))):
            with self.subTest(args=args):
                result = self.run_helper("form_audit.py", *args)
                self.assertEqual(result.returncode, 2)
                self.assertIn("ERROR:", result.stderr)
                self.assertNotIn("0 form(s) audited", result.stdout)

    def test_layout_calculator_rejects_missing_and_negative_pages(self):
        form_file = self.form / "form.4DForm"
        for page in ("-1", "2"):
            with self.subTest(page=page):
                result = self.run_helper("form_layout_calc.py", "--form", form_file,
                                         "--page", page)
                self.assertEqual(result.returncode, 2)
                self.assertIn("does not exist", result.stderr)
        self.write_form({"pages": []})
        result = self.run_helper("form_layout_calc.py", "--form", form_file)
        self.assertEqual(result.returncode, 2)
        self.assertIn("does not exist", result.stderr)
        self.write_form({"pages": [7, {"objects": {}}]})
        result = self.run_helper("form_layout_calc.py", "--form", form_file)
        self.assertEqual(result.returncode, 2)
        self.assertIn("must be objects or null", result.stderr)

    def test_form_helpers_accept_null_page_entries(self):
        self.write_form({"menuBar": "Main", "pages": [None, {"objects": {}}, None]})
        form_file = self.form / "form.4DForm"
        for page in ("1", "2"):
            result = self.run_helper("form_layout_calc.py", "--form", form_file,
                                     "--page", page)
            self.assertEqual(result.returncode, 0, result.stderr)
        for name in HELPERS:
            with self.subTest(helper=name):
                result = self.run_helper(name, self.form)
                self.assertEqual(result.returncode, 0, result.stderr)

    def test_form_audit_and_layout_accept_utf8_bom(self):
        form_file = self.form / "form.4DForm"
        form_file.write_bytes(b"\xef\xbb\xbf" + form_file.read_bytes())
        for name, args in (("form_audit.py", (form_file,)),
                           ("form_layout_calc.py", ("--form", form_file))):
            with self.subTest(helper=name):
                result = self.run_helper(name, *args)
                self.assertEqual(result.returncode, 0, result.stderr)

    def test_helpers_reject_non_object_form_roots(self):
        self.write_form(None)
        form_file = self.form / "form.4DForm"
        for name, args in (*((h, (self.form,)) for h in HELPERS),
                           ("form_layout_calc.py", ("--form", form_file))):
            with self.subTest(helper=name):
                result = self.run_helper(name, *args)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn("form root must be a JSON object", result.stderr)

    def test_shared_method_checks_events_on_each_object(self):
        methods = self.form / "ObjectMethods"
        methods.mkdir()
        (methods / "shared.4dm").write_text("", encoding="utf-8")
        for missing_first in (True, False):
            objects = [
                {"method": "ObjectMethods/shared.4dm"},
                {"method": "ObjectMethods/shared.4dm", "events": ["onClick"]},
            ]
            if not missing_first:
                objects.reverse()
            self.write_form({"pages": [{"objects": dict(zip(("a", "b"), objects))}]})
            result = self.run_helper("check_object_methods.py", self.form)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn('has no "events"', result.stdout)

    def test_documented_rules_uses_schema_date_and_time_formats(self):
        def check_formats(date_format, time_format):
            self.write_form({"menuBar": "Main", "pages": [{"objects": {
                "field": {"type": "input", "multiline": "automatic",
                          "dateFormat": date_format, "timeFormat": time_format}
            }}]})
            return self.run_helper("check_documented_rules.py", self.form)

        for date_format, time_format in (("iso8601", "hh_mm_ss"),
                                         ("shortCentury blankIfNull", "HH_MM blankIfNull")):
            with self.subTest(date_format=date_format, time_format=time_format):
                result = check_formats(date_format, time_format)
                self.assertEqual(result.returncode, 0, result.stderr or result.stdout)
        for date_format, time_format, invalid_key in (("ISO8601", "hh_mm_ss", "dateFormat"),
                                                      ("iso8601", "rfc822", "timeFormat")):
            with self.subTest(invalid_key=invalid_key):
                result = check_formats(date_format, time_format)
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertIn(invalid_key, result.stdout)

    def test_documented_rules_checks_same_named_objects_on_all_pages(self):
        for missing_first in (True, False):
            pages = [
                {"objects": {"field": {"type": "input"}}},
                {"objects": {"field": {"type": "input", "multiline": "automatic"}}},
            ]
            if not missing_first:
                pages.reverse()
            self.write_form({"menuBar": "Main", "pages": pages})
            result = self.run_helper("check_documented_rules.py", self.form)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn("input without", result.stdout)

    @unittest.skipIf(sys.platform == "win32", "the documented examples use a POSIX shell")
    def test_documented_commands_run_from_consumer_root(self):
        (self.root / ".agents").symlink_to(ROOT / "4d-skills", target_is_directory=True)
        documents = ((SKILL / "SKILL.md").read_text(encoding="utf-8"),
                     (SKILL / "references/layout.md").read_text(encoding="utf-8"))
        blocks = []
        for document in documents:
            blocks.extend(re.findall(r"```sh\n(.*?)\n\s*```", document, re.DOTALL))
        names = (*HELPERS, "form_layout_calc.py")
        for name in names:
            with self.subTest(helper=name):
                matches = [block for block in blocks if f"/{name}" in block]
                self.assertEqual(len(matches), 1)
                command = textwrap.dedent(matches[0]).replace("<Form>", "Example")
                result = subprocess.run(["sh", "-c", command], cwd=self.root,
                                        env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1"),
                                        capture_output=True, text=True)
                self.assertEqual(result.returncode, 0, result.stderr or result.stdout)

    @unittest.skipIf(sys.platform == "win32", "the documented examples use a POSIX shell")
    def test_other_documented_helper_paths_resolve_from_consumer_root(self):
        (self.root / ".agents").symlink_to(ROOT / "4d-skills", target_is_directory=True)
        paths = {
            "4dlocalise/SKILL.md": {
                "skills/4dlocalise/scripts/xliff_pair.py",
                "skills/4dlocalise/scripts/localise_form_json.py",
                "skills/4dlocalise/scripts/xliff_check.py",
            },
            "4dembeddings/SKILL.md": {"skills/4dembeddings/scripts/check_gguf.py"},
            "create-new-application-from-brief/references/validation-harness.md": {
                "skills/create-new-application-from-brief/scripts/validation_harness.py",
            },
            "4dcli/references/startup-method-patterns.md": {
                "skills/4dcli/scripts/flatten_screenshot.py",
            },
            "4dform/references/objects/button.md": {
                "skills/4dform/scripts/fake_buttons.py",
            },
        }
        for document, expected in paths.items():
            text = (ROOT / "4d-skills/skills" / document).read_text(encoding="utf-8")
            found = set(re.findall(r'python3 "\$SKILLSET/(skills/[^"]+\.py)"', text))
            self.assertTrue(expected <= found, document)
            for path in expected:
                with self.subTest(path=path):
                    result = subprocess.run(
                        ["sh", "-c", f'SKILLSET=".agents"; python3 "$SKILLSET/{path}" --help'],
                        cwd=self.root, env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1"),
                        capture_output=True, text=True)
                    self.assertEqual(result.returncode, 0, result.stderr)

    @unittest.skipIf(sys.platform == "win32", "the documented example uses a POSIX shell")
    @unittest.skipUnless(importlib.util.find_spec("jsonschema"), "jsonschema is not installed")
    def test_documented_draft4_fallback_rejects_invalid_forms(self):
        (self.root / ".agents").symlink_to(ROOT / "4d-skills", target_is_directory=True)
        document = (SKILL / "SKILL.md").read_text(encoding="utf-8")
        blocks = re.findall(r"```sh\n(.*?)\n\s*```", document, re.DOTALL)
        command = next(block for block in blocks if "from jsonschema import Draft4Validator" in block)
        sample = ROOT / "Project/Sources/Forms/DropdownExamples/form.4DForm"
        (self.form / "form.4DForm").write_text(sample.read_text(encoding="utf-8"), encoding="utf-8")
        for case in ("valid", "null-page", "non-object", "invalid-property"):
            with self.subTest(case=case):
                if case == "null-page":
                    self.write_form({"pages": [None, {"objects": {}}]})
                elif case == "non-object":
                    self.write_form(None)
                elif case == "invalid-property":
                    self.write_form({"menuBar": 12})
                result = subprocess.run(["sh", "-c", command], cwd=self.root,
                                        env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1"),
                                        capture_output=True, text=True)
                self.assertEqual(result.returncode == 0, case in ("valid", "null-page"), result.stderr)


if __name__ == "__main__":
    unittest.main()
