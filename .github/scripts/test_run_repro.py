import os
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "4d-skills/skills/4dbugreport/scripts/run_repro.py"


@unittest.skipIf(os.name == "nt", "the fake 4D executable uses a POSIX shell")
class ReproRunnerTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.project_dir = self.root / "Repro"
        project = self.project_dir / "Project"
        sources = project / "Sources"
        sources.mkdir(parents=True)
        (sources / "dependencies.json").write_text('{"version":2100,"dependencies":{}}')
        self.project = project / "Repro.4DProject"
        self.project.write_text("{}")
        (self.project_dir / "repro-results.tsv").write_text("original")
        self.app = self.root / "fake-4d"
        self.app.write_text(
            "#!/bin/sh\n"
            'for arg do case "$arg" in --project=*) project=${arg#--project=};; esac; done\n'
            'root=$(dirname "$(dirname "$project")")\n'
            'test ! -e "$root/Project/Sources/mutated" || exit 5\n'
            'printf changed > "$root/Project/Sources/mutated"\n'
            'printf replaced > "$root/repro-results.tsv"\n'
            'if test -n "${FAKE_MARKER:-}"; then printf started > "$FAKE_MARKER"; fi\n'
            'if test -n "${FAKE_STDERR:-}"; then printf "%s\\n" "$FAKE_STDERR" >&2; fi\n'
            'if test "${FAKE_INCOMPLETE:-0}" = 1; then printf "REPRO-BEGIN\\n4D build 1\\nREPRO-END\\n"; exit 0; fi\n'
            'printf "REPRO-BEGIN\\n4D build 1\\nresult\\tcase\\texpected\\tactual\\nok\\tcase\\t1\\t1\\n%s\\nREPRO-END\\n" "${FAKE_SUMMARY:-0 wrong of 1}"\n'
            'exit "${FAKE_EXIT:-0}"\n')
        self.app.chmod(0o755)
        self.out = self.root / "output"

    def run_repro(self, *additional, environment=None):
        return subprocess.run(
            [sys.executable, str(SCRIPT), "--project", str(self.project),
             "--app", str(self.app), "--out", str(self.out), *additional],
            env=dict(os.environ, **(environment or {})), capture_output=True, text=True)

    def test_runs_each_build_on_a_fresh_copy_and_packages_snapshot(self):
        result = self.run_repro("--app", str(self.app))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.project_dir / "repro-results.tsv").read_text(), "original")
        self.assertFalse((self.project_dir / "Project/Sources/mutated").exists())
        self.assertTrue((self.out / "results-run-001.tsv").is_file())
        self.assertTrue((self.out / "results-run-002.tsv").is_file())
        with zipfile.ZipFile(self.out / "Repro-repro.zip") as archive:
            names = archive.namelist()
        self.assertIn("Repro/Project/Repro.4DProject", names)
        self.assertNotIn("Repro/Project/Sources/mutated", names)
        self.assertNotIn("Repro/repro-results.tsv", names)

    def test_existing_output_directory_is_never_overwritten(self):
        self.out.mkdir()
        existing = self.out / "environment.md"
        existing.write_text("keep")
        marker = self.root / "started"
        result = self.run_repro(environment={"FAKE_MARKER": str(marker)})
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("output directory already exists", result.stderr)
        self.assertEqual(existing.read_text(), "keep")
        self.assertEqual((self.project_dir / "repro-results.tsv").read_text(), "original")
        self.assertFalse(marker.exists())

    def test_symlinked_project_content_is_rejected(self):
        (self.project_dir / "link").symlink_to(self.root)
        result = self.run_repro()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("project contains a symlink", result.stderr)
        self.assertFalse(self.out.exists())

    def test_markers_do_not_hide_nonzero_exit(self):
        result = self.run_repro(environment={"FAKE_EXIT": "3"})
        self.assertEqual(result.returncode, 1)
        self.assertIn("exited with status 3", result.stderr)
        self.assertFalse((self.out / "results-run-001.tsv").exists())
        self.assertIn("REPRO-BEGIN", (self.out / "diagnostics-run-001.txt").read_text())

    def test_incomplete_report_is_not_success(self):
        result = self.run_repro(environment={"FAKE_INCOMPLETE": "1"})
        self.assertEqual(result.returncode, 1)
        self.assertIn("incomplete reproduction results", result.stderr)
        self.assertFalse((self.out / "results-run-001.tsv").exists())

    def test_inconsistent_case_count_is_not_success(self):
        result = self.run_repro(environment={"FAKE_SUMMARY": "0 wrong of 2"})
        self.assertEqual(result.returncode, 1)
        self.assertIn("incomplete or inconsistent", result.stderr)
        self.assertFalse((self.out / "results-run-001.tsv").exists())

    def test_stderr_is_preserved_locally_but_not_packaged(self):
        result = self.run_repro(environment={"FAKE_STDERR": "needs review"})
        self.assertEqual(result.returncode, 0, result.stderr)
        diagnostic = self.out / "diagnostics-run-001.txt"
        self.assertEqual(diagnostic.read_text().strip(), "needs review")
        with zipfile.ZipFile(self.out / "Repro-repro.zip") as archive:
            self.assertNotIn(diagnostic.name, archive.namelist())

    def test_report_attachment_does_not_collide_with_project_files(self):
        project_dir = self.root / "report"
        self.project_dir.rename(project_dir)
        self.project = project_dir / "Project/Repro.4DProject"
        (project_dir / "incident.md").write_text("project file")
        report = self.root / "incident.md"
        report.write_text("attached report")
        result = self.run_repro("--report", str(report))
        self.assertEqual(result.returncode, 0, result.stderr)
        with zipfile.ZipFile(self.out / "report-repro.zip") as archive:
            names = archive.namelist()
            self.assertEqual(len(names), len(set(name.casefold() for name in names)))
            self.assertEqual(archive.read("report/incident.md"), b"project file")
            self.assertEqual(archive.read("report-attachment/incident.md"), b"attached report")


if __name__ == "__main__":
    unittest.main()
