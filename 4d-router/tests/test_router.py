import json, shutil, sys, tempfile, unittest, unittest.mock
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path[:0] = [str(ROOT), str(ROOT / "router"), str(ROOT / "eval")]
import compile_check, hints, run_check
import generate, host, proxy, retrieve, route_eval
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

    def test_collection_card_preserves_installation_boundaries(self):
        card = (self.dist / "cards/4d-development.md").read_text()
        self.assertIn("alone does not install", card)
        self.assertIn("https://github.com/miyako/skills#which-distribution-to-use", card)
        self.assertIn("`dist-local`", card)
        self.assertIn("Ask before installing", card)
        self.assertIn("`AGENTS.md`", card)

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

    def test_attendee_demo_excludes_unsupported_technote_skills(self):
        h = host.Host(SKILLS, self.dist)
        h.classify = lambda *a: (["demo-localise", "technote-localise-4d-project"],
                                 {"prompt_tokens": 0, "completion_tokens": 0}, None)
        _, _, picked, trace = h.setup("routed", "qwen3-coder-30b",
                                      "Localise an attendee-facing 4D demonstration", [], 1)
        self.assertEqual(["demo-localise"], picked)
        self.assertEqual(["technote-localise-4d-project"], trace["excluded_out_of_scope"])
        _, _, picked, trace = h.setup("routed", "qwen3-coder-30b",
                                      "Localise an attendee demo in a technote-localisation repository", [], 1)
        self.assertEqual(["demo-localise", "technote-localise-4d-project"], picked)
        self.assertNotIn("excluded_out_of_scope", trace)
        _, _, picked, _ = h.setup("routed", "qwen3-coder-30b",
                                  "Localise an attendee demo, not a technote repository", [], 1)
        self.assertEqual(["demo-localise"], picked)

    def test_route_evaluation_applies_attendee_scope_guard(self):
        det = {"skills": [], "confident": False, "scores": {}, "why": {}}
        choices = route_eval.variants(det, ["demo-localise", "technote-localise-4d-project"],
                                      "qwen3-coder-30b", "Localise an attendee-facing demonstration", [])
        self.assertEqual(["demo-localise"], choices["routed"])


class Routing(unittest.TestCase):
    router = Router(ROOT / "rules.json")

    def pick(self, task, files=()):
        return self.router.route(task, files)["skills"]

    def test_file_suffix(self):
        self.assertEqual(["4dsettings"], self.pick("change this", ["Project/settings.4DSettings"]))

    def test_collection_entry_is_explicit_and_does_not_replace_topics(self):
        self.assertIn("4d-development", self.pick("Find the 4D development skill collection"))
        for task in ("Create a 4D form with a list box",
                     "Localise the demo for attendees",
                     "In a technote-localisation repository, review the figures"):
            self.assertNotIn("4d-development", self.pick(task), task)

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

    def test_debugger_needs_a_debugging_request(self):
        for text in ("In my 4D CSS file, change the dark mode breakpoint",
                     "Write a 4D method that uses a step over 100 in the loop",
                     "How do I step out of a For each loop in 4D?",
                     "4D form wizard: a step into the next page",
                     "Show the [Employee]DAP field in a 4D form",
                     "Why does total.4dm return 5 instead of 11?"):
            self.assertNotIn("4ddap", self.router.route(text)["skills"], text)
        for text in ("Set a breakpoint in total.4dm and show $sum",
                     "Attach the debugger to 4D Server and read the stack",
                     "Step into total.4dm with the debugger",
                     "total.4dm の5行目にブレークポイントを設定して変数を見たい",
                     "Place un point d'arrêt dans total.4dm"):
            self.assertIn("4ddap", self.router.route(text)["skills"], text)
        self.assertEqual(["4ddap", "4dlang"], self.router.pair(["4ddap"], "Set a breakpoint"))

    def test_paired_skills_exist(self):
        c = self.router.companion
        self.assertLessEqual({c["skill"], *c["always"], *c["if_code"]}, set(self.router.rules))

    def test_generic_words_need_4d_context(self):
        self.assertEqual([], self.pick("Help me fill in the tax form and its fields"))


class CompileCheck(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.methods = self.root / "Project/Sources/Methods"
        self.methods.mkdir(parents=True)
        (self.root / "Project/App.4DProject").write_text("{}")
        (self.methods / "old.4dm").write_text("legacy\n")
        self.errors = [{"file": "Sources/Methods/old.4dm", "line": 1, "message": "Old problem"}]
        self.watcher = compile_check.Watcher(self.root, "tool4d", compile=lambda *_: list(self.errors))
        self.messages = [{"role": "user", "content": "go"}, {"role": "tool", "tool_call_id": "a", "content": "written"}]

    def write(self, text, *errors):
        (self.methods / "new.4dm").write_text(text)
        self.errors = self.errors[:1] + [dict(file="Sources/Methods/new.4dm", line=n, message=m) for n, m in errors]

    def test_unchanged_project_is_not_compiled(self):
        self.assertEqual(self.messages, self.watcher.attach(self.messages))
        self.assertEqual(0, self.watcher.runs)

    def test_error_names_file_line_and_source_but_not_old_errors(self):
        self.write("var $n : Integer\n$n++\n", (2, "Syntax error"), (2, "Second"), (2, "Third"))
        got = self.watcher.attach(self.messages)[-1]["content"]
        self.assertTrue(got.startswith("written\n"))
        self.assertIn("Sources/Methods/new.4dm line 2: `$n++` -> Syntax error; Second", got)
        self.assertNotIn("Third", got)
        self.assertNotIn("Old problem", got)
        self.assertEqual("written", self.messages[-1]["content"])   # the client's message is not modified

    def test_only_the_newest_report_stays_and_it_is_stable(self):
        self.write("x\n", (1, "First try"))
        self.watcher.attach(self.messages)
        self.write("y\n")
        later = self.messages + [{"role": "assistant", "content": ""}, {"role": "tool", "tool_call_id": "b", "content": "ok"}]
        got = self.watcher.attach(later)
        self.assertEqual("written", got[1]["content"])
        self.assertIn("No errors in Sources/Methods/new.4dm", got[3]["content"])
        more = later + [{"role": "assistant", "content": ""}, {"role": "tool", "tool_call_id": "c", "content": "listing"}]
        again = self.watcher.attach(more)
        self.assertEqual(got[3], again[3])
        self.assertEqual("listing", again[5]["content"])
        self.assertEqual(2, self.watcher.runs)

    def test_long_reports_are_cut_and_say_so(self):
        self.write("a\n" * 20, *[(n, f"E{n}") for n in range(1, 13)])
        got = self.watcher.attach(self.messages)[-1]["content"]
        self.assertIn("12 line(s) with errors", got)
        self.assertIn("and 7 more", got)
        self.assertNotIn("E6", got)

    def test_new_error_in_an_unchanged_file_is_reported(self):
        self.write("x\n")
        self.errors.append({"file": "Sources/Methods/old.4dm", "line": 1, "message": "Wrong argument type"})
        self.assertIn("Wrong argument type", self.watcher.attach(self.messages)[-1]["content"])

    def test_invented_command_is_named(self):
        self.write("$t:=Format($n)\n", (1, "Syntax error"), (1, "The variable FORMAT has not been explicitly declared."))
        self.assertIn("-> `Format` is not a 4D command or a method of this project; Syntax error",
                      self.watcher.attach(self.messages)[-1]["content"])
        real = "The variable TOTAL has not been explicitly declared."
        self.assertEqual(real, compile_check.explain(real, "total:=Round($a; 2)"))
        local = "The variable $X has not been explicitly declared."
        self.assertEqual(local, compile_check.explain(local, "For each ($x; $a)"))

    def test_instruction_only_when_the_client_has_tools(self):
        plain = {"messages": self.messages}
        self.assertEqual(plain, self.watcher.apply(plain))
        body = {"messages": [{"role": "system", "content": "S"}, *self.messages], "tools": [{}]}
        got = self.watcher.apply(body)
        self.assertTrue(got["messages"][0]["content"].startswith("S\n\nWrite code into"))
        self.assertEqual(got, self.watcher.apply(body))
        self.assertEqual("system", self.watcher.apply({**plain, "tools": [{}]})["messages"][0]["role"])

    def test_undoing_the_change_withdraws_the_report(self):
        self.write("x\n", (1, "Bad"))
        self.watcher.attach(self.messages)
        (self.methods / "new.4dm").unlink()
        self.errors = self.errors[:1]
        self.assertEqual(self.messages, self.watcher.attach(self.messages))

    def test_a_check_that_fails_is_retried_on_the_next_request(self):
        self.write("x\n", (1, "Bad"))
        good, self.watcher.compile = self.watcher.compile, lambda *_: (_ for _ in ()).throw(compile_check.CheckFailed("no"))
        with self.assertRaises(compile_check.CheckFailed):
            self.watcher.attach(self.messages)
        self.watcher.compile = good
        self.assertIn("Bad", self.watcher.attach(self.messages)[-1]["content"])


class RunCheck(unittest.TestCase):
    """tool4d is not started here; `self.outcome` stands for what it reported."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.sources = self.root / "Project/Sources"
        (self.sources / "Methods").mkdir(parents=True)
        (self.sources / "Classes").mkdir()
        (self.root / "Project/App.4DProject").write_text("{}")
        self.check = self.sources / "Methods/check.4dm"
        self.check.write_text("return \"\"\n")
        self.errors, self.outcome, self.ran = [], {"got": ""}, []
        self.runner = run_check.Runner(compile_check.find_project(self.root), "tool4d", "check", run=self.run_method)
        self.watcher = compile_check.Watcher(self.root, "tool4d", compile=lambda *_: list(self.errors), runner=self.runner)
        self.messages = [{"role": "user", "content": "go"}, {"role": "tool", "tool_call_id": "a", "content": "written"}]

    def run_method(self, project, tool4d, method, source):
        self.ran.append(source)
        if isinstance(self.outcome, Exception):
            raise self.outcome
        return self.outcome

    def report(self, text, path="Methods/new.4dm"):
        (self.sources / path).write_text(text)
        return self.watcher.attach(self.messages)[-1]["content"]

    def test_runs_only_after_a_change_that_compiles(self):
        self.watcher.attach(self.messages)
        self.errors = [{"file": "Sources/Methods/new.4dm", "line": 1, "message": "Bad"}]
        self.assertNotIn("Check `check`", self.report("x\n"))
        self.assertEqual([], self.ran)
        self.errors = []
        self.assertIn("[Check `check`, run automatically] Passed.", self.report("y\n"))
        self.watcher.attach(self.messages)
        self.assertEqual(1, len(self.ran))

    def test_what_counts_as_failure(self):
        for got in ("", None, True, [], 0, {}):
            self.assertTrue(run_check.describe("check", {"got": got}, None)[0], got)
        for got, said in (("expected 11, got 5", "Failed: expected 11, got 5"), (False, "it returned False"), (["a"], '["a"]')):
            passed, text = run_check.describe("check", {"got": got}, None)
            self.assertFalse(passed)
            self.assertIn(said, text)
        self.assertIn("did not finish in 30 s", run_check.describe("check", {"timeout": 30}, None)[1])
        self.assertIn("4D ended", run_check.describe("check", {"ended": True}, None)[1])
        self.assertLess(len(run_check.describe("check", {"got": "x" * 5000}, None)[1]), 400)

    def test_runtime_error_names_the_line_of_the_file(self):
        def place(where, line, formula, text, path):
            self.outcome = {"error": 1, "method": where, "line": line, "formula": formula, "errors": [{"message": "Null"}]}
            return self.report(text, path)
        self.assertIn("new.4dm line 3: `$a:=$o.b` -> Null", place("new", 3, "$a:=$o.b", "#DECLARE()\nvar $a\n$a := $o.b\n", "Methods/new.4dm"))
        # 4D does not count the attributes line
        self.assertIn("new.4dm line 3: ", place("new", 2, "$a:=$o.b", "//%attributes = {}\nvar $a\n$a:=$o.b\n", "Methods/new.4dm"))
        # in a class it counts from the declaration; the same statement also occurs elsewhere
        source = "Class constructor()\n\t$a:=$o.b\n\nFunction get size()\n\t$a:=$o.b\n\nshared Function go($n : Integer)\n\n\t$a:=$o.b\n"
        for where, line, want in (("K:constructor", 1, 2), ("K.size", 1, 5), ("K.go", 2, 9)):
            self.assertIn(f"Sources/Classes/K.4dm line {want}: ", place(where, line, "$a:=$o.b", source + f"// {where}\n", "Classes/K.4dm"))

    def test_an_uncertain_line_is_left_out(self):
        self.outcome = {"error": 1, "method": "new", "line": 1, "formula": "$a:=$o.b", "errors": []}
        got = self.report("var $a\n$a:=$o.b\nvar $c\n$a:=$o.b\n")
        self.assertIn("in Sources/Methods/new.4dm: `$a:=$o.b` -> error 1", got)
        self.assertNotIn("line", got.split("[Check")[1].split("\n")[0])

    def test_a_changed_check_is_not_used(self):
        original = self.check.read_bytes()
        self.outcome = {"got": "wrong"}
        got = self.report("return \"\" // fixed\n", "Methods/check.4dm")
        self.assertEqual([original], self.ran)
        self.assertIn("Failed: wrong", got)
        self.assertIn("Your change to `check` was not used.", got)

    def test_a_check_that_could_not_run_blames_nobody(self):
        self.outcome = compile_check.CheckFailed("tool4d did not start the method")
        got = self.report("x\n")
        self.assertIn("No errors in", got)
        self.assertIn("says nothing about the code", got)
        self.assertNotIn("Failed", got)
        self.assertEqual("tool4d did not start the method", self.runner.problem)

    def test_off_by_default(self):
        plain = compile_check.Watcher(self.root, "tool4d", compile=lambda *_: [])
        self.assertIsNone(plain.runner)
        body = {"messages": self.messages, "tools": [{}]}
        self.assertEqual(compile_check.INSTRUCTION, plain.apply(body)["messages"][0]["content"])
        told = self.watcher.apply(body)["messages"][0]["content"]
        self.assertIn("run on a copy", told)
        self.assertNotIn(compile_check.DONE, told)

    def test_only_a_method_of_the_project_is_accepted(self):
        for name in ("missing", "../check", 'check"); QUIT 4D', "1check", ""):
            with self.assertRaises(SystemExit):
                run_check.find_method(self.runner.project, name)

    def test_the_copy_is_run_and_the_project_is_untouched(self):
        seen = {}

        def fake(args, **_):
            project = Path(args[args.index("--project") + 1])
            root = project.parent.parent
            seen.update(args=args, check=(root / "Project/Sources/Methods/check.4dm").read_text(), link=(root / "Resources/l.txt").is_symlink())
            (root / "Resources/l.txt").write_text("changed")
            (root / "started").write_text("1")
            (root / "result.json").write_text('{"got": "x"}')
        outside = self.root / "outside.txt"
        outside.write_text("mine")
        (self.root / "Resources").mkdir()
        (self.root / "Resources/l.txt").symlink_to(outside)
        with unittest.mock.patch.object(run_check.subprocess, "run", fake):
            self.assertEqual({"got": "x"}, run_check.run_copy(self.runner.project, "tool4d", "check", b"pinned"))
        self.assertEqual(("pinned", False, "mine"), (seen["check"], seen["link"], outside.read_text()))
        self.assertFalse(any(str(self.root) in a for a in seen["args"]))
        self.assertTrue({"--skip-onstartup", "--create-data"} <= set(seen["args"]))
        self.assertEqual(["check.4dm"], [p.name for p in (self.sources / "Methods").iterdir()])

    def test_a_start_that_does_nothing_is_retried_once(self):
        calls = []
        with unittest.mock.patch.object(run_check.subprocess, "run", lambda *a, **k: calls.append(1)):
            with self.assertRaises(compile_check.CheckFailed):
                run_check.run_copy(self.runner.project, "tool4d", "check", b"x")
        self.assertEqual(2, len(calls))


class RepairTasks(unittest.TestCase):
    def test_tasks_are_frozen_and_complete(self):
        import repair
        tasks = repair.load()
        self.assertGreaterEqual(len(tasks), 20)
        self.assertEqual(len(tasks), len({t["id"] for t in tasks}))
        for t in tasks:
            self.assertEqual([t["bug_file"]], list(t["fix"]))
            self.assertNotEqual(t["files"][t["bug_file"]], t["fix"][t["bug_file"]])
            self.assertTrue(t["checks"] and t["check"] and t["prompt"])


class Hints(unittest.TestCase):
    """The advice is generated from the skill, so these tests also fail when its tables lose a row they need."""

    @classmethod
    def setUpClass(cls):
        with tempfile.TemporaryDirectory() as tmp:
            generate.build(SKILLS, Path(tmp))
            cls.hints = hints.load(tmp)

    def runtime(self, code, formula=""):
        result = {"error": code, "errors": [{"errCode": code, "message": "m"}], "method": "a", "line": 1, "formula": formula}
        return run_check.describe("check", result, lambda f: [], self.hints)[1]

    def test_runtime_error_by_code(self):
        self.assertIn("Hint: ", self.runtime(-10721))
        self.assertIn("ck shared", self.runtime(-10721))
        self.assertNotIn("Hint", self.runtime(-99999))

    def test_a_known_wrong_member_replaces_the_general_advice(self):
        text = self.runtime(-10729, "$o.keys().join(1)")
        self.assertIn("OB Keys", text)
        self.assertEqual(1, text.count("Hint: "))
        self.assertIn("no such function", self.runtime(-10729, "$o.blub()"))
        self.assertIn("cs.MyClass.me", self.runtime(317, "cs.Counter.add()"))

    def test_the_inner_error_counts(self):
        got = {"error": -1, "errors": [{"errCode": 551, "message": "a"}, {"errCode": 550, "message": "b"}]}
        self.assertEqual(1, len(self.hints.for_error(got)))
        self.assertIn("Try(JSON Parse", self.hints.for_error(got)[0])

    def test_unknown_command(self):
        error = {"file": "a", "line": 1, "message": "The variable CEILING has not been explicitly declared."}
        args = ([error], {"a"}, set(), lambda *_: "$n:=Ceiling($x)")
        self.assertIn("Hint: instead of `Ceiling`: `-Int(-$x)`", compile_check.describe(*args, self.hints))
        self.assertNotIn("Hint", compile_check.describe(*args))
        self.assertNotIn("Hint", compile_check.describe([{**error, "message": "Syntax error"}], *args[1:], self.hints))

    def test_every_hint_is_short(self):
        for table in (self.hints.codes, self.hints.names, self.hints.members):
            for key, text in table.items():
                self.assertLessEqual(len(text), 300, key)

    def test_no_hints_without_the_file(self):
        self.assertIsNone(hints.load("/nonexistent"))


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
