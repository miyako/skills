#!/usr/bin/env python3
"""Offline tests for the Windows signing identity probe."""

import base64
import importlib.util
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch


SPEC = importlib.util.spec_from_file_location(
    "identity_probe", Path(__file__).with_name("report_windows_signing_identity.py"),
)
probe = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(probe)


def jwt(claims):
    payload = base64.urlsafe_b64encode(json.dumps(claims).encode()).decode().rstrip("=")
    return f"header.{payload}.signature"


class IdentityProbeTests(unittest.TestCase):
    def claims(self):
        return {
            "sub": "observed-subject",
            "repository": probe.EXPECTED_REPOSITORY,
            "repository_id": probe.EXPECTED_REPOSITORY_ID,
            "repository_owner_id": probe.EXPECTED_OWNER_ID,
            "ref": probe.EXPECTED_REF,
            "event_name": probe.EXPECTED_EVENT,
            "workflow_ref": probe.expected_workflow_ref(),
            "aud": probe.AUDIENCE,
        }

    def test_only_verified_non_secret_claims_are_reported(self):
        class Response:
            def __enter__(self):
                return self

            def __exit__(self, *_):
                return False

            def read(self):
                return json.dumps({"value": jwt(self.claims)}).encode()

            def __init__(self, claims):
                self.claims = claims

        with tempfile.TemporaryDirectory() as directory:
            summary = Path(directory) / "summary.md"
            environment = {
                "ACTIONS_ID_TOKEN_REQUEST_URL": "https://example.invalid/oidc?existing=1",
                "ACTIONS_ID_TOKEN_REQUEST_TOKEN": "request-secret",
                "GITHUB_STEP_SUMMARY": str(summary),
            }
            with patch.dict(os.environ, environment, clear=True), patch.object(
                probe.urllib.request, "urlopen", side_effect=lambda request, timeout:
                Response(self.claims())
            ) as urlopen, patch("builtins.print") as output:
                self.assertEqual(probe.main(), 0)
            self.assertIn("audience=api%3A%2F%2FAzureADTokenExchange", urlopen.call_args.args[0].full_url)
            report = summary.read_text()
            self.assertIn("observed-subject", report)
            self.assertNotIn("request-secret", report)
            self.assertNotIn("header.", report)
            self.assertNotIn("aud", report)
            self.assertNotIn("request-secret", str(output.call_args))

    def test_rejects_unexpected_repository_or_ref(self):
        claims = self.claims()
        claims["repository_id"] = "1"
        with self.assertRaisesRegex(probe.IdentityError, "repository_id"):
            probe.verified_claims(claims)
        claims = self.claims()
        claims["ref"] = "refs/heads/feature"
        with self.assertRaisesRegex(probe.IdentityError, "ref"):
            probe.verified_claims(claims)


if __name__ == "__main__":
    unittest.main()
