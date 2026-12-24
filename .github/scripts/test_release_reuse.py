#!/usr/bin/env python3
"""Offline tests for release reuse keys, verification and workflow gates."""

import copy
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import yaml


sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location(
    "release_reuse", Path(__file__).with_name("release_reuse.py"),
)
reuse = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(reuse)


class KeyTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.workflow = yaml.safe_load((reuse.ROOT / ".github/workflows/release.yml").read_text())
        cls.original = reuse.make_manifest(workflow=cls.workflow)

    def changed(self, workflow):
        new = reuse.make_manifest(workflow=workflow)
        return {tool for tool in new["tools"]
                if new["tools"][tool]["key"] != self.original["tools"][tool]["key"]}

    def test_deterministic_and_complete_inventory(self):
        self.assertEqual(reuse.make_manifest(workflow=copy.deepcopy(self.workflow)), self.original)
        names = [name for entry in self.original["tools"].values() for name in entry["archives"]]
        self.assertEqual(len(names), len(set(names)))
        self.assertIn("fourdform-windows-arm64.zip", names)
        self.assertIn("xmllint-linux-x64.tar.xz", self.original["tools"]["xml"]["archives"])
        self.assertIn("xsltproc-linux-x64.tar.xz", self.original["tools"]["xml"]["archives"])
        self.assertIn("fmp2sqlite-windows-x64.tar.xz",
                      self.original["tools"]["fmptools"]["archives"])

    def test_recipe_and_toolchain_changes_are_per_tool(self):
        for field in ("steps", "env", "runs-on"):
            with self.subTest(field=field):
                workflow = copy.deepcopy(self.workflow)
                job = workflow["jobs"]["jq-macos"]
                if field == "steps":
                    job[field][0]["uses"] = "actions/checkout@different"
                elif field == "env":
                    job[field]["MACOSX_DEPLOYMENT_TARGET"] = "15.0"
                else:
                    job[field] = "macos-new"
                self.assertEqual(self.changed(workflow), {"jq"})

    def test_source_changes_and_shared_dependencies(self):
        original = reuse.git_object
        for source, expected in (
            ("vendor/dbf2json", {"dbf2json"}),
            ("vendor/libxml2", {"xml"}),
            ("vendor/yajl", {"fmptools"}),
            ("vendor/language-4dm-nova", {"tool4d-lsp-stdio"}),
        ):
            with self.subTest(source=source):
                with patch.object(reuse, "git_object", side_effect=lambda root, path:
                                  "changed" if path == source else original(root, path)):
                    self.assertEqual(self.changed(self.workflow), expected)

    def test_helpers_invalidate_consuming_tools(self):
        original = reuse.digest
        with patch.object(reuse, "digest", side_effect=lambda path:
                          "changed" if path.name == "notarize.py" else original(path)):
            self.assertEqual(self.changed(self.workflow), set(reuse.SOURCES))
        with patch.object(reuse, "digest", side_effect=lambda path:
                          "changed" if path.name == "provision_fourdform.py" else original(path)):
            self.assertEqual(self.changed(self.workflow), {"fourdform"})

    def test_release_orchestration_does_not_invalidate_recipes(self):
        workflow = copy.deepcopy(self.workflow)
        workflow["jobs"]["release"]["name"] = "Documentation-only orchestration name"
        workflow["name"] = "A renamed workflow"
        self.assertEqual(self.changed(workflow), set())
        for name, job in workflow["jobs"].items():
            if name not in reuse.ORCHESTRATION_JOBS:
                tool = reuse.tool_for_job(name)
                job["needs"] = ["plan"]
                job["if"] = "${{ fromJSON(needs.plan.outputs.build)['" + tool + "'] }}"
        self.assertEqual(self.changed(workflow), set())

    def test_unmapped_job_and_unsupported_expressions_fail(self):
        workflow = copy.deepcopy(self.workflow)
        workflow["jobs"]["newtool-linux"] = workflow["jobs"]["jq-linux"]
        with self.assertRaisesRegex(reuse.ReuseError, "Unmapped"):
            reuse.make_manifest(workflow=workflow)
        with self.assertRaisesRegex(reuse.ReuseError, "Unsupported archive expression"):
            reuse.expand("${{ inputs.tag }}.zip", {}, {})
        with self.assertRaisesRegex(reuse.ReuseError, "Cyclic"):
            reuse.expand("${{ env.A }}", {}, {"A": "${{ env.A }}"})

    def test_git_source_tree_and_gitlink_identities(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            def git(*args):
                return subprocess.run(["git", *args], cwd=root, check=True,
                                      capture_output=True, text=True).stdout.strip()
            git("init", "-q")
            (root / "source").mkdir()
            (root / "source/code").write_text("first")
            git("add", "source")
            git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.test",
                "commit", "-qm", "fixture")
            first = reuse.git_object(root, "source")
            commit = git("rev-parse", "HEAD")
            git("update-index", "--add", "--cacheinfo", f"160000,{commit},submodule")
            (root / "source/code").write_text("second")
            git("add", "source")
            git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.test",
                "commit", "-qm", "change")
            self.assertNotEqual(reuse.git_object(root, "source"), first)
            self.assertEqual(reuse.git_object(root, "submodule"), f"160000 commit {commit}")
            with self.assertRaisesRegex(reuse.ReuseError, "Missing"):
                reuse.git_object(root, "missing")

    def test_workflow_gates_before_matrix_and_allows_skipped_builds(self):
        jobs = self.workflow["jobs"]
        for name, job in jobs.items():
            if name in reuse.ORCHESTRATION_JOBS:
                continue
            tool = reuse.tool_for_job(name)
            self.assertEqual(job["needs"], ["plan"])
            self.assertEqual(job["if"],
                             "${{ fromJSON(needs.plan.outputs.build)['" + tool + "'] }}")
        self.assertEqual(set(jobs["release"]["needs"]), set(jobs) - {"release"})
        condition = jobs["release"]["if"]
        self.assertIn("always()", condition)
        self.assertIn("needs.plan.result == 'success'", condition)
        self.assertIn("!contains(needs.*.result, 'failure')", condition)
        self.assertIn("!contains(needs.*.result, 'cancelled')", condition)
        self.assertNotIn("'skipped'", condition)
        release_steps = jobs["release"]["steps"]
        download = next(step for step in release_steps
                        if step.get("uses", "").startswith("actions/download-artifact@"))
        self.assertFalse(download.get("with", {}).get("merge-multiple", False))
        upload = next(step for step in release_steps
                      if step.get("uses", "").startswith("softprops/action-gh-release@"))
        self.assertIn("artifacts/BUILD_KEYS.json", upload["with"]["files"])
        self.assertIn("artifacts/SHA256SUMS", upload["with"]["files"])
        self.assertEqual(upload["with"]["target_commitish"], "${{ github.sha }}")

    def test_actual_workflow_inventory_all_reused(self):
        manifest = self.original
        data = {
            name: name.encode() for entry in manifest["tools"].values()
            for name in entry["archives"]
        }
        data["BUILD_KEYS.json"] = json.dumps(manifest).encode()
        data["SHA256SUMS"] = "".join(
            f"{reuse.hashlib.sha256(content).hexdigest()}  {name}\n"
            for name, content in data.items() if reuse.ARCHIVE.fullmatch(name)
        ).encode()
        release = {"id": 42, "tag_name": "previous",
                   "assets": [{"name": name} for name in data]}
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            downloads = root / "downloads"
            downloads.mkdir()
            plan = reuse.plan_reuse(manifest, release, downloads / "release-plan",
                                    lambda asset, path: path.write_bytes(data[asset["name"]]))
            self.assertFalse(any(plan["build"].values()))
            (downloads / "release-plan/plan.json").write_text(json.dumps(plan))
            reuse.assemble(downloads, root / "release")
            self.assertEqual(set(reuse.checksums((root / "release/SHA256SUMS").read_text())),
                             set(plan["reused"]))
            for name in plan["reused"]:
                self.assertEqual((root / "release" / name).read_bytes(), data[name])


class ReuseTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.manifest = {"schema": reuse.SCHEMA, "commit": "fixture", "tools": {
            "jq": {"key": "a" * 64, "archives": ["jq-linux-x64.tar.xz", "jq-macos-x64.tar.xz"]},
            "xml": {"key": "b" * 64, "archives": ["xmllint-linux-x64.tar.xz",
                                                 "xsltproc-linux-x64.tar.xz"]},
        }}
        self.data = {name: name.encode() for entry in self.manifest["tools"].values()
                     for name in entry["archives"]}
        self.data["BUILD_KEYS.json"] = json.dumps(self.manifest).encode()
        self.refresh_checksums()
        self.release = {"id": 42, "tag_name": "v1", "assets": [
            {"name": name} for name in self.data
        ]}

    def refresh_checksums(self):
        self.data["SHA256SUMS"] = "".join(
            f"{reuse.hashlib.sha256(data).hexdigest()}  {name}\n"
            for name, data in self.data.items() if reuse.ARCHIVE.fullmatch(name)
        ).encode()

    def fetch(self, asset, path):
        path.write_bytes(self.data[asset["name"]])

    def plan(self, release=True):
        result = reuse.plan_reuse(self.manifest, self.release if release else None,
                                  self.root / "release-plan", self.fetch)
        (self.root / "release-plan/plan.json").write_text(json.dumps(result))
        return result

    def test_all_reused_and_assembled_without_repackaging(self):
        plan = self.plan()
        self.assertFalse(any(plan["build"].values()))
        reuse.assemble(self.root, self.root / "assembled")
        for name in plan["reused"]:
            self.assertEqual((self.root / "assembled" / name).read_bytes(), self.data[name])
        sums = reuse.checksums((self.root / "assembled/SHA256SUMS").read_text())
        self.assertEqual(sums, plan["reused"])
        manifest = json.loads((self.root / "assembled/BUILD_KEYS.json").read_text())
        self.assertEqual(manifest["reused_from"], {"id": 42, "tag": "v1"})

    def test_bootstrap_all_built_and_assembled(self):
        plan = self.plan(release=False)
        self.assertTrue(all(plan["build"].values()))
        fresh = self.root / "fresh-build"
        fresh.mkdir()
        for name in self.data:
            if reuse.ARCHIVE.fullmatch(name):
                (fresh / name).write_bytes(self.data[name])
        reuse.assemble(self.root, self.root / "assembled")

    def test_corrupt_or_missing_one_archive_rebuilds_entire_group(self):
        for failure in ("corrupt", "missing", "missing-checksum", "timeout"):
            with self.subTest(failure=failure):
                name = "jq-macos-x64.tar.xz"
                original_data = self.data.copy()
                original_assets = self.release["assets"][:]
                if failure == "corrupt":
                    self.data[name] = b"corrupt"
                elif failure == "missing":
                    self.release["assets"] = [a for a in original_assets if a["name"] != name]
                elif failure == "missing-checksum":
                    self.data["SHA256SUMS"] = b"\n".join(
                        line for line in self.data["SHA256SUMS"].splitlines()
                        if not line.endswith(name.encode())
                    ) + b"\n"
                def fetch(asset, path):
                    if failure == "timeout" and asset["name"] == name:
                        raise subprocess.TimeoutExpired("gh", 300)
                    self.fetch(asset, path)
                directory = self.root / failure
                plan = reuse.plan_reuse(self.manifest, self.release, directory, fetch)
                self.assertEqual(plan["build"], {"jq": True, "xml": False})
                self.assertFalse((directory / "jq-linux-x64.tar.xz").exists())
                self.assertEqual(set(plan["reused"]), set(self.manifest["tools"]["xml"]["archives"]))
                self.data = original_data
                self.release["assets"] = original_assets

    def test_changed_tool_mixed_release(self):
        old = copy.deepcopy(self.manifest)
        old["tools"]["jq"]["key"] = "c" * 64
        self.data["BUILD_KEYS.json"] = json.dumps(old).encode()
        plan = self.plan()
        self.assertEqual(plan["build"], {"jq": True, "xml": False})
        fresh = self.root / "jq-build"
        fresh.mkdir()
        for name in self.manifest["tools"]["jq"]["archives"]:
            (fresh / name).write_bytes(self.data[name])
        reuse.assemble(self.root, self.root / "assembled")

    def test_invalid_previous_metadata_falls_back_explicitly(self):
        for metadata in (b"{}", b"not JSON", b'{"schema":99}', b'{"schema":1,"tools":[]}'):
            self.data["BUILD_KEYS.json"] = metadata
            directory = self.root / str(len(list(self.root.iterdir())))
            plan = reuse.plan_reuse(self.manifest, self.release, directory, self.fetch)
            self.assertTrue(all(plan["build"].values()))
            self.assertIn("metadata not reusable", plan["reasons"]["jq"])

    def test_missing_manifest_or_duplicate_release_asset_falls_back(self):
        self.release["assets"] = [
            asset for asset in self.release["assets"] if asset["name"] != "BUILD_KEYS.json"
        ]
        plan = self.plan()
        self.assertTrue(all(plan["build"].values()))
        self.assertIn("Missing or duplicate", plan["reasons"]["jq"])

    def test_duplicate_archive_asset_rebuilds_only_its_group(self):
        self.release["assets"].append({"name": "jq-linux-x64.tar.xz"})
        plan = self.plan()
        self.assertEqual(plan["build"], {"jq": True, "xml": False})

    def test_download_checks_api_size_and_digest(self):
        asset = {"id": 42, "name": "fixture.zip", "size": 4,
                 "digest": "sha256:" + reuse.hashlib.sha256(b"data").hexdigest()}
        def run(args, **kwargs):
            self.assertEqual(args[2], "repos/owner/repo/releases/assets/42")
            self.assertIn("Accept: application/octet-stream", args)
            kwargs["stdout"].write(b"data")
            return subprocess.CompletedProcess(args, 0, stderr=b"")
        with patch.object(reuse.subprocess, "run", side_effect=run):
            reuse.fetch_asset("owner/repo", asset, self.root / "download")
            asset["size"] = 5
            with self.assertRaisesRegex(reuse.ReuseError, "Truncated"):
                reuse.fetch_asset("owner/repo", asset, self.root / "download")
            asset["size"], asset["digest"] = 4, "sha256:" + "a" * 64
            with self.assertRaisesRegex(reuse.ReuseError, "digest mismatch"):
                reuse.fetch_asset("owner/repo", asset, self.root / "download")

    def test_unsafe_duplicate_and_invalid_checksums_rejected(self):
        value = "a" * 64
        for text in (f"{value}  ../evil.zip\n", f"{value}  /evil.zip\n",
                     f"{value}  a.zip\n{value}  a.zip\n", "bad  a.zip\n", ""):
            with self.assertRaises(reuse.ReuseError):
                reuse.checksums(text)

    def test_final_missing_duplicate_and_mutated_reuse_rejected(self):
        self.plan()
        archive = self.root / "release-plan/jq-linux-x64.tar.xz"
        archive.write_bytes(b"changed")
        with self.assertRaisesRegex(reuse.ReuseError, "changed"):
            reuse.assemble(self.root, self.root / "assembled")
        archive.write_bytes(self.data[archive.name])
        duplicate = self.root / "duplicate"
        duplicate.mkdir()
        (duplicate / archive.name).write_bytes(self.data[archive.name])
        with self.assertRaisesRegex(reuse.ReuseError, "duplicate|origin"):
            reuse.assemble(self.root, self.root / "assembled")
        (duplicate / archive.name).unlink()
        archive.unlink()
        with self.assertRaisesRegex(reuse.ReuseError, "Incomplete release"):
            reuse.assemble(self.root, self.root / "assembled")

    def test_target_draft_and_prerelease_excluded(self):
        releases = [
            {"tag_name": tag, "draft": draft, "prerelease": pre, "published_at": time}
            for tag, draft, pre, time in (
                ("target", False, False, "2026-12-07"),
                ("draft", True, False, "2026-12-08"),
                ("beta", False, True, "2026-12-09"),
                ("old", False, False, "2026-12-01"),
                ("previous", False, False, "2026-12-06"),
            )
        ]
        with patch.object(reuse, "gh_json", return_value=[releases[:2], releases[2:]]):
            self.assertEqual(reuse.previous_release("owner/repo", "target")["tag_name"], "previous")

    def test_api_discovery_failure_is_explicit_not_a_rebuild_fallback(self):
        result = subprocess.CompletedProcess([], 1, stdout="", stderr="authentication required")
        with patch.object(reuse.subprocess, "run", return_value=result):
            with self.assertRaisesRegex(reuse.ReuseError, "GitHub API failed: authentication"):
                reuse.previous_release("owner/repo", "target")

    def test_force_bypasses_release_lookup(self):
        directory = self.root / "forced"
        with patch.object(sys, "argv", ["release_reuse.py", "plan", "--repo", "owner/repo",
                                      "--tag", "v2", "--force", "--directory", str(directory)]):
            with patch.object(reuse, "make_manifest", return_value=self.manifest):
                with patch.object(reuse, "previous_release") as lookup:
                    reuse.main()
                    lookup.assert_not_called()
        plan = json.loads((directory / "plan.json").read_text())
        self.assertTrue(all(plan["build"].values()))
        self.assertEqual(set(plan["reasons"].values()), {"Forced full rebuild"})


if __name__ == "__main__":
    unittest.main()
