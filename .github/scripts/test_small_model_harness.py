"""Offline tests for host protocol, scoring and fail-closed retrieval."""
import io
import json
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

    def test_fixture_owners_are_packaged_and_unique(self):
        cases = json.loads(harness.FIXTURES.read_bytes())
        self.assertEqual(len({case["id"] for case in cases}), len(cases))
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
                            "arguments": '{"path":"skills/4dform/SKILL.md","section":"Scope"}'}}]},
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


if __name__ == "__main__":
    unittest.main()
