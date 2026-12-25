import contextlib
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
            args = ["measure", "--tokenizer", directory, "--model", "local-model",
                    "--revision", "local-revision", "--special-tokens", "exclude", str(source)]
            output = io.StringIO()
            with patch.dict(sys.modules, {"transformers": fake}), patch.object(sys, "argv", args):
                with contextlib.redirect_stdout(output):
                    measure.main()
            result = json.loads(output.getvalue())
        self.assertEqual(seen, [("a\r\nb\n", False)])
        self.assertEqual(result["files"][0]["tokens"], 3)
        self.assertFalse(result["revision_verified"])


if __name__ == "__main__":
    unittest.main()
