import importlib.util
import unittest
from pathlib import Path
import sys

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
import zipfile


class InventoryTests(unittest.TestCase):
    def test_inventory_contains_reciprocal_explicit_links_and_resources(self):
        data = inventory_module.inventory()
        skills = {skill["name"]: skill for skill in data["skills"]}
        self.assertEqual(len(skills), data["totals"]["skill_count"])
        self.assertIn("4dlang", skills["4dform"]["skills_linked_to"])
        self.assertIn("4dform", skills["4dlang"]["skills_linking_to"])
        self.assertTrue(any("formsSchema.json" in name
                            for name in skills["4dform"]["schemas_mentioned"]))
        self.assertTrue(any(item["path"].endswith("shared-desktop.md")
                            for item in skills["4dcli"]["references"]))
        self.assertTrue(all(skill["tokens"] is None for skill in skills.values()))

    def test_inventory_is_stable_without_source_changes(self):
        self.assertEqual(inventory_module.inventory(), inventory_module.inventory())

    def test_cli_process_guidance_does_not_use_pattern_kills(self):
        cli = inventory_module.SKILLS / "4dcli" / "SKILL.md"
        text = cli.read_text(encoding="utf-8")
        self.assertNotIn("pkill -9 -f", text)
        self.assertIn("stop only verified processes started by this run", text)

    def test_pilot_reading_guidance_allows_rechecking(self):
        cli = (inventory_module.SKILLS / "4dcli" / "SKILL.md").read_text(encoding="utf-8")
        form = (inventory_module.SKILLS / "4dform" / "SKILL.md").read_text(encoding="utf-8")
        self.assertNotIn("no task\nneeds more than three", cli)
        self.assertNotIn("Read each selected file **exactly once**", form)
        self.assertIn("Revisit", form)

    def test_link_cycles_and_missing_targets_are_distinct(self):
        data = {"skills": [
            {"name": "a", "skills_linked_to": ["b"]},
            {"name": "b", "skills_linked_to": ["a", "missing"]},
            {"name": "c", "skills_linked_to": []},
        ]}
        result = skill_links.report(data)
        self.assertEqual(result["mutually_reachable_groups"], [["a", "b"]])
        self.assertEqual(result["missing"], {"b": ["missing"]})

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


if __name__ == "__main__":
    unittest.main()
