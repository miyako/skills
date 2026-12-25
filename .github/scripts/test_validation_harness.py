import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
HARNESS = ROOT / "4d-skills/skills/create-new-application-from-brief/scripts/validation_harness.py"


class ValidationHarnessTests(unittest.TestCase):
    def run_harness(self, work, gates):
        spec = work / "spec.json"
        spec.write_text(json.dumps({"gates": gates}), encoding="utf-8")
        return subprocess.run(
            [sys.executable, str(HARNESS), "--spec", str(spec), "--out", str(work / "out")],
            capture_output=True, text=True,
        )

    def test_existing_output_fails_before_running_and_preserves_evidence(self):
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            out = work / "out"
            out.mkdir()
            report = out / "validation-report.json"
            report.write_text("original", encoding="utf-8")
            marker = work / "executed"
            result = self.run_harness(work, [{
                "cmd": [sys.executable, "-c", f"open({str(marker)!r}, 'w').close()"]
            }])
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("fresh output directory", result.stderr)
            self.assertEqual(report.read_text(encoding="utf-8"), "original")
            self.assertFalse(marker.exists())

    def test_repeated_gate_names_keep_distinct_logs(self):
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            gates = [
                {"name": name, "cmd": [sys.executable, "-c", f"print({name!r})"]}
                for name in ("item", "item-1", "item")
            ]
            result = self.run_harness(work, gates)
            self.assertEqual(result.returncode, 0, result.stderr)
            report = json.loads((work / "out/validation-report.json").read_text())
            paths = [Path(gate["log"]) for gate in report["gates"]]
            self.assertEqual(len(set(paths)), 3)
            for path, gate in zip(paths, gates):
                self.assertIn(f"name: {gate['name']}\n", path.read_text())

    def test_invalid_later_gate_does_not_run_earlier_gate(self):
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            marker = work / "executed"
            result = self.run_harness(work, [
                {"cmd": [sys.executable, "-c", f"open({str(marker)!r}, 'w').close()"]},
                {"cmd": [sys.executable, "-c", "pass"], "expect_stdout": "["},
            ])
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("not a valid regular expression", result.stderr)
            self.assertFalse(marker.exists())
            self.assertFalse((work / "out").exists())


if __name__ == "__main__":
    unittest.main()
