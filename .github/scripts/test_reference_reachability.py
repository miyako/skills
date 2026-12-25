from pathlib import Path
import tempfile
import unittest

import reference_reachability


class ReferenceReachabilityTests(unittest.TestCase):
    def test_follows_relative_and_skill_root_paths_but_not_code_examples(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            skill = root / "4d-skills/skills/example"
            refs = skill / "references"
            refs.mkdir(parents=True)
            (skill / "SKILL.md").write_text(
                "[A](references/a.md#heading)\n`references/b.md`\n"
                "```\n[Ignored](references/c.md)\n```\n"
            )
            (refs / "a.md").write_text("[D](d.md)\n")
            for name in ("b.md", "c.md", "d.md"):
                (refs / name).write_text("# reference\n")
            prefix = "4d-skills/skills/example"
            inventory = {"skills": [{
                "name": "example", "path": prefix + "/SKILL.md",
                "references": [{"path": prefix + "/references/" + name}
                               for name in ("a.md", "b.md", "c.md", "d.md")],
            }]}
            result = reference_reachability.report(root, inventory)["skills"][0]
            self.assertEqual(len(result["reachable"]), 3)
            self.assertEqual(result["unreached_candidates"], [prefix + "/references/c.md"])
            self.assertEqual(result["unresolved_candidates"], [])
            self.assertEqual(result["cross_owner_candidates"], [])

    def test_reports_missing_local_reference_without_claiming_external_links(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            skill = root / "4d-skills/skills/example"
            skill.mkdir(parents=True)
            (skill / "SKILL.md").write_text(
                "`references/missing.md` and [missing](references/absent.md)\n"
                "[external](https://example.com/doc.md)\n"
            )
            entry = "4d-skills/skills/example/SKILL.md"
            result = reference_reachability.report(root, {"skills": [{
                "name": "example", "path": entry, "references": [],
            }]})["skills"][0]
            self.assertEqual(result["unresolved_candidates"], [
                {"source": entry, "target": "references/absent.md"},
                {"source": entry, "target": "references/missing.md"},
            ])

    def test_suggests_but_does_not_assume_cross_skill_owner(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in ("a", "b"):
                path = root / "4d-skills/skills" / name
                (path / "references").mkdir(parents=True)
                (path / "SKILL.md").write_text("`references/example.md`\n" if name == "a" else "")
            (root / "4d-skills/skills/b/references/example.md").write_text("# Example\n")
            inventory = {"skills": [
                {"name": "a", "path": "4d-skills/skills/a/SKILL.md", "references": []},
                {"name": "b", "path": "4d-skills/skills/b/SKILL.md", "references": [
                    {"path": "4d-skills/skills/b/references/example.md"}]},
            ]}
            a = reference_reachability.report(root, inventory)["skills"][0]
            self.assertEqual(a["unresolved_candidates"], [])
            self.assertEqual(a["cross_owner_candidates"][0]["possible_owners"], ["b"])

    def test_rejects_external_and_parent_escape_paths(self):
        self.assertEqual(reference_reachability.local_target(
            "skills/a/SKILL.md", "../../private.md", "skills/a",
            {"private.md"}), [])
        self.assertEqual(reference_reachability.local_target(
            "skills/a/SKILL.md", "https://example.com/ref.md", "skills/a",
            {"skills/a/ref.md"}), [])

    def test_rejects_invalid_inventory_paths(self):
        inventory = {"skills": [{
            "name": "a", "path": "4d-skills/skills/a/SKILL.md",
            "references": [{"path": "4d-skills/skills/a/references/../../../../private.md"}],
        }]}
        with self.assertRaisesRegex(ValueError, "invalid reference path"):
            reference_reachability.report(Path("."), inventory)


if __name__ == "__main__":
    unittest.main()
