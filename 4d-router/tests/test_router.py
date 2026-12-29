import json, shutil, sys, tempfile, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT), str(ROOT / "router"), str(ROOT / "eval")]
import generate, host, proxy, retrieve
from route import Router
from score import judge

SKILLS = ROOT.parent / "4d-skills"


class Generated(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.dist = Path(cls.tmp.name)
        cls.problems = generate.build(SKILLS, cls.dist)
        cls.lib = retrieve.Library(SKILLS, cls.dist)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_every_skill_is_mapped_and_essentials_exist(self):
        self.assertEqual(([], [], []), self.problems)

    def test_reproducible(self):
        with tempfile.TemporaryDirectory() as t:
            generate.build(SKILLS, Path(t))
            for f in Path(t).rglob("*"):
                if f.is_file():
                    self.assertEqual(f.read_bytes(), (self.dist / f.relative_to(t)).read_bytes(), f.name)

    def test_cards_bounded_and_manifest_hashes(self):
        manifest = json.loads((self.dist / "manifest.json").read_text())
        include = json.loads((ROOT / "rules.json").read_text()).get("include", {})
        for card in (self.dist / "cards").glob("*.md"):
            specs = include.get(card.stem, ())
            extra = 1300 * max(0, len(specs) - 1)   # each further section has its own budget
            extra += 2300 * sum(s.endswith("+code") for s in specs)   # more rows, plus the examples
            self.assertLessEqual(len(card.read_text()), generate.CARD_CHARS + extra + 2, card.name)
            self.assertEqual(manifest["outputs"][f"cards/{card.name}"], generate.sha(card.read_bytes()))
        self.assertIn("skills/4dform/SKILL.md", manifest["sources"])

    def test_included_tables_give_rows_without_headers(self):
        card = (self.dist / "cards/4dorda.md").read_text()
        self.assertIn("- `QUERY SELECTION`:", card)
        self.assertNotIn("- Classic: ORDA", card)
        self.assertNotIn("- Need: Write", card)

    def test_language_card_carries_whole_syntax_section(self):
        card = (self.dist / "cards/4dlang.md").read_text()
        section = (SKILLS / "skills/4dlang/SKILL.md").read_text().split("## Writing a method or class file")[1].split("\n## ")[0]
        for line in section.splitlines():
            if line.startswith("* "):
                self.assertIn(line[2:], card)
        self.assertEqual(section.count("```4d\n"), card.count("```4d\n"))
        self.assertNotIn("Rules (extracted)", card)

    def test_pagination_is_lossless(self):
        text = self.lib.skills["4dlang"]["docs"]["references/pitfalls.md"]
        pages = retrieve.paginate(text)
        self.assertGreater(len(pages), 1)
        self.assertEqual(text, "".join(pages))
        self.assertTrue(all(len(p) <= retrieve.PAGE_CHARS for p in pages))
        long_line = "x" * (retrieve.PAGE_CHARS * 2 + 5)
        self.assertEqual(long_line, "".join(retrieve.paginate(long_line)))

    def test_truncation_is_announced_and_pages_validated(self):
        first = self.lib.section("4dlang", "references/pitfalls.md")
        self.assertIn("[truncated: page 1/", first)
        self.assertTrue(self.lib.section("4dlang", "references/pitfalls.md", 999).startswith("ERROR page"))
        self.assertTrue(self.lib.section("4dlang", "references/pitfalls.md", "two").startswith("ERROR page"))

    def test_explicit_errors(self):
        self.assertTrue(self.lib.section("4dnothing", "x").startswith("ERROR unknown skill"))
        self.assertTrue(self.lib.section("4dorda", "no-such-section").startswith("ERROR no section"))
        self.assertTrue(self.lib.card("form").startswith("ERROR unknown skill"))
        self.assertIn("4dform", self.lib.card("form"))

    def test_ambiguous_section_lists_candidates(self):
        self.lib.skills["zz"] = {"description": "", "docs": {
            "SKILL.md": "# A\n", "references/a.md": "## Limits\none\n", "references/b.md": "## Limits\ntwo\n"}}
        try:
            out = self.lib.section("zz", "limits")
            self.assertTrue(out.startswith("ERROR ambiguous"))
            self.assertIn("references/a.md#limits", out)
            self.assertIn("two", self.lib.section("zz", "references/b.md#limits"))
        finally:
            del self.lib.skills["zz"]

    def test_renamed_essential_section_is_flagged(self):
        with tempfile.TemporaryDirectory() as t:
            copy = Path(t) / "4d-skills"
            shutil.copytree(SKILLS, copy)
            f = copy / "skills/4dlang/references/pitfalls.md"
            f.write_text(f.read_text().replace("## Operators", "## Operator traps"))
            _, _, missing = generate.build(copy, Path(t) / "out")
            self.assertEqual(1, len(missing))

    def test_proxy_injects_only_when_routed(self):
        h = host.Host(SKILLS, self.dist)
        h.classify = lambda *a: ([], {"prompt_tokens": 0, "completion_tokens": 0}, None)
        body = {"messages": [{"role": "system", "content": "S"}, {"role": "user", "content": "Fix styleSheets.css for dark mode"}]}
        out, picked = proxy.inject(h, "gpt-oss-20b", body, {})
        self.assertIn("4dcss", picked)
        self.assertIn("## 4dcss", out["messages"][0]["content"])
        self.assertNotIn("read_section(", out["messages"][0]["content"])
        self.assertIn(str((SKILLS / "skills/4dcss/SKILL.md").resolve()), out["messages"][0]["content"])
        self.assertEqual("S", body["messages"][0]["content"])
        out, picked = proxy.inject(h, "gpt-oss-20b", {"messages": [{"role": "user", "content": "hello"}]}, {})
        self.assertEqual(([], 1), (picked, len(out["messages"])))


class Routing(unittest.TestCase):
    router = Router(ROOT / "rules.json")

    def pick(self, task, files=()):
        return self.router.route(task, files)["skills"]

    def test_file_suffix(self):
        self.assertEqual(["4dsettings"], self.pick("change this", ["Project/settings.4DSettings"]))

    def test_multi_skill_is_not_forced_to_one(self):
        got = self.pick("Add a field to catalog.4DCatalog and show it in the list box of Orders.4DForm")
        self.assertTrue({"4dcatalog", "4dform"} <= set(got), got)

    def test_language_card_accompanies_code_writing_skills(self):
        pair = self.router.pair
        self.assertEqual(["4dorda", "4dlang"], pair(["4dorda"], "find open invoices"))
        self.assertEqual(["4dform", "4dlang"], pair(["4dform"], "write the form method"))
        self.assertEqual(["4dform", "4dlang"], pair(["4dform"], "fill the list", ["Forms/A/method.4dm"]))
        self.assertEqual(["4dform"], pair(["4dform"], "align the buttons", ["Forms/A/form.4DForm"]))
        self.assertEqual(["4dmethods"], pair(["4dmethods"], "hide it", ["Methods/a.4dm"]))
        self.assertEqual([], pair([], "write a method"))
        self.assertEqual(["4dlang", "4dorda"], pair(["4dlang", "4dorda"], "x"))
        self.assertEqual(4, len(pair(["4dform", "4dorda", "4dcss"], "x")))   # never displaces a topic

    def test_paired_skills_exist(self):
        c = self.router.companion
        self.assertLessEqual({c["skill"], *c["always"], *c["if_code"]}, set(self.router.rules))

    def test_generic_words_need_4d_context(self):
        self.assertEqual([], self.pick("Help me fill in the tax form and its fields"))


class FinalTurn(unittest.TestCase):
    def test_final_turn_keeps_guidance_and_drops_tool_protocol(self):
        out = host.without_tools([
            {"role": "system", "content": "S"}, {"role": "user", "content": "U"},
            {"role": "assistant", "tool_calls": [{}]}, {"role": "tool", "content": "SECTION TEXT"},
            {"role": "tool", "content": "ERROR no section"}])
        self.assertEqual([m["role"] for m in out], ["system", "user"])
        self.assertIn("SECTION TEXT", out[0]["content"])
        self.assertNotIn("ERROR no section", out[0]["content"])


class Scoring(unittest.TestCase):
    def test_judge(self):
        task = {"required": ["a"], "acceptable": ["b"]}
        self.assertTrue(judge(task, ["a", "b"])["exact"])
        self.assertEqual(1, judge(task, ["a", "c"])["irrelevant"])
        self.assertEqual(0, judge(task, [])["recall"])
        self.assertTrue(judge({"required": [], "acceptable": []}, [])["exact"])


if __name__ == "__main__":
    unittest.main()
