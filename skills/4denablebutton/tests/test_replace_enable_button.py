import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "replace_enable_button.py"
spec = importlib.util.spec_from_file_location("replace_enable_button", SCRIPT)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class ButtonReplacementTests(unittest.TestCase):
    def test_scans_real_calls_but_not_comments_or_strings(self):
        text = (
            '// _O_ENABLE BUTTON(<>ignored)\n'
            '$s:="_O_DISABLE BUTTON(<>ignored)"\n'
            '/* _O_ENABLE BUTTON(<>ignored) */\n'
            '_O_ENABLE BUTTON (<>bEdit)\n'
            '_O_DISABLE BUTTON:C193(*; "My button") // keep\n'
            'ENABLE BUTTON:C192($button)\n'
            'DISABLE BUTTON:C193(<>button)\n'
            '_O_DISABLE BUTTON(<>a) : _O_ENABLE BUTTON(<>b)\n'
        )
        candidates, skipped = module.scan_text(text, "method.4dm")
        self.assertEqual(len(candidates), 6)
        self.assertFalse(skipped)
        self.assertEqual(
            [c["replacement"] for c in candidates],
            ['OBJECT SET ENABLED(<>bEdit; True)',
             'OBJECT SET ENABLED(*; "My button"; False)',
             'OBJECT SET ENABLED($button; True)',
             'OBJECT SET ENABLED(<>button; False)',
             'OBJECT SET ENABLED(<>a; False)',
             'OBJECT SET ENABLED(<>b; True)'],
        )

    def test_skips_ambiguous_syntax_and_wrong_command_number(self):
        text = (
            '_O_ENABLE BUTTON(*; $dynamicName)\n'
            '_O_DISABLE BUTTON($arr{1})\n'
            '_O_ENABLE BUTTON:C193(<>button)\n'
            '_O_DISABLE BUTTON(\n<>button)\n'
            'ACTIVER BOUTON:C192(<>button)\n'
            '_O_ENABLE BUTTON\n'
        )
        candidates, skipped = module.scan_text(text, "method.4dm")
        self.assertEqual(candidates, [])
        self.assertEqual(len(skipped), 6)
        self.assertEqual(skipped[2]["reason"], "command name and numeric identifier disagree")

    def test_bare_spelling_is_reported_for_identity_review(self):
        text = 'DISABLE BUTTON(*; "name")\nENABLE BUTTON($button)\n'
        candidates, skipped = module.scan_text(text, "method.4dm")
        self.assertEqual(candidates, [])
        self.assertEqual(len(skipped), 2)
        self.assertTrue(all("project method" in item["reason"] for item in skipped))

    def test_reports_unterminated_strings_and_comments(self):
        for text, reason in [
            ('"unfinished', "unterminated string"),
            ('/* unfinished', "unterminated block comment"),
            ('_O_DISABLE BUTTON(*; "unfinished', "unterminated or commented argument"),
        ]:
            candidates, skipped = module.scan_text(text, "method.4dm")
            self.assertEqual(candidates, [])
            self.assertEqual(skipped[0]["reason"], reason)

    def test_only_approved_occurrences_change_and_stale_plan_fails(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / "Sources"
            root.mkdir()
            path = root / "method.4dm"
            original = '_O_ENABLE BUTTON(<>a)\n_O_DISABLE BUTTON(<>b)\n'
            path.write_text(original)
            plan = module.make_plan(root)
            self.assertEqual(path.read_text(), original)
            plan["candidates"][0]["approved"] = True
            result = module.apply_plan(root, plan)
            self.assertEqual(result["applied"], 1)
            self.assertEqual(path.read_text(), 'OBJECT SET ENABLED(<>a; True)\n_O_DISABLE BUTTON(<>b)\n')
            plan["candidates"][1]["approved"] = True
            with self.assertRaisesRegex(ValueError, "stale or modified"):
                module.apply_plan(root, plan)

    def test_tampering_and_missing_confirmation_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / "Sources"
            root.mkdir()
            path = root / "method.4dm"
            original = '_O_DISABLE BUTTON(<>a)\n'
            path.write_text(original)
            plan = module.make_plan(root)
            plan["candidates"][0]["approved"] = True
            plan["candidates"][0]["replacement"] = "unexpected"
            plan_path = Path(directory) / "reviewed.json"
            plan_path.write_text(json.dumps(plan))
            run = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--apply-reviewed", str(plan_path)],
                capture_output=True, text=True,
            )
            self.assertNotEqual(run.returncode, 0)
            with self.assertRaisesRegex(ValueError, "stale or modified"):
                module.apply_plan(root, plan)
            self.assertEqual(path.read_text(), original)


if __name__ == "__main__":
    unittest.main()
