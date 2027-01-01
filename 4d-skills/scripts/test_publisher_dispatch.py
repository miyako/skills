import os
import subprocess
import tempfile
import unittest
from pathlib import Path

import yaml


ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = ROOT / ".github" / "workflows" / "skills-integrity.yml"


class PublisherDispatchTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        workflow = yaml.load(WORKFLOW.read_text(encoding="utf-8"), Loader=yaml.BaseLoader)
        cls.job = workflow["jobs"]["refresh-publisher-catalog"]
        cls.change_script = cls.job["steps"][1]["run"]
        cls.dispatch_script = cls.job["steps"][2]["run"]

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.repo = Path(self.temporary.name)
        self.git("init", "-q")
        self.git("config", "user.name", "Test")
        self.git("config", "user.email", "test@example.invalid")
        self.write("4d-skills/skills/example/SKILL.md", "old")
        self.git("add", ".")
        self.git("commit", "-qm", "before")
        self.before = self.git("rev-parse", "HEAD")

    def tearDown(self):
        self.temporary.cleanup()

    def git(self, *args):
        return subprocess.check_output(
            ["git", "-C", str(self.repo), *args], text=True
        ).strip()

    def write(self, name, content):
        path = self.repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")

    def check_change(self, name, delete=False):
        if delete:
            (self.repo / name).unlink()
        else:
            self.write(name, "updated")
        self.git("add", "-A")
        self.git("commit", "-qm", "after")
        return self.detect_change()

    def detect_change(self):
        output = self.repo / "output"
        env = dict(os.environ, BEFORE=self.before, AFTER=self.git("rev-parse", "HEAD"))
        env["GITHUB_OUTPUT"] = str(output)
        subprocess.run(
            ["bash", "-e", "-o", "pipefail", "-c", self.change_script],
            cwd=self.repo,
            env=env,
            check=True,
        )
        return output.read_text(encoding="utf-8").strip()

    def test_dispatch_only_runs_for_main_push_in_source_repository(self):
        condition = self.job["if"]
        self.assertIn("github.event_name == 'push'", condition)
        self.assertIn("github.ref == 'refs/heads/main'", condition)
        self.assertIn("github.repository == 'miyako/skills'", condition)
        self.assertEqual(self.job["steps"][2]["if"], "steps.changes.outputs.changed == 'true'")

    def test_skill_change_triggers(self):
        self.assertEqual(self.check_change("4d-skills/skills/example/SKILL.md"), "changed=true")

    def test_skill_deletion_triggers(self):
        self.assertEqual(
            self.check_change("4d-skills/skills/example/SKILL.md", delete=True), "changed=true"
        )

    def test_query_change_triggers(self):
        self.assertEqual(self.check_change("4d-skills/discovery/queries.json"), "changed=true")

    def test_generator_change_triggers(self):
        self.assertEqual(
            self.check_change("4d-skills/scripts/generate_ai_catalog.py"), "changed=true"
        )

    def test_unrelated_skill_file_does_not_trigger(self):
        self.assertEqual(self.check_change("4d-skills/skills/example/README.md"), "changed=false")

    def test_entire_multi_commit_push_is_compared(self):
        self.write("4d-skills/skills/example/SKILL.md", "updated")
        self.git("add", "-A")
        self.git("commit", "-qm", "skill change")
        self.write("4d-skills/skills/example/README.md", "updated")
        self.git("add", "-A")
        self.git("commit", "-qm", "unrelated change")
        self.assertEqual(self.detect_change(), "changed=true")

    def test_missing_previous_commit_triggers_conservatively(self):
        output = self.repo / "output"
        env = dict(
            os.environ,
            BEFORE="0" * 40,
            AFTER=self.before,
            GITHUB_OUTPUT=str(output),
        )
        subprocess.run(
            ["bash", "-e", "-o", "pipefail", "-c", self.change_script],
            cwd=self.repo,
            env=env,
            check=True,
            capture_output=True,
        )
        self.assertEqual(output.read_text(encoding="utf-8").strip(), "changed=true")

    def test_dispatch_requires_token_and_targets_site(self):
        env = dict(os.environ, GH_TOKEN="")
        missing = subprocess.run(
            ["bash", "-e", "-o", "pipefail", "-c", self.dispatch_script],
            env=env,
            capture_output=True,
            text=True,
        )
        self.assertNotEqual(missing.returncode, 0)
        self.assertIn("PUBLISHER_PAGES_DISPATCH_TOKEN", missing.stdout)
        gh = self.repo / "gh"
        gh.write_text("#!/bin/sh\nprintf '%s\\n' \"$*\"\n", encoding="utf-8")
        gh.chmod(0o755)
        env.update(GH_TOKEN="test-only", PATH=f"{self.repo}{os.pathsep}{os.environ['PATH']}")
        dispatched = subprocess.run(
            ["bash", "-e", "-o", "pipefail", "-c", self.dispatch_script],
            env=env,
            capture_output=True,
            text=True,
            check=True,
        )
        self.assertEqual(
            dispatched.stdout.strip(),
            "workflow run deploy.yml --repo miyako/miyako.github.io --ref master",
        )
        gh.write_text("#!/bin/sh\nexit 42\n", encoding="utf-8")
        failed = subprocess.run(
            ["bash", "-e", "-o", "pipefail", "-c", self.dispatch_script],
            env=env,
            capture_output=True,
        )
        self.assertEqual(failed.returncode, 42)


if __name__ == "__main__":
    unittest.main()
