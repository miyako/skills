import importlib.util
import os
import unittest
from pathlib import Path
import sys
import tempfile
import subprocess
from unittest import mock

SCRIPT = Path(__file__).with_name("skill_inventory.py")
SPEC = importlib.util.spec_from_file_location("skill_inventory", SCRIPT)
inventory_module = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(inventory_module)
sys.path.insert(0, str(SCRIPT.parent))
import skill_links
import skill_bundle
import io
import json
import hashlib
import posixpath
import re
from urllib.parse import unquote
import zipfile


class InventoryTests(unittest.TestCase):
    def test_inventory_contains_reciprocal_explicit_links_and_resources(self):
        data = inventory_module.inventory()
        skills = {skill["name"]: skill for skill in data["skills"]}
        self.assertEqual(len(skills), data["totals"]["skill_count"])
        self.assertIn("4dlang", skills["4dform"]["skills_linked_to"])
        self.assertIn("4dform", skills["4dlang"]["skills_linking_to"])
        self.assertIn("4dform", skills["4dcss"]["skills_linked_to"])
        self.assertTrue(any("formsSchema.json" in name
                            for name in skills["4dform"]["schemas_mentioned"]))
        self.assertTrue(any(item["path"].endswith("shared-desktop.md")
                            for item in skills["4dcli"]["references"]))
        self.assertTrue(any(item["path"].endswith("check_catalog_uuids.py")
                            for item in skills["4dcatalog"]["resources"]))
        self.assertTrue(all(skill["tokens"] is None for skill in skills.values()))

    def test_inventory_is_stable_without_source_changes(self):
        self.assertEqual(inventory_module.inventory(), inventory_module.inventory())

    def test_inventory_covers_tracked_files_and_generated_inventory(self):
        data = inventory_module.inventory()
        entries = {item["path"]: item for item in data["tracked_entries"]}
        self.assertEqual(entries["README.md"]["kind"], "file")
        self.assertEqual(entries["README.md"]["sha256"],
                         hashlib.sha256((inventory_module.ROOT / "README.md").read_bytes()).hexdigest())
        self.assertEqual(entries["docs/INVENTORY.json"]["kind"], "generated-inventory")
        self.assertNotIn("sha256", entries["docs/INVENTORY.json"])
        self.assertNotIn("index_object", entries["docs/INVENTORY.json"])
        self.assertTrue(any(item["kind"] == "submodule" for item in entries.values()))
        resources = next(skill["resources"] for skill in data["skills"]
                         if skill["name"] == "4denablebutton")
        self.assertTrue(any(item["path"].endswith("test_replace_enable_button.py")
                            for item in resources))

    @unittest.skipIf(sys.platform == "win32", "creating symlinks may require Windows privileges")
    def test_tracked_file_info_does_not_follow_symlinks(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "link").symlink_to("outside")
            link = inventory_module.tracked_file_info(root, "link", "120000", "abc")
            self.assertEqual((link["kind"], link["target"]), ("symlink", "outside"))
            missing = inventory_module.tracked_file_info(root, "missing", "100644", "def")
            self.assertEqual(missing["kind"], "missing")

    def test_tracked_entries_exclude_untracked_and_report_missing(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            (root / "tracked").write_text("contents")
            (root / "missing").write_text("removed later")
            subprocess.run(["git", "-C", str(root), "add", "tracked", "missing"], check=True)
            (root / "missing").unlink()
            (root / "untracked").write_text("not in index")
            entries = {item["path"]: item for item in inventory_module.tracked_entries(root)}
            self.assertEqual(set(entries), {"tracked", "missing"})
            self.assertEqual(entries["tracked"]["kind"], "file")
            self.assertEqual(entries["missing"]["kind"], "missing")

    def test_cli_process_guidance_does_not_use_pattern_kills(self):
        skill = inventory_module.SKILLS / "4dcli"
        texts = [(skill / "SKILL.md").read_text(encoding="utf-8"),
                 (skill / "references" / "bundled-startup-methods.md").read_text(encoding="utf-8")]
        for text in texts:
            self.assertNotIn("pkill -9 -f", text)
        self.assertIn("stop only verified processes started by this run", "\n".join(texts))

    def test_cli_routes_to_all_bundled_method_contracts(self):
        skill = inventory_module.SKILLS / "4dcli"
        entry = (skill / "SKILL.md").read_text(encoding="utf-8")
        reference = (skill / "references" / "bundled-startup-methods.md").read_text(encoding="utf-8")
        self.assertIn("references/bundled-startup-methods.md#contracts", entry)
        self.assertIn("references/bundled-startup-methods.md#installing-a-bundled-method", entry)
        self.assertIn("**Stop. Never overwrite.**", reference)
        assets = list((skill / "assets").glob("*.4dm"))
        self.assertEqual(len(assets), 8)
        for asset in assets:
            self.assertIn(asset.name, reference)

    @unittest.skipIf(sys.platform == "win32", "the documented example uses a POSIX shell")
    def test_cli_suite_example_rejects_partial_success(self):
        skill = (inventory_module.SKILLS / "4dcli" / "SKILL.md").read_text(encoding="utf-8")
        example = skill.split("LOG_DIR=$(mktemp -d", 1)[1].split("\n```", 1)[0]
        example = "LOG_DIR=$(mktemp -d" + example
        with tempfile.TemporaryDirectory() as directory:
            binary = Path(directory) / "mock-tool4d"
            binary.write_text('#!/bin/sh\nprintf "%s\\n" "$MOCK_OUTPUT"\nexit "$MOCK_STATUS"\n')
            binary.chmod(0o755)
            for output, status, expected in (
                ("PASS first case", "0", 1),
                ("TEST_ALL_PASSED", "1", 1),
                ("TEST_ALL_PASSED", "0", 0),
            ):
                with self.subTest(output=output, status=status):
                    environment = dict(os.environ, BIN=str(binary), TMPDIR=directory,
                                       MOCK_OUTPUT=output, MOCK_STATUS=status)
                    result = subprocess.run(["sh", "-c", example], env=environment,
                                            capture_output=True, text=True)
                    self.assertEqual(result.returncode, expected, result.stdout + result.stderr)

    def test_pilot_reading_guidance_allows_rechecking(self):
        cli = (inventory_module.SKILLS / "4dcli" / "SKILL.md").read_text(encoding="utf-8")
        form = (inventory_module.SKILLS / "4dform" / "SKILL.md").read_text(encoding="utf-8")
        router = (inventory_module.SKILLSET / "AGENTS.md").read_text(encoding="utf-8")
        self.assertNotIn("no task\nneeds more than three", cli)
        self.assertNotIn("Read each selected file **exactly once**", form)
        self.assertIn("Revisit", form)
        self.assertIn("reference needed for the task", router)
        self.assertNotIn("how many of its files a task may open", router)

    def test_language_lookup_routes_to_result_details(self):
        skill = inventory_module.SKILLS / "4dlang"
        entry = (skill / "SKILL.md").read_text(encoding="utf-8")
        reference = (skill / "references" / "lookup-result-details.md").read_text(encoding="utf-8")
        self.assertIn("`resultType`", entry)
        self.assertIn("explicit approval before replacing existing binaries", entry)
        self.assertIn("references/lookup-result-details.md#", entry)
        for detail in ("class-flooding cap", "instantiation.recipes[]",
                       "Dynamic pseudo-members", "Inherited member resolution"):
            self.assertIn(detail, reference)

    def test_project_token_audit_does_not_assume_new_tokens_are_wrong(self):
        project = (inventory_module.SKILLS / "4dproject" / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn("A new token may be valid", project)
        self.assertIn("does not establish that baseline tokens were correct", project)
        self.assertIn("Preserve the setting of an existing project", project)
        self.assertNotIn("Any token that appears only", project)

    def test_project_survey_preserves_existing_work(self):
        project = (inventory_module.SKILLS / "4dproject" / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn("preserve intended settings", project)
        self.assertIn("review the newly visible files", project)
        self.assertIn("obtain approval before\n  deleting work", project)

    def test_project_and_cli_do_not_assume_older_runtime_compatibility(self):
        project = (inventory_module.SKILLS / "4dproject" / "SKILL.md").read_text(encoding="utf-8")
        cli = (inventory_module.SKILLS / "4dcli" / "SKILL.md").read_text(encoding="utf-8")
        for text in (project, cli):
            self.assertNotIn("the reverse also works", text)
            self.assertIn("older build may be unable to open the project", text)

    def test_vector_demo_does_not_treat_one_match_as_index_proof(self):
        skill = (inventory_module.SKILLS / "demo-vector-search" / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn("not proof", skill)
        self.assertIn("Investigate differences, ties", skill)
        self.assertNotIn("Identical order = the index is fine", skill)

    def test_demo_localisation_preserves_form_class_instance_option(self):
        skill = (inventory_module.SKILLS / "demo-localise" / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn("pass an instance of the expected class", skill)
        self.assertNotIn("when `DIALOG` gets\n  an object", skill)
        self.assertIn("targets for the agreed languages", skill)

    def test_css_cross_references_include_important_exception(self):
        skillset = inventory_module.SKILLS
        button = (skillset / "4dform/references/objects/button.md").read_text(encoding="utf-8")
        dark = (skillset / "4dcss/references/dark-mode.md").read_text(encoding="utf-8")
        self.assertIn("specificity, including the `!important` exception", button)
        self.assertIn("over normal CSS", dark)

    def test_embeddings_lifecycle_does_not_stop_shared_service(self):
        skill = (inventory_module.SKILLS / "4dembeddings" / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn("readiness on a port does not prove ownership", skill)
        self.assertIn("Do not\n  terminate a pre-existing or shared service", skill)
        self.assertNotIn(".terminate()` if ready", skill)

    def test_token_consumers_require_mapping_verification(self):
        for name in ("4daikit", "4dmodernise", "4dlocalise"):
            with self.subTest(skill=name):
                text = (inventory_module.SKILLS / name / "SKILL.md").read_text(encoding="utf-8")
                self.assertIn("mapping verification", " ".join(text.split()))
                self.assertNotIn("unless the exact token already", text)

    def test_sample_data_generator_requires_disposable_authorized_target(self):
        skill = (inventory_module.SKILLS / "demo-sample-data" / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn("it drops records and resets sequence numbers", skill)
        self.assertIn("explicit approval", skill)
        self.assertIn("backups outside disposable worktrees", skill)
        self.assertIn("Do not invoke it automatically", " ".join(skill.split()))

    def test_cli_compile_example_uses_a_fresh_report_path(self):
        skill = (inventory_module.SKILLS / "4dcli" / "SKILL.md").read_text(encoding="utf-8")
        compile_section = skill.split("## Compile Check", 1)[1].split("## ", 1)[0]
        self.assertIn("fresh private scratch copy", compile_section)
        self.assertIn("`setText` overwrites it", compile_section)
        self.assertIn("inspect for a name collision", compile_section)

    def test_lsp_compile_fallback_does_not_kill_by_project_path(self):
        root = inventory_module.SKILLS / "4dlsp"
        skill = (root / "SKILL.md").read_text(encoding="utf-8")
        section = skill.split("### Compiling headless", 1)[1].split("\n## ", 1)[0]
        self.assertIn("references/compiled-mode-diagnostics.md#", section)
        reference = (root / "references/compiled-mode-diagnostics.md").read_text(encoding="utf-8")
        self.assertIn("stop only that\nowned process", reference)
        self.assertIn("never by project-path or process-name matching", reference)
        self.assertIn("negative control in a separate disposable copy", " ".join(reference.split()))

    @unittest.skipIf(sys.platform == "win32", "the documented example uses a POSIX shell")
    def test_glossary_search_treats_term_as_literal(self):
        skill = (inventory_module.SKILLS / "technote-apply-glossary" / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn("only to commit the existing glossary", skill)
        self.assertIn("do not edit it or other files", skill)
        example = skill.split("```sh\n", 1)[1].split("\n", 1)[0].strip()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "src").mkdir()
            (root / "figures").mkdir()
            (root / "src/ja.md").write_text("foo.bar\nfooXbar\n")
            (root / "figures/example.ja.txt").write_text("foo.bar\n")
            env = dict(os.environ, OLD="foo.bar", TGT="ja")
            result = subprocess.run(["sh", "-c", example], cwd=root, env=env,
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout.count("foo.bar"), 2)
            self.assertNotIn("fooXbar", result.stdout)

    @unittest.skipIf(sys.platform == "win32", "the documented example uses a POSIX shell")
    def test_technote_release_stops_after_tag_or_push_failure(self):
        skill = (inventory_module.SKILLS / "technote-release" / "SKILL.md").read_text(encoding="utf-8")
        command = skill.split("```sh\n")[2].split("\n   ```", 1)[0].replace("\n   ", "\n")
        self.assertIn('"$PDF" "$ZIP"', command)
        self.assertNotIn("build/*", command)
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            git = root / "git"
            git.write_text('#!/bin/sh\nprintf "git:%s\\n" "$1"\n'
                           'if [ "$1" = "$FAIL" ]; then exit 1; fi\n')
            git.chmod(0o755)
            gh = root / "gh"
            gh.write_text('#!/bin/sh\nprintf "gh\\n"\n')
            gh.chmod(0o755)
            for failure, expected in (("tag", ["git:tag"]),
                                      ("push", ["git:tag", "git:push"]),
                                      ("none", ["git:tag", "git:push", "gh"])):
                with self.subTest(failure=failure):
                    env = dict(os.environ, PATH=directory + os.pathsep + os.environ["PATH"],
                               FAIL=failure, TAG="1.0", COMMIT="abc", REMOTE="origin",
                               PDF="file.pdf", ZIP="file.zip", REPO="owner/repo", NOTES="notes")
                    result = subprocess.run(["sh", "-c", command], env=env,
                                            capture_output=True, text=True)
                    self.assertEqual(result.stdout.splitlines(), expected)
                    self.assertEqual(result.returncode, 0 if failure == "none" else 1)

    def test_form_round_trip_requires_preservation_check(self):
        form = (inventory_module.SKILLS / "4dform" / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn("This is not a\nguarantee for other forms", form)
        self.assertIn("if it differs, do not\nsilently rewrite the file", form)
        self.assertIn("five required checks", form)
        self.assertIn("Correct a\nverified schema gap separately", form)
        self.assertIn("an exit code of `0` alone can still accompany errors", form)

    def test_validation_commands_resolve_schemas_from_skillset(self):
        catalog = (inventory_module.SKILLS / "4dcatalog" / "SKILL.md").read_text(encoding="utf-8")
        form = (inventory_module.SKILLS / "4dform" / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn('"$SKILLSET/schemas/4dcatalog/base.dtd" "$CATALOG"', catalog)
        self.assertEqual(form.count('tools/4dform/boon "$SKILLSET/schemas/4dform/formsSchema.json" "$FORM"'), 2)
        self.assertNotIn("tools/4dform/boon schemas/", form)

    @unittest.skipIf(sys.platform == "win32", "the documented examples use a POSIX shell")
    def test_validation_examples_run_from_consumer_root(self):
        catalog = (inventory_module.SKILLS / "4dcatalog" / "SKILL.md").read_text(encoding="utf-8")
        form = (inventory_module.SKILLS / "4dform" / "SKILL.md").read_text(encoding="utf-8")
        catalog_command = catalog.split("```sh\nSKILLSET=", 1)[1].split("\n```", 1)[0]
        form_command = form.split("   ```sh\n   SKILLSET=", 1)[1].split("\n   ```", 1)[0]
        catalog_command = 'SKILLSET=' + catalog_command
        form_command = ('SKILLSET=' + form_command.replace("\n   ", "\n")
                        .replace("<FormName>", "Example"))
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / ".agents").symlink_to(inventory_module.SKILLSET, target_is_directory=True)
            for name, script in (
                ("4dcatalog/xmllint", '#!/bin/sh\ntest -f "$4" && test -f "$5"\n'),
                ("4dform/boon", '#!/bin/sh\ntest -f "$1" && test -f "$2"\n'),
            ):
                tool = root / "tools" / name
                tool.parent.mkdir(parents=True, exist_ok=True)
                tool.write_text(script)
                tool.chmod(0o755)
            for name in ("Project/Sources/catalog.4DCatalog",
                         "Project/Sources/Forms/Example/form.4DForm"):
                artifact = root / name
                artifact.parent.mkdir(parents=True, exist_ok=True)
                artifact.touch()
            for command in (catalog_command, form_command):
                result = subprocess.run(["sh", "-c", command], cwd=root,
                                        capture_output=True, text=True)
                self.assertEqual(result.returncode, 0, result.stderr)

    def test_form_skeleton_retains_bindings_and_authorized_window_checks(self):
        skill = inventory_module.SKILLS / "4dform"
        entry = (skill / "SKILL.md").read_text(encoding="utf-8")
        reference = (skill / "references" / "starting-skeleton.md").read_text(encoding="utf-8")
        self.assertIn("references/starting-skeleton.md", entry)
        self.assertIn("Form methods receive no parameters", entry)
        self.assertIn('"method": "ObjectMethods/myButton.4dm"', reference)
        self.assertIn("user authorizes a watched live test", reference)
        self.assertIn("real-window resizing as unverified", reference)

    def test_catalog_changes_and_visualization_preserve_existing_data(self):
        catalog = (inventory_module.SKILLS / "4dcatalog" / "SKILL.md").read_text(encoding="utf-8")
        visualization = (inventory_module.SKILLS / "4dcatalog" / "references"
                         / "visualizing.md").read_text(encoding="utf-8")
        deletion = catalog.split("### Deleting a table", 1)[1].split("### Deleting a field", 1)[0]
        self.assertIn("do not delete those fields or their data", deletion)
        self.assertIn("independent recoverable backup outside disposable worktrees", catalog)
        self.assertIn("references/visualizing.md", catalog)
        self.assertIn('-o "$DIAGRAM_DIR/catalog.html"', visualization)
        self.assertIn("This scheme is not globally unique", catalog)
        self.assertIn("not an exhaustive list", catalog)

    def test_existing_files_and_tool_installation_have_safety_gates(self):
        cli = (inventory_module.SKILLS / "4dcli" / "SKILL.md").read_text(encoding="utf-8")
        project = (inventory_module.SKILLS / "4dproject" / "SKILL.md").read_text(encoding="utf-8")
        tools = (inventory_module.SKILLS / "4dtools" / "SKILL.md").read_text(encoding="utf-8")
        self.assertNotIn("`git checkout` the data", cli)
        self.assertIn("approval before untracking", project)
        self.assertIn("must not be executed as written", tools)

    def test_tool_provisioning_keeps_release_and_source_build_gates(self):
        skill = inventory_module.SKILLS / "4dtools"
        tools = (skill / "SKILL.md").read_text(encoding="utf-8")
        security = tools.split("## Security", 1)[1]
        for separate_release in ("dependencies-cli", "4dcompile-errors", "fixerupper"):
            self.assertIn(separate_release, security)
        self.assertIn("Unsupported Windows architecture", tools)
        for anchor in ("fourdform", "4dcompile-errors", "dependencies-cli"):
            self.assertIn(f"references/tool-provisioning.md#{anchor}", tools)
        history = (skill / "references" / "historical-recipes.md").read_text(encoding="utf-8")
        self.assertIn("do not execute them as written", history)
        for reader in ("4ddbf", "4dparadox", "4dtps", "4dixf", "4dsqlite", "4djetdb"):
            content = (inventory_module.SKILLS / reader / "SKILL.md").read_text(encoding="utf-8")
            self.assertIn("explicit user authorization", content)

    def test_router_preserves_scratch_and_server_ownership(self):
        router = (inventory_module.SKILLSET / "AGENTS.md").read_text(encoding="utf-8")
        catalog = (inventory_module.SKILLS / "4dtools" / "references"
                   / "tool-catalog.md").read_text(encoding="utf-8")
        self.assertIn("skills/4dtools/references/tool-catalog.md", router)
        self.assertIn("never stop another session's server", router)
        self.assertIn("clean up only paths created for this task", router)
        for tool in ("dependencies-cli", "fourdform", "fmp2json", "sqlite2json"):
            self.assertIn(tool, catalog)

    def test_aikit_streaming_examples_flag_untrusted_html(self):
        reference = (inventory_module.SKILLS / "4daikit" / "references"
                     / "async-streaming.md").read_text(encoding="utf-8")
        self.assertIn("Do not treat model output as trusted HTML", reference)

    def test_aikit_distinguishes_wire_content_and_text_accessor(self):
        skill = (inventory_module.SKILLS / "4daikit" / "SKILL.md").read_text(encoding="utf-8")
        reference = (inventory_module.SKILLS / "4daikit" / "references"
                     / "async-streaming.md").read_text(encoding="utf-8")
        for content in (skill, reference):
            self.assertIn("delta.text", content)
            self.assertIn("delta.content", content)
            self.assertIn("version", content.lower())
        self.assertIn("computed", skill)
        self.assertIn("not a JSON", reference)

    def test_host_mcp_routing_requires_user_request(self):
        router = (inventory_module.SKILLSET / "AGENTS.md").read_text(encoding="utf-8")
        skill = (inventory_module.SKILLS / "4dlsp" / "SKILL.md").read_text(encoding="utf-8")
        reference = (inventory_module.SKILLS / "4dlsp" / "references"
                     / "host-mcp.md").read_text(encoding="utf-8")
        managed = (inventory_module.SKILLS / "4dlsp" / "references"
                   / "self-managed-lsp.md").read_text(encoding="utf-8")
        self.assertIn("skills/4dlsp/references/host-mcp.md", router)
        self.assertIn("references/host-mcp.md", skill)
        self.assertIn("Never suggest", reference)
        self.assertIn("independently requests", reference)
        self.assertIn("Never suggest host registration", router)
        self.assertIn("--foreground", reference)
        self.assertIn("never suggest host registration", managed)
        self.assertIn("never stop a server started by\nanother session", managed)

    def test_lsp_documented_offset_counts_utf16_units(self):
        skill = (inventory_module.SKILLS / "4dlsp" / "SKILL.md").read_text(encoding="utf-8")
        command = re.search(r'^python3 -c "(.+)"$', skill, re.MULTILINE).group(1)
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / "method.4dm"
            source.write_text("😀Count tables\n", encoding="utf-8")
            command = command.replace("Sources/Methods/myMethod.4dm", str(source)).replace("[LINE]", "[0]")
            result = subprocess.run([sys.executable, "-c", command], check=True,
                                    capture_output=True, text=True)
            self.assertEqual(result.stdout.strip(), "2")

    def test_language_pitfalls_guard_destructive_cleanup(self):
        reference = (inventory_module.SKILLS / "4dlang" / "references"
                     / "pitfalls.md").read_text(encoding="utf-8")
        self.assertIn("Stop only a process started by this run", reference)
        self.assertIn("disposable scratch directory owned by this run", reference)

    def test_oop_example_verification_is_scoped(self):
        skill = (inventory_module.SKILLS / "4dlang" / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn("unverified documentation\nexamples can appear in `alternates`", skill)
        self.assertIn("inspect each example's verification metadata", skill)

    def test_link_cycles_and_missing_targets_are_distinct(self):
        data = {"skills": [
            {"name": "a", "skills_linked_to": ["b"], "missing_explicit_skill_links": []},
            {"name": "b", "skills_linked_to": ["a"], "missing_explicit_skill_links": ["missing"]},
            {"name": "c", "skills_linked_to": [], "missing_explicit_skill_links": []},
        ]}
        result = skill_links.report(data)
        self.assertEqual(result["mutually_reachable_groups"], [["a", "b"]])
        self.assertEqual(result["missing"], {"b": ["missing"]})

    def test_link_check_fails_for_inventory_missing_targets(self):
        data = {"skills": [
            {"name": "a", "skills_linked_to": [], "missing_explicit_skill_links": ["absent"]}
        ]}
        with mock.patch.object(skill_links, "inventory", return_value=data), \
                mock.patch.object(sys, "argv", ["skill_links.py", "--check"]), \
                mock.patch("sys.stdout", new_callable=io.StringIO):
            self.assertEqual(skill_links.main(), 1)

    def test_inventory_and_link_report_detect_missing_skill(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            skillset = root / "4d-skills"
            entry = skillset / "skills" / "example" / "SKILL.md"
            entry.parent.mkdir(parents=True)
            entry.write_text("---\nname: example\ndescription: Example\n---\n"
                             "See `skills/absent/SKILL.md`.\n", encoding="utf-8")
            (skillset / "AGENTS.md").write_text("# Router\n", encoding="utf-8")
            subprocess.run(["git", "-C", str(root), "add", "4d-skills"], check=True)
            subprocess.run(["git", "-C", str(root), "-c", "user.name=Test",
                            "-c", "user.email=test@example.invalid", "commit",
                            "-qm", "fixture"], check=True)
            with mock.patch.object(inventory_module, "ROOT", root), \
                    mock.patch.object(inventory_module, "SKILLSET", skillset), \
                    mock.patch.object(inventory_module, "SKILLS", skillset / "skills"):
                self.assertEqual(skill_links.report(inventory_module.inventory())["missing"],
                                 {"example": ["absent"]})

    def test_committed_bundle_is_reproducible_and_has_provenance(self):
        first = skill_bundle.build("HEAD")
        self.assertEqual(first, skill_bundle.build("HEAD"))
        with zipfile.ZipFile(io.BytesIO(first)) as archive:
            manifest = json.loads(archive.read("MANIFEST.json"))
            self.assertEqual(len(manifest["source_revision"]), 40)
            self.assertIn("4dform", manifest["skills"])
            self.assertIn("schemas/4dform/formsSchema.json", archive.namelist())
            entry = next(item for item in manifest["files"] if item["path"] == "AGENTS.md")
            self.assertEqual(entry["bytes"], len(archive.read("AGENTS.md")))
            self.assertEqual(entry["sha256"], hashlib.sha256(archive.read("AGENTS.md")).hexdigest())

    def test_profile_bundle_uses_selected_commit_not_worktree(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            profiles = root / ".github/skills/bundles.json"
            profiles.parent.mkdir(parents=True)
            router = root / "4d-skills/AGENTS.md"
            router.parent.mkdir(parents=True)
            router.write_text("# Router\n", encoding="utf-8")
            for name in ("alpha", "beta"):
                entry = root / "4d-skills/skills" / name / "SKILL.md"
                entry.parent.mkdir(parents=True)
                entry.write_text(f"# {name}\n", encoding="utf-8")

            def commit():
                subprocess.run(["git", "-C", str(root), "add", "-A"], check=True)
                subprocess.run(["git", "-C", str(root), "-c", "user.name=Test",
                                "-c", "user.email=test@example.invalid", "commit",
                                "-qm", "fixture"], check=True)
                return subprocess.check_output(
                    ["git", "-C", str(root), "rev-parse", "HEAD"], text=True).strip()

            profiles.write_text('{"task":["alpha"]}', encoding="utf-8")
            first = commit()
            profiles.write_text('{"task":["beta"]}', encoding="utf-8")
            second = commit()
            profiles.write_text('{"task":["missing"]}', encoding="utf-8")
            with mock.patch.object(skill_bundle, "ROOT", root):
                old_bundle = skill_bundle.build(first, "task")
                self.assertEqual(old_bundle, skill_bundle.build(first, "task"))
                for revision, expected in ((first, "alpha"), (second, "beta")):
                    with zipfile.ZipFile(io.BytesIO(skill_bundle.build(revision, "task"))) as archive:
                        manifest = json.loads(archive.read("MANIFEST.json"))
                        self.assertEqual(manifest["skills"], [expected])
                        self.assertEqual(manifest["configuration"]["roots"], [expected])
                        self.assertEqual(manifest["configuration"]["profile_source"],
                                         f"{revision}:.github/skills/bundles.json")
                profiles.unlink()
                missing = commit()
                profiles.write_text('{"task":["alpha"]}', encoding="utf-8")
                with self.assertRaisesRegex(ValueError, "cannot read .github/skills/bundles.json"):
                    skill_bundle.build(missing, "task")

    def test_task_bundles_keep_internal_markdown_links(self):
        profiles = json.loads(subprocess.check_output(
            ["git", "-C", str(skill_bundle.ROOT), "show",
             f"HEAD:{skill_bundle.PROFILE_PATH}"]))
        with zipfile.ZipFile(io.BytesIO(skill_bundle.build("HEAD"))) as full:
            canonical = {name: full.read(name) for name in full.namelist()
                         if name.startswith(("skills/", "schemas/"))}
            total_skills = len(json.loads(full.read("MANIFEST.json"))["skills"])
        for profile in profiles:
            with self.subTest(profile=profile):
                first = skill_bundle.build("HEAD", profile)
                self.assertEqual(first, skill_bundle.build("HEAD", profile))
                with zipfile.ZipFile(io.BytesIO(first)) as archive:
                    names = set(archive.namelist())
                    manifest = json.loads(archive.read("MANIFEST.json"))
                    self.assertTrue(set(profiles[profile]) <= set(manifest["skills"]))
                    self.assertLess(len(manifest["skills"]), total_skills)
                    for skill in manifest["skills"]:
                        self.assertTrue(set(manifest["explicit_skill_links"][skill])
                                        <= set(manifest["skills"]))
                    expected = {name for name in canonical
                                if name.startswith("schemas/")
                                or name.split("/")[1] in manifest["skills"]}
                    actual = {name for name in names if name.startswith(("skills/", "schemas/"))}
                    self.assertEqual(expected, actual)
                    for name in expected:
                        self.assertEqual(canonical[name], archive.read(name), name)
                    for name in sorted(n for n in names if n.endswith(".md")):
                        fenced = False
                        for line in archive.read(name).decode("utf-8").splitlines():
                            if line.lstrip().startswith(("```", "~~~")):
                                fenced = not fenced
                            if fenced:
                                continue
                            for target in re.findall(r"(?<!!)\[[^\]]*\]\(([^)\s]+)", line):
                                if re.match(r"^[a-z][a-z0-9+.-]*:", target) or target.startswith("#"):
                                    continue
                                path = unquote(target.split("#", 1)[0])
                                resolved = posixpath.normpath(posixpath.join(posixpath.dirname(name), path))
                                self.assertTrue(resolved in names or any(
                                    item.startswith(resolved.rstrip("/") + "/") for item in names),
                                    f"{profile}: {name} -> {target}")
                            for target in re.findall(r"`((?:skills|schemas)/[^`\s]+)`", line):
                                if any(char in target for char in "<>{}*?$|"):
                                    continue
                                target = target.rstrip(".,:;)")
                                self.assertTrue(target in names or any(
                                    item.startswith(target.rstrip("/") + "/") for item in names),
                                    f"{profile}: {name} -> {target}")

    def test_reference_tool_is_in_task_bundles_but_binary_is_not(self):
        for profile in ("forms", "language", "database"):
            with self.subTest(profile=profile):
                with zipfile.ZipFile(
                    io.BytesIO(skill_bundle.build("HEAD", profile))
                ) as archive:
                    names = set(archive.namelist())
                    manifest = json.loads(archive.read("MANIFEST.json"))
                    self.assertIn("4dtools", manifest["skills"])
                    self.assertIn("skills/4dtools/scripts/provision_4dref.py", names)
                    self.assertIn("skills/4dtools/scripts/4dref-release.json", names)
                    self.assertFalse(any(name.startswith("tools/4dref/") for name in names))


if __name__ == "__main__":
    unittest.main()
