"""Offline tests for host protocol, scoring and fail-closed retrieval."""
import io
import copy
import json
import hashlib
import subprocess
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

import build_small_model
import small_model_harness as harness
import small_model_read


class HarnessTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.profile = Path(self.tmp.name)
        with zipfile.ZipFile(io.BytesIO(build_small_model.build("HEAD"))) as archive:
            archive.extractall(self.profile)
        self.manifest = json.loads((self.profile / "MANIFEST.json").read_bytes())
        self.root_patch = patch.object(small_model_read, "ROOT", self.profile / "canonical")
        self.root_patch.start()
        self.addCleanup(self.root_patch.stop)

    def test_tools_verify_hashes_paths_and_output_cap(self):
        for path in ("skills/4dform/SKILL.md", "canonical/skills/4dform/SKILL.md"):
            result = harness.execute_tool(self.profile, self.manifest, "retrieve",
                                          {"path": path, "list": True})
            self.assertIn("Scope", result)
            self.assertLessEqual(len(result.encode()), 8192)
        for path in ("../AGENTS.md", "/etc/passwd"):
            with self.assertRaises(ValueError):
                harness.execute_tool(self.profile, self.manifest, "retrieve", {"path": path})
        self.assertIn("styles", harness.execute_tool(self.profile, self.manifest, "read_card",
                                                      {"skill": "4dcss"}).lower())
        self.assertIn("dependencies.json", harness.execute_tool(
            self.profile, self.manifest, "read_card", {"skill": "4dcomponents"}))
        with self.assertRaises(ValueError):
            harness.execute_tool(self.profile, self.manifest, "read_card", {"skill": "../4dcss"})
        (self.profile / "cards/4dform.md").write_text("tampered")
        with self.assertRaisesRegex(ValueError, "hash mismatch"):
            harness.execute_tool(self.profile, self.manifest, "read_card", {"skill": "4dform"})

    def test_enforced_conversation_and_replay(self):
        calls = [
            {"tool_calls": [{"id": "a", "function": {"name": "read_card",
                            "arguments": '{"skill":"4dform"}'}}]},
            {"tool_calls": [{"id": "b", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dform/SKILL.md","list":true}'}}]},
            {"tool_calls": [{"id": "e", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dform/SKILL.md","section":"Scope","lines":15}'}}]},
            {"tool_calls": [{"id": "c", "function": {"name": "finish",
                            "arguments": '{"primary":"4dform"}'}}]},
            {"tool_calls": [{"id": "d", "function": {"name": "finish",
                            "arguments": '{"primary":"4dform"}'}}]},
        ]
        bodies = []

        def fake_request(_base, _path, body):
            bodies.append(body)
            return {"choices": [{"message": calls[len(bodies) - 1],
                                  "finish_reason": "tool_calls"}],
                    "usage": {"prompt_tokens": 1, "completion_tokens": 1}}

        case = {"id": "form", "prompt": "Form", "expected": "4dform"}
        with patch.object(harness, "request", side_effect=fake_request):
            result = harness.run_case("unused", "model", self.profile, self.manifest,
                                      "router", case, 41, "enforced")
        self.assertTrue(result["passed"])
        self.assertEqual(result["replay"]["status"], "pass")
        self.assertEqual([body["tool_choice"]["function"]["name"] for body in bodies],
                         ["read_card", "retrieve", "retrieve", "finish", "finish"])
        self.assertIn("Recorded.", [m.get("content") for m in bodies[-1]["messages"]])

    def test_incomplete_or_wrong_tool_sequence_fails(self):
        answer = {"choices": [{"message": {"content": '{"primary":"4dform"}'},
                                "finish_reason": "stop"}],
                  "usage": {"prompt_tokens": 1, "completion_tokens": 1}}
        case = {"id": "form", "prompt": "Form", "expected": "4dform"}
        with patch.object(harness, "request", return_value=answer):
            result = harness.run_case("unused", "model", self.profile, self.manifest,
                                      "router", case, 41)
        self.assertFalse(result["passed"])
        self.assertEqual(result["tool_events"], [])
        self.assertEqual(result["replay"]["status"], "pass")

    def test_http_error_preserves_prior_events_as_failed_case(self):
        first = {"choices": [{"message": {"tool_calls": [
            {"id": "a", "function": {"name": "read_card",
                                     "arguments": '{"skill":"4dform"}'}}]},
                              "finish_reason": "tool_calls"}],
                 "usage": {"prompt_tokens": 1, "completion_tokens": 1}}
        error = harness.urllib.error.HTTPError(
            "http://127.0.0.1:18933", 500, "parse error", {}, io.BytesIO(b'{"error":"bad tool call"}'))
        case = {"id": "form", "prompt": "Form", "expected": "4dform"}
        with patch.object(harness, "request", side_effect=[first, error]):
            result = harness.run_case("unused", "model", self.profile, self.manifest,
                                      "router", case, 41, "enforced")
        self.assertFalse(result["passed"])
        self.assertEqual(result["tool_events"][0]["name"], "read_card")
        self.assertEqual(result["request_error"]["status"], 500)
        self.assertEqual(result["request_error"]["stage"], "initial")
        self.assertIn("bad tool call", result["request_error"]["body"])

    def test_http_error_during_replay_fails_explicitly(self):
        answer = {"choices": [{"message": {"content": '{"primary":"4dform"}'},
                                "finish_reason": "stop"}],
                  "usage": {"prompt_tokens": 1, "completion_tokens": 1}}
        error = harness.urllib.error.HTTPError(
            "http://127.0.0.1:18933", 500, "parse error", {}, io.BytesIO(b"bad replay"))
        case = {"id": "form", "prompt": "Form", "expected": "4dform"}
        with patch.object(harness, "request", side_effect=[answer, error]):
            result = harness.run_case("unused", "model", self.profile, self.manifest,
                                      "router", case, 41)
        self.assertFalse(result["passed"])
        self.assertEqual(result["replay"]["status"], "fail")
        self.assertEqual(result["request_error"]["stage"], "replay")

    def test_router_section_must_reveal_the_actual_owner(self):
        case = {"id": "plugin", "expected": "canonical-router", "owner": "4dplugin"}

        def events(section):
            return [
                {"name": "retrieve", "ok": True, "arguments": {
                    "path": "canonical/AGENTS.md", "list": True, "lines": 15}},
                {"name": "retrieve", "ok": True, "arguments": {
                    "path": "canonical/AGENTS.md", "section": section, "lines": 15}},
            ]

        self.assertFalse(harness.retrieval_satisfies_case(
            self.profile, self.manifest, events("UI polish"), case))
        self.assertTrue(harness.retrieval_satisfies_case(
            self.profile, self.manifest, events("4D development topics"), case))

    def test_section_must_follow_listing_of_the_same_heading(self):
        case = {"id": "form", "expected": "4dform"}
        listing = {"name": "retrieve", "ok": True, "arguments": {
            "path": "skills/4dform/SKILL.md", "list": True, "lines": 1}}
        section = {"name": "retrieve", "ok": True, "arguments": {
            "path": "skills/4dform/SKILL.md", "section": "Scope", "lines": 15}}
        self.assertFalse(harness.retrieval_satisfies_case(
            self.profile, self.manifest, [listing, section], case))
        listing["arguments"]["lines"] = 15
        self.assertFalse(harness.retrieval_satisfies_case(
            self.profile, self.manifest, [section, listing], case))
        self.assertTrue(harness.retrieval_satisfies_case(
            self.profile, self.manifest, [listing, section], case))
        del section["arguments"]["lines"]
        self.assertFalse(harness.retrieval_satisfies_case(
            self.profile, self.manifest, [listing, section], case))

    def test_fixture_owners_are_packaged_and_unique(self):
        cases = json.loads(harness.FIXTURES.read_bytes()) + json.loads(
            (harness.ROOT / ".github/tests/small-model-heldout.json").read_bytes())
        self.assertEqual(len({case["id"] for case in cases}), len(cases))
        self.assertEqual(len({case["prompt"] for case in cases}), len(cases))
        for case in cases:
            owner = case.get("owner", case["expected"])
            self.assertIn(case["expected"], harness.SKILLS)
            self.assertTrue((self.profile / "canonical" / "skills" / owner / "SKILL.md").is_file())

    def test_enforced_rejects_unexpected_tool(self):
        messages = [
            {"tool_calls": [{"id": "a", "function": {"name": "read_card",
                            "arguments": '{"skill":"4dform"}'}}]},
            {"tool_calls": [{"id": "b", "function": {"name": "read_card",
                            "arguments": '{"skill":"4dform"}'}}]},
            {"tool_calls": [{"id": "c", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dform/SKILL.md","list":true}'}}]},
            {"tool_calls": [{"id": "f", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dform/SKILL.md","section":"Scope","lines":15}'}}]},
            {"tool_calls": [{"id": "d", "function": {"name": "finish",
                            "arguments": '{"primary":"4dform"}'}}]},
            {"tool_calls": [{"id": "e", "function": {"name": "finish",
                            "arguments": '{"primary":"4dform"}'}}]},
        ]
        def fake_request(_base, _path, _body):
            return {"choices": [{"message": messages.pop(0), "finish_reason": "tool_calls"}],
                    "usage": {"prompt_tokens": 1, "completion_tokens": 1}}
        case = {"id": "form", "prompt": "Form", "expected": "4dform"}
        with patch.object(harness, "request", side_effect=fake_request):
            result = harness.run_case("unused", "model", self.profile, self.manifest,
                                      "router", case, 41, "enforced")
        self.assertFalse(result["passed"])
        self.assertIn("expected retrieve", result["tool_events"][1]["error"])
        self.assertTrue(result["recovered_pass"])

    def test_enforced_requires_listing_before_section(self):
        messages = [
            {"tool_calls": [{"id": "a", "function": {"name": "read_card",
                            "arguments": '{"skill":"4dsettings"}'}}]},
            {"tool_calls": [{"id": "b", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dsettings/SKILL.md","section":"Scope","lines":15}'}}]},
            {"tool_calls": [{"id": "c", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dsettings/SKILL.md","list":true}'}}]},
            {"tool_calls": [{"id": "d", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dsettings/SKILL.md","section":"Scope","lines":15}'}}]},
            {"tool_calls": [{"id": "e", "function": {"name": "finish",
                            "arguments": '{"primary":"4dsettings"}'}}]},
            {"tool_calls": [{"id": "f", "function": {"name": "finish",
                            "arguments": '{"primary":"4dsettings"}'}}]},
        ]
        def fake_request(_base, _path, _body):
            return {"choices": [{"message": messages.pop(0), "finish_reason": "tool_calls"}],
                    "usage": {"prompt_tokens": 1, "completion_tokens": 1}}
        case = {"id": "settings", "prompt": "settings", "expected": "canonical-router",
                "owner": "4dsettings"}
        with patch.object(harness, "request", side_effect=fake_request):
            result = harness.run_case("unused", "model", self.profile, self.manifest,
                                      "router", case, 41, "enforced")
        self.assertFalse(result["passed"])
        self.assertTrue(result["recovered_pass"])
        self.assertFalse(result["tool_events"][1]["ok"])
        self.assertIn("list headings", result["tool_events"][1]["error"])

    def test_enforced_explains_missing_section_limit(self):
        messages = [
            {"tool_calls": [{"id": "a", "function": {"name": "read_card",
                            "arguments": '{"skill":"4dsettings"}'}}]},
            {"tool_calls": [{"id": "b", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dsettings/SKILL.md","list":true}'}}]},
            {"tool_calls": [{"id": "c", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dsettings/SKILL.md","section":"Scope"}'}}]},
            {"tool_calls": [{"id": "d", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dsettings/SKILL.md","section":"Scope","lines":15}'}}]},
            {"tool_calls": [{"id": "e", "function": {"name": "finish",
                            "arguments": '{"primary":"4dsettings"}'}}]},
            {"tool_calls": [{"id": "f", "function": {"name": "finish",
                            "arguments": '{"primary":"4dsettings"}'}}]},
        ]
        def fake_request(_base, _path, _body):
            return {"choices": [{"message": messages.pop(0), "finish_reason": "tool_calls"}],
                    "usage": {"prompt_tokens": 1, "completion_tokens": 1}}
        case = {"id": "settings", "prompt": "settings", "expected": "canonical-router",
                "owner": "4dsettings"}
        with patch.object(harness, "request", side_effect=fake_request):
            result = harness.run_case("unused", "model", self.profile, self.manifest,
                                      "router", case, 41, "enforced")
        self.assertTrue(result["recovered_pass"])
        self.assertIn("lines argument", result["tool_events"][2]["error"])

    def test_enforced_can_relist_another_file(self):
        messages = [
            {"tool_calls": [{"id": "a", "function": {"name": "read_card",
                            "arguments": '{"skill":"canonical-router"}'}}]},
            {"tool_calls": [{"id": "b", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dcomponents/SKILL.md","list":true}'}}]},
            {"tool_calls": [{"id": "c", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dplugin/SKILL.md","list":true}'}}]},
            {"tool_calls": [{"id": "d", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dplugin/SKILL.md","section":"Scope and evidence","lines":15}'}}]},
            {"tool_calls": [{"id": "e", "function": {"name": "finish",
                            "arguments": '{"primary":"4dplugin"}'}}]},
            {"tool_calls": [{"id": "f", "function": {"name": "finish",
                            "arguments": '{"primary":"4dplugin"}'}}]},
        ]
        def fake_request(_base, _path, _body):
            return {"choices": [{"message": messages.pop(0), "finish_reason": "tool_calls"}],
                    "usage": {"prompt_tokens": 1, "completion_tokens": 1}}
        case = {"id": "plugin", "prompt": "plugin", "expected": "canonical-router",
                "owner": "4dplugin"}
        with patch.object(harness, "request", side_effect=fake_request):
            result = harness.run_case("unused", "model", self.profile, self.manifest,
                                      "router", case, 41, "enforced")
        self.assertFalse(result["passed"])
        self.assertTrue(result["recovered_pass"])
        self.assertTrue(all(event["ok"] for event in result["tool_events"]))

    def test_bad_heading_returns_candidates_and_retries(self):
        messages = [
            {"tool_calls": [{"id": "a", "function": {"name": "read_card",
                            "arguments": '{"skill":"4dform"}'}}]},
            {"tool_calls": [{"id": "b", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dform/SKILL.md","list":true}'}}]},
            {"tool_calls": [{"id": "c", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dform/SKILL.md","section":"bad"}'}}]},
            {"tool_calls": [{"id": "d", "function": {"name": "retrieve",
                            "arguments": '{"path":"skills/4dform/SKILL.md","section":"Scope","lines":15}'}}]},
            {"tool_calls": [{"id": "e", "function": {"name": "finish",
                            "arguments": '{"primary":"4dform"}'}}]},
            {"tool_calls": [{"id": "f", "function": {"name": "finish",
                            "arguments": '{"primary":"4dform"}'}}]},
        ]
        bodies = []
        def fake_request(_base, _path, body):
            bodies.append(copy.deepcopy(body))
            return {"choices": [{"message": messages.pop(0), "finish_reason": "tool_calls"}],
                    "usage": {"prompt_tokens": 1, "completion_tokens": 1}}
        case = {"id": "form", "prompt": "Form", "expected": "4dform"}
        with patch.object(harness, "request", side_effect=fake_request):
            result = harness.run_case("unused", "model", self.profile, self.manifest,
                                      "router", case, 41, "enforced")
        self.assertFalse(result["passed"])
        self.assertTrue(result["recovered_pass"])
        self.assertIn("Available headings:", bodies[3]["messages"][-1]["content"])
        for message in bodies[-1]["messages"]:
            if message.get("role") == "tool":
                self.assertLessEqual(len(message["content"].encode()), 8192)

    def test_recorded_evidence_provenance_and_output_limits(self):
        names = [f"small-model-{mode}" for mode in ("auto", "enforced")]
        names += [f"small-model-{profile}-{model}-{mode}"
                  for profile, model in (("candidate", "gemma"), ("baseline", "qwen"),
                                         ("candidate", "qwen"), ("candidate", "qwen25"))
                  for mode in ("auto", "enforced")]
        names += [f"small-model-heldout-{model}-{mode}"
                  for model in ("gemma", "qwen25") for mode in ("auto", "enforced")]
        names += [f"small-model-feedback-{case}-gemma-enforced"
                  for case in ("plugin", "settings")]
        names += [f"small-model-pagination-{case}-gemma-enforced"
                  for case in ("plugin", "settings")]
        names.append("small-model-relist-plugin-gemma-enforced")
        for name in names:
            path = harness.ROOT / "docs" / "evidence" / f"{name}.json"
            report = json.loads(path.read_bytes())
            revision = report["source_revision"]
            self.assertRegex(revision, r"^[0-9a-f]{40}$")
            fixture_path = report.get("fixture_path", ".github/tests/small-model-routing.json")
            fixture_revision = report.get("fixture_revision", revision)
            for source_path, field, source_revision in (
                    (".github/scripts/small_model_harness.py", "harness_sha256",
                     report.get("harness_revision", revision)),
                    (fixture_path, "fixture_sha256", fixture_revision)):
                self.assertRegex(source_revision, r"^[0-9a-f]{40}$")
                content = subprocess.check_output(
                    ["git", "-C", str(harness.ROOT), "show", f"{source_revision}:{source_path}"])
                self.assertEqual(hashlib.sha256(content).hexdigest(), report[field])
            self.assertEqual(report["settings"]["mode"], name.rsplit("-", 1)[-1])
            self.assertEqual(report["server_model_meta"]["n_ctx"], 32768)
            fixtures = json.loads(subprocess.check_output(
                ["git", "-C", str(harness.ROOT), "show",
                 f"{fixture_revision}:{fixture_path}"]))
            if report.get("case_filter"):
                fixtures = [case for case in fixtures if case["id"] == report["case_filter"]]
                self.assertEqual(len(fixtures), 1)
            self.assertEqual(
                {(result["case"], result["seed"]) for result in report["results"]},
                {(case["id"], seed) for case in fixtures
                 for seed in report["settings"]["seeds"]})
            self.assertEqual(len(report["results"]),
                             len(fixtures) * len(report["settings"]["seeds"]))
            for result in report["results"]:
                for event in result["tool_events"]:
                    if event["ok"]:
                        self.assertLessEqual(event["output_bytes"], 8192)
                        self.assertRegex(event["output_sha256"], r"^[0-9a-f]{64}$")
                    else:
                        self.assertLessEqual(len(("ERROR: " + event["error"][:512]).encode()), 8192)


if __name__ == "__main__":
    unittest.main()
