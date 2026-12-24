#!/usr/bin/env python3
"""Report non-secret GitHub OIDC claims for Windows signing enrollment."""

import base64
import json
import os
from pathlib import Path
import sys
import urllib.error
import urllib.parse
import urllib.request


EXPECTED_REPOSITORY = "miyako/skills"
EXPECTED_REPOSITORY_ID = "1351198805"
EXPECTED_OWNER_ID = "1725068"
EXPECTED_REF = "refs/heads/main"
EXPECTED_EVENT = "workflow_dispatch"
AUDIENCE = "api://AzureADTokenExchange"
CLAIMS = (
    "sub",
    "repository",
    "repository_id",
    "repository_owner_id",
    "ref",
    "event_name",
    "workflow_ref",
)


class IdentityError(Exception):
    pass


def decode_claims(token):
    parts = token.split(".")
    if len(parts) != 3:
        raise IdentityError("GitHub OIDC response did not contain a JWT")
    payload = parts[1].replace("-", "+").replace("_", "/")
    payload += "=" * ((4 - len(payload) % 4) % 4)
    try:
        claims = json.loads(base64.b64decode(payload))
    except (ValueError, json.JSONDecodeError) as error:
        raise IdentityError("GitHub OIDC token payload is invalid") from error
    if not isinstance(claims, dict):
        raise IdentityError("GitHub OIDC token claims are invalid")
    return claims


def expected_workflow_ref():
    return f"{EXPECTED_REPOSITORY}/.github/workflows/windows-signing-identity.yml@{EXPECTED_REF}"


def verified_claims(claims):
    expected = {
        "repository": EXPECTED_REPOSITORY,
        "repository_id": EXPECTED_REPOSITORY_ID,
        "repository_owner_id": EXPECTED_OWNER_ID,
        "ref": EXPECTED_REF,
        "event_name": EXPECTED_EVENT,
        "workflow_ref": expected_workflow_ref(),
    }
    if not isinstance(claims.get("sub"), str) or not claims["sub"]:
        raise IdentityError("GitHub OIDC subject is missing")
    for name, value in expected.items():
        if str(claims.get(name, "")) != value:
            raise IdentityError(f"GitHub OIDC claim mismatch: {name}")
    return {name: claims[name] for name in CLAIMS}


def request_claims():
    endpoint = os.environ.get("ACTIONS_ID_TOKEN_REQUEST_URL")
    request_token = os.environ.get("ACTIONS_ID_TOKEN_REQUEST_TOKEN")
    if not endpoint or not request_token:
        raise IdentityError("GitHub Actions did not provide an OIDC request")
    parsed = urllib.parse.urlsplit(endpoint)
    query = urllib.parse.parse_qsl(parsed.query, keep_blank_values=True)
    query.append(("audience", AUDIENCE))
    url = urllib.parse.urlunsplit(
        (parsed.scheme, parsed.netloc, parsed.path, urllib.parse.urlencode(query), parsed.fragment)
    )
    request = urllib.request.Request(url, headers={
        "Authorization": f"Bearer {request_token}",
        "Accept": "application/json",
    })
    with urllib.request.urlopen(request, timeout=30) as response:
        value = json.load(response).get("value")
    if not isinstance(value, str) or not value:
        raise IdentityError("GitHub OIDC response did not contain a token")
    return verified_claims(decode_claims(value))


def main():
    try:
        claims = request_claims()
        report = json.dumps(claims, indent=2, sort_keys=True)
        summary = Path(os.environ["GITHUB_STEP_SUMMARY"])
        with summary.open("a", encoding="utf-8") as output:
            output.write("## Observed Windows signing identity\n\n")
            output.write("Verified non-secret claims from this main-branch run:\n\n")
            output.write(f"```json\n{report}\n```\n")
        print(report)
    except (IdentityError, OSError, KeyError, ValueError, urllib.error.URLError) as error:
        print(f"Windows signing identity probe failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
