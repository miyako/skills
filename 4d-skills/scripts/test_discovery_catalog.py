import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location(
    "generate_ai_catalog", SCRIPT_DIR / "generate_ai_catalog.py"
)
generator = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(generator)
VALIDATOR_SPEC = importlib.util.spec_from_file_location(
    "validate_ai_catalog", SCRIPT_DIR / "validate_ai_catalog.py"
)
validator = importlib.util.module_from_spec(VALIDATOR_SPEC)
VALIDATOR_SPEC.loader.exec_module(validator)


class DiscoveryCatalogTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name) / "repo" / "4d-skills"
        (self.root / "skills").mkdir(parents=True)
        (self.root / "discovery").mkdir()
        (self.root / "discovery" / "queries.json").write_text("{}\n", encoding="utf-8")

    def tearDown(self):
        self.temporary.cleanup()

    def write_skill(self, directory, frontmatter):
        path = self.root / "skills" / directory / "SKILL.md"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(f"---\n{frontmatter}\n---\n\nSkill body.\n", encoding="utf-8")
        return path

    def test_single_line_description(self):
        self.write_skill("single", 'name: single\ndescription: A single line.')
        entry = generator.build_catalog(self.root)["entries"][0]
        self.assertEqual(entry["description"], "A single line.")

    def test_folded_multiline_description(self):
        self.write_skill(
            "folded",
            "name: folded\ndescription: >-\n  First line\n  folded into one\n  description.",
        )
        entry = generator.build_catalog(self.root)["entries"][0]
        self.assertEqual(entry["description"], "First line folded into one description.")

    def test_literal_multiline_description(self):
        self.write_skill(
            "literal",
            "name: literal\ndescription: |-\n  First line\n  remains separate.",
        )
        entry = generator.build_catalog(self.root)["entries"][0]
        self.assertEqual(entry["description"], "First line\nremains separate.")

    def test_custom_representative_queries(self):
        self.write_skill("custom", "name: custom\ndescription: Custom discovery.")
        expected = ["How do I use custom?", "Help me with custom discovery."]
        (self.root / "discovery" / "queries.json").write_text(
            json.dumps({"custom": expected}), encoding="utf-8"
        )
        self.assertEqual(
            generator.build_catalog(self.root)["entries"][0]["representativeQueries"],
            expected,
        )

    def test_missing_override_uses_fallback_queries(self):
        self.write_skill("new-skill", "name: new-skill\ndescription: Review 4D source.")
        queries = generator.build_catalog(self.root)["entries"][0]["representativeQueries"]
        self.assertEqual(
            queries,
            [
                "How do I use new skill?",
                "I need help with Review 4D source.",
            ],
        )

    def test_missing_name_fails(self):
        self.write_skill("missing-name", "description: A description.")
        with self.assertRaisesRegex(generator.CatalogError, "invalid skill name"):
            generator.build_catalog(self.root)

    def test_missing_description_fails(self):
        self.write_skill("missing-description", "name: missing-description")
        with self.assertRaisesRegex(generator.CatalogError, "description"):
            generator.build_catalog(self.root)

    def test_directory_name_mismatch_fails(self):
        self.write_skill("folder", "name: other\ndescription: A description.")
        with self.assertRaisesRegex(generator.CatalogError, "does not match directory"):
            generator.build_catalog(self.root)

    def test_duplicate_skill_names_fail(self):
        self.write_skill("one", "name: shared\ndescription: One.")
        self.write_skill("two", "name: shared\ndescription: Two.")
        with self.assertRaisesRegex(generator.CatalogError, "duplicate skill name"):
            generator.build_catalog(self.root)

    def test_unknown_query_override_fails(self):
        self.write_skill("known", "name: known\ndescription: Known skill.")
        (self.root / "discovery" / "queries.json").write_text(
            json.dumps({"missing": ["First query.", "Second query."]}), encoding="utf-8"
        )
        with self.assertRaisesRegex(generator.CatalogError, "unknown skills: missing"):
            generator.build_catalog(self.root)

    def test_cli_output_is_deterministic_across_runs(self):
        self.write_skill("stable", "name: stable\ndescription: Stable output.")
        command = [
            sys.executable,
            str(SCRIPT_DIR / "generate_ai_catalog.py"),
            "--root",
            str(self.root),
        ]
        subprocess.run(command, check=True, capture_output=True, text=True)
        destination = self.root.parent / ".well-known" / "ai-catalog.json"
        first = destination.read_bytes()
        subprocess.run(command, check=True, capture_output=True, text=True)
        second = destination.read_bytes()
        self.assertEqual(first, second)

    def test_cli_finds_skillset_from_an_unrelated_working_directory(self):
        other_directory = self.root / "unrelated"
        other_directory.mkdir()
        completed = subprocess.run(
            [sys.executable, str(SCRIPT_DIR / "generate_ai_catalog.py"), "--check"],
            cwd=other_directory,
            check=False,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)

    def test_empty_skill_directory_produces_empty_entries(self):
        self.assertEqual(generator.build_catalog(self.root), {"specVersion": "0.9", "entries": []})

    def test_raw_resource_url_is_correct(self):
        self.assertEqual(
            generator.resource_url("4dform"),
            "https://raw.githubusercontent.com/miyako/skills/main/"
            "4d-skills/skills/4dform/SKILL.md",
        )

    def test_identifier_is_stable_when_description_changes(self):
        self.write_skill("stable", "name: stable\ndescription: Original description.")
        first = generator.build_catalog(self.root)["entries"][0]["identifier"]
        (self.root / "discovery" / "queries.json").write_text(
            json.dumps(
                {"stable": ["First representative query.", "Second representative query."]}
            ),
            encoding="utf-8",
        )
        self.write_skill("stable", "name: stable\ndescription: Updated description.")
        second = generator.build_catalog(self.root)["entries"][0]["identifier"]
        self.assertEqual(first, second)
        self.assertEqual(first, "urn:air:miyako.github.io:4d-skills/stable:skill")

    def test_validator_rejects_duplicate_json_keys(self):
        self.write_skill("sample", "name: sample\ndescription: Sample skill.")
        destination = self.root.parent / ".well-known" / "ai-catalog.json"
        destination.parent.mkdir()
        destination.write_text('{"specVersion":"0.9","specVersion":"1.0","entries":[]}\n')
        errors, _ = validator.validate_catalog(self.root)
        self.assertTrue(any("duplicate JSON object key" in error for error in errors))

    def test_repository_skill_coverage_and_restricted_queries(self):
        catalog = generator.build_catalog()
        names = {entry["displayName"] for entry in catalog["entries"]}
        source_names = {
            path.parent.name
            for path in (generator.SKILLSET_ROOT / "skills").glob("*/SKILL.md")
        }
        self.assertEqual(names, source_names)
        self.assertEqual(len(names), len(catalog["entries"]))
        for entry in catalog["entries"]:
            self.assertGreaterEqual(len(entry["representativeQueries"]), 2)
            self.assertLessEqual(len(entry["representativeQueries"]), 5)
            if entry["displayName"].startswith("technote-"):
                self.assertIn("technote-localisation repository", entry["description"])
                self.assertTrue(
                    all(
                        "technote-localisation repository" in query
                        for query in entry["representativeQueries"]
                    )
                )


if __name__ == "__main__":
    unittest.main()
