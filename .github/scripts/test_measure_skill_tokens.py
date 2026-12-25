import contextlib
import hashlib
import importlib.util
import io
import json
import sys
import tempfile
import types
import unittest
from pathlib import Path
from unittest.mock import patch

SCRIPT = Path(__file__).with_name("measure_skill_tokens.py")
SPEC = importlib.util.spec_from_file_location("measure_skill_tokens", SCRIPT)
measure = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(measure)


class TokenMeasurementTests(unittest.TestCase):
    def test_exact_input_and_special_token_choice(self):
        seen = []

        class FakeTokenizer:
            vocab_files_names = {"vocab_file": "vocab.txt", "unsafe": "../outside"}

            def encode(self, text, add_special_tokens):
                seen.append((text, add_special_tokens))
                return [1, 2, 3]

        def load(path, **kwargs):
            self.assertTrue(kwargs["local_files_only"])
            self.assertFalse(kwargs["trust_remote_code"])
            return FakeTokenizer()

        fake = types.ModuleType("transformers")
        fake.__version__ = "test"
        fake.AutoTokenizer = types.SimpleNamespace(from_pretrained=load)
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / "sample.md"
            source.write_bytes(b"a\r\nb\n")
            (Path(directory) / "vocab.txt").write_bytes(b"vocabulary")
            (Path(directory) / "model.safetensors").write_bytes(b"weights")
            args = ["measure", "--tokenizer", directory, "--model", "local-model",
                    "--tokenizer-id", "local-tokenizer",
                    "--revision", "local-revision", "--special-tokens", "exclude", str(source)]
            output = io.StringIO()
            with patch.dict(sys.modules, {"transformers": fake}), patch.object(sys, "argv", args):
                with contextlib.redirect_stdout(output):
                    measure.main()
            result = json.loads(output.getvalue())
        self.assertEqual(seen, [("a\r\nb\n", False)])
        self.assertEqual(result["files"][0]["tokens"], 3)
        self.assertEqual(result["tokenizer_id_claimed"], "local-tokenizer")
        self.assertFalse(result["revision_verified"])
        self.assertEqual(result["tokenizer_files"], [{
            "path": "vocab.txt", "bytes": 10,
            "sha256": hashlib.sha256(b"vocabulary").hexdigest(),
        }])
        self.assertIn("other inputs may exist", result["tokenizer_files_scope"])

    def test_budget_counts_joined_text_instead_of_summing_files(self):
        seen = []

        class FakeTokenizer:
            def encode(self, text, add_special_tokens):
                seen.append((text, add_special_tokens))
                return list(text) + ([0] if add_special_tokens else [])

        fake = types.ModuleType("transformers")
        fake.__version__ = "test"
        fake.AutoTokenizer = types.SimpleNamespace(from_pretrained=lambda *args, **kwargs: FakeTokenizer())
        with tempfile.TemporaryDirectory() as directory:
            first = Path(directory) / "first.md"
            second = Path(directory) / "second.md"
            first.write_text("a")
            second.write_text("b")
            base = ["measure", "--tokenizer", directory, "--model", "model",
                    "--tokenizer-id", "tokenizer", "--revision", "revision",
                    "--special-tokens", "include", "--separator", "\n\n",
                    "--knowledge-budget"]
            for budget, expected_exit in ((5, 0), (4, 1)):
                seen.clear()
                output = io.StringIO()
                args = base + [str(budget), str(first), str(second)]
                with patch.dict(sys.modules, {"transformers": fake}), patch.object(sys, "argv", args):
                    with contextlib.redirect_stdout(output):
                        exit_code = measure.main()
                result = json.loads(output.getvalue())
                self.assertEqual(exit_code, expected_exit)
                self.assertEqual(seen, [("a", True), ("b", True), ("a\n\nb", True)])
                self.assertEqual(result["joined"]["tokens"], 5)
                self.assertEqual(result["joined"]["sha256"], hashlib.sha256(b"a\n\nb").hexdigest())
                self.assertEqual(result["joined"]["within_budget"], expected_exit == 0)

    def test_budget_requires_explicit_separator(self):
        args = ["measure", "--tokenizer", ".", "--model", "model",
                "--tokenizer-id", "tokenizer", "--revision", "revision",
                "--special-tokens", "exclude", "--knowledge-budget", "5", "a.md"]
        with patch.object(sys, "argv", args), contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(SystemExit) as error:
                measure.main()
        self.assertEqual(error.exception.code, 2)


if __name__ == "__main__":
    unittest.main()
