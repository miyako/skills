import copy
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "merge_scrollable_area.py"
spec = importlib.util.spec_from_file_location("merge_scrollable_area", SCRIPT)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


def sample_form():
    return {
        "title": "Keep me",
        "editor": {"groups": {"Legacy": ["A", "B"]}, "views": {"View": {"keep": True}}},
        "pages": [None, {
            "objects": {
                "A": {
                    "type": "listbox", "top": 20, "left": 10, "width": 100, "height": 40,
                    "focusable": False,
                    "columns": [{"name": "colA", "dataSource": "<>a", "width": 10, "header": {"text": "A"}}],
                },
                "B": {
                    "type": "listbox", "top": 20, "left": 110, "width": 15, "height": 40,
                    "scrollbarVertical": True,
                    "columns": [{"name": "colB", "dataSource": "<>b", "width": 10}],
                },
                "Unrelated": {"type": "button", "text": "Keep", "method": "ObjectMethods/keep.4dm"},
            },
            "entryOrder": ["Unrelated", "A", "B"],
            "extra": {"unchanged": [1, 2]},
        }],
    }


class ScrollableAreaTests(unittest.TestCase):
    def test_project_and_table_forms_preserve_unrelated_content(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / "Sources"
            files = [root / "Forms/Example/form.4DForm", root / "TableForms/1/Input/form.4DForm"]
            original = sample_form()
            for path in files:
                path.parent.mkdir(parents=True)
                path.write_text(json.dumps(original), encoding="utf-8")
            plan = module.scan(root, None)
            self.assertEqual(len(plan["candidates"]), 2)
            self.assertEqual(plan["candidates"][0]["discardedProperties"], {"A": ["focusable"]})
            plan["candidates"][0]["approved"] = True
            result = module.apply(root, plan)
            self.assertEqual(result, {"applied": 1, "files": 1, "unapproved": 1})
            changed_path = root / plan["candidates"][0]["file"]
            untouched_path = next(p for p in files if p != changed_path)
            changed = json.loads(changed_path.read_text())
            self.assertEqual(json.loads(untouched_path.read_text()), original)
            self.assertEqual(changed["title"], original["title"])
            self.assertEqual(changed["editor"]["views"], original["editor"]["views"])
            self.assertEqual(changed["pages"][1]["extra"], original["pages"][1]["extra"])
            self.assertEqual(changed["pages"][1]["objects"]["Unrelated"], original["pages"][1]["objects"]["Unrelated"])
            box = changed["pages"][1]["objects"]["Legacy"]
            self.assertEqual((box["top"], box["left"], box["width"], box["height"]), (20, 10, 115, 40))
            self.assertEqual([x["width"] for x in box["columns"]], [100, 0])
            self.assertEqual(box["columns"][0]["dataSource"], "<>a")
            self.assertEqual(changed["pages"][1]["entryOrder"], ["Unrelated", "Legacy"])
            self.assertEqual(changed["editor"]["groups"], {})

    def test_ambiguous_and_behavioral_groups_are_skipped(self):
        variants = []
        form = sample_form()
        form["pages"].append({"objects": {"B": form["pages"][1]["objects"].pop("B")}})
        variants.append((form, "span multiple pages"))
        form = sample_form()
        form["pages"][1]["objects"]["A"]["method"] = "ObjectMethods/A.4dm"
        variants.append((form, "behavior or data binding"))
        form = sample_form()
        form["pages"][1]["objects"]["Legacy"] = {"type": "button"}
        variants.append((form, "already exists"))
        form = sample_form()
        form["pages"][1]["objects"]["Unrelated"]["name"] = "Legacy"
        variants.append((form, "already exists"))
        form = sample_form()
        form["editor"]["groups"]["Other"] = ["A", "Unrelated"]
        variants.append((form, "another group"))
        form = sample_form()
        form["pages"][1]["entryOrder"] = ["A", "Unrelated", "B"]
        variants.append((form, "entry order"))
        form = sample_form()
        form["pages"][1]["objects"]["B"]["scrollbarVertical"] = "unexpected"
        variants.append((form, "scrollbar"))
        form = sample_form()
        form["pages"][1]["objects"]["A"]["selectionMode"] = "multiple"
        variants.append((form, "selection mode"))
        form = sample_form()
        form["pages"][1]["objects"]["B"]["columns"][0]["name"] = "colA"
        variants.append((form, "duplicate column"))
        form = sample_form()
        form["pages"][1]["objects"]["B"]["left"] = 109
        variants.append((form, "overlapping"))
        form = sample_form()
        form["pages"][1]["entryOrder"] = ["A", "A"]
        variants.append((form, "entry order"))
        for form, reason in variants:
            with self.subTest(reason=reason):
                result, problem = module.candidate_for_group(form, "Legacy", ["A", "B"])
                self.assertIsNone(result)
                self.assertIn(reason, problem)

    def test_string_scrollbar_matches_legacy_bool_semantics(self):
        form = sample_form()
        form["pages"][1]["objects"]["B"]["scrollbarVertical"] = "visible"
        candidate, problem = module.candidate_for_group(form, "Legacy", ["A", "B"])
        self.assertIsNone(problem)
        self.assertEqual(candidate["replacement"]["columns"][1]["width"], 15)

    def test_preserves_bom_and_newline_convention(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / "Sources"
            path = root / "Forms/Example/form.4DForm"
            path.parent.mkdir(parents=True)
            path.write_bytes(b"\xef\xbb\xbf" + json.dumps(sample_form(), indent=2).replace("\n", "\r\n").encode())
            plan = module.scan(root, None)
            plan["candidates"][0]["approved"] = True
            module.apply(root, plan)
            result = path.read_bytes()
            self.assertTrue(result.startswith(b"\xef\xbb\xbf"))
            self.assertNotIn(b"\n", result.replace(b"\r\n", b""))

    def test_unmatched_log_and_stale_or_tampered_plan(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / "Sources"
            path = root / "Forms/Doc_Interface/form.4DForm"
            path.parent.mkdir(parents=True)
            form = sample_form()
            form["editor"]["groups"] = {}
            path.write_text(json.dumps(form), encoding="utf-8")
            log = Path(directory) / "log.json"
            log.write_text(json.dumps({"messages": [
                {"form": "Doc_Interface", "object": "KeyList", "message": "Listbox property 'Scrollable area compatibility mode' not supported.", "severity": "error"},
            ]}))
            plan = module.scan(root, log)
            self.assertEqual(plan["diagnostics"][0]["status"], "no supported group")
            self.assertEqual(plan["candidates"], [])
            form = sample_form()
            path.write_text(json.dumps(form))
            plan = module.scan(root, None)
            plan["candidates"][0]["approved"] = True
            tampered = copy.deepcopy(plan)
            tampered["candidates"][0]["replacement"]["width"] = 999
            with self.assertRaisesRegex(ValueError, "stale or modified"):
                module.apply(root, tampered)
            path.write_text(json.dumps({**form, "title": "changed"}))
            with self.assertRaisesRegex(ValueError, "stale or modified"):
                module.apply(root, plan)

    def test_apply_requires_explicit_confirmation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / "Sources"
            path = root / "Forms/Example/form.4DForm"
            path.parent.mkdir(parents=True)
            original = json.dumps(sample_form())
            path.write_text(original)
            plan = module.scan(root, None)
            plan["candidates"][0]["approved"] = True
            plan_path = Path(directory) / "plan.json"
            plan_path.write_text(json.dumps(plan))
            run = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--apply-reviewed", str(plan_path)],
                capture_output=True, text=True,
            )
            self.assertNotEqual(run.returncode, 0)
            self.assertEqual(path.read_text(), original)


if __name__ == "__main__":
    unittest.main()
