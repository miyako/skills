#!/usr/bin/env python3
"""Exercise a generated profile with a loopback llama.cpp chat server."""
import argparse
import hashlib
import json
import re
import subprocess
import tempfile
import urllib.error
import urllib.request
from pathlib import Path
from urllib.parse import urlparse

import small_model_read

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / ".github/tests/small-model-routing.json"
SKILLS = ("4dproject", "4dcatalog", "4dorda", "4dform", "4dlang",
          "4dlsp", "4dcli", "4dcompile-errors", "4dmodernise", "canonical-router")
INSTRUCTIONS = (
    "For the task, select the primary skill. Call read_card for the primary skill; "
    "outside the nine cards, name the canonical skill or select canonical-router. Then call retrieve "
    "to list headings in the relevant canonical skill's SKILL.md, or AGENTS.md "
    "for canonical-router, or list the canonical skill. Then use retrieve to read one of those sections from "
    "the same file, with at most 15 lines. Finally respond with one JSON object with key primary "
    "and the selected card name. Start with { and end with }; do not use Markdown "
    "fences. Do not solve the task. Use tools instead of guessing."
)
TOOLS = [
    {"type": "function", "function": {
        "name": "read_card", "description": "Read a primary card, canonical skill scope, or canonical-router.",
        "parameters": {"type": "object", "properties": {
            "skill": {"type": "string"}}, "required": ["skill"]}}},
    {"type": "function", "function": {
        "name": "retrieve", "description": "List headings or read a bounded canonical section.",
        "parameters": {"type": "object", "properties": {
            "path": {"type": "string", "description": "Markdown path relative to canonical"},
            "section": {"type": "string", "description": "Exact heading; omit when listing"},
            "list": {"type": "boolean", "description": "List headings rather than read text"},
            "start": {"type": "integer", "description": "1-based offset within the section or heading list, not a source line number"},
            "lines": {"type": "integer", "description": "Number of lines; set to at most 15 for a section"}},
            "required": ["path"]}}},
]
FINISH = {"type": "function", "function": {
    "name": "finish", "description": "Return the selected primary skill.",
    "parameters": {"type": "object", "properties": {
        "primary": {"type": "string"}}, "required": ["primary"]}}}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def file_hash(path):
    result = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1024 * 1024), b""):
            result.update(block)
    return result.hexdigest()


def request(base, path, body=None):
    payload = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(base + path, data=payload,
                                 headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=180) as response:
        return json.load(response)


def http_error(error, stage):
    return {"stage": stage, "status": error.code,
            "body": error.read(4096).decode("utf-8", errors="replace")}


def checked_file(profile, manifest, name):
    entries = {item["path"]: item for item in manifest["files"]}
    if name not in entries:
        raise ValueError(f"unlisted profile file: {name}")
    base = profile.resolve()
    path = (base / name).resolve()
    if not path.is_relative_to(base) or not path.is_file():
        raise ValueError(f"invalid profile path: {name}")
    data = path.read_bytes()
    if digest(data) != entries[name]["sha256"]:
        raise ValueError(f"profile hash mismatch: {name}")
    return data


def execute_tool(profile, manifest, name, args):
    if not isinstance(args, dict):
        raise ValueError("tool arguments must be an object")
    if name == "read_card":
        if (set(args) != {"skill"} or not isinstance(args["skill"], str)
                or not re.fullmatch(r"[a-z0-9-]+", args["skill"])):
            raise ValueError("invalid card selection")
        skill = args["skill"]
        if skill == "canonical-router":
            checked_file(profile, manifest, "canonical/AGENTS.md")
            return small_model_read.select("AGENTS.md", count=30)
        if skill not in SKILLS:
            path = f"skills/{skill}/SKILL.md"
            data = checked_file(profile, manifest, f"canonical/{path}")
            sections = [title for _, level, title in small_model_read.headings(
                data.decode("utf-8").splitlines()) if level == 2]
            if not sections:
                raise ValueError(f"canonical skill has no level-two sections: {skill}")
            return small_model_read.select(
                path, section="Scope" if "Scope" in sections else sections[0], count=15)
        data = checked_file(profile, manifest, f"cards/{skill}.md")
        if len(data) > small_model_read.MAX_BYTES:
            raise ValueError("card exceeds output cap")
        return data.decode("utf-8")
    if name == "retrieve":
        if set(args) - {"path", "section", "list", "start", "lines"} or "path" not in args:
            raise ValueError("invalid retrieval arguments")
        if not isinstance(args["path"], str):
            raise ValueError("retrieval path must be a string")
        path = args["path"].removeprefix("canonical/")
        section = args.get("section")
        listing = args.get("list", False)
        start = args.get("start", 1)
        lines = args.get("lines", 40)
        if (section is not None and not isinstance(section, str)) or not isinstance(listing, bool):
            raise ValueError("invalid section or list")
        if type(start) is not int or type(lines) is not int or (listing and section):
            raise ValueError("invalid page or section selection")
        checked_file(profile, manifest, f"canonical/{path}")
        try:
            return small_model_read.select(path, section, start, lines, listing)
        except ValueError as error:
            if section and str(error).startswith("section must match"):
                candidates = small_model_read.select(path, start=1, count=15, listing=True)
                raise ValueError(f"{error}\nAvailable headings:\n{candidates}") from error
            raise
    raise ValueError(f"unknown tool: {name}")


def listed_headings(profile, manifest, events):
    seen = {}
    for event in events:
        if not event["ok"] or event["name"] != "retrieve":
            continue
        args = event["arguments"]
        if args.get("list") is True:
            path = args["path"].removeprefix("canonical/")
            output = execute_tool(profile, manifest, "retrieve", args)
            for line in output.splitlines():
                match = re.match(r"^\d+: #{1,6}\s+(.+)$", line)
                if match:
                    seen.setdefault(path, set()).add(match.group(1))
    return seen


def retrieval_satisfies_case(profile, manifest, events, case):
    prior = []
    owner = case.get("owner", case["expected"])
    owner_path = f"skills/{owner}/SKILL.md"
    for event in events:
        if event["ok"] and event["name"] == "retrieve":
            args = event["arguments"]
            path = args["path"].removeprefix("canonical/")
            section = args.get("section")
            if section and args.get("lines", 40) <= 15:
                plain = re.sub(r"^#{1,6}\s+", "", section)
                if plain in listed_headings(profile, manifest, prior).get(path, set()):
                    if path == owner_path:
                        return True
                    if (case["expected"] == "canonical-router" and path == "AGENTS.md"
                            and owner_path in execute_tool(profile, manifest, "retrieve", args)):
                        return True
        prior.append(event)
    return False


def committed_revision(path):
    relative = path.relative_to(ROOT).as_posix()
    revision = subprocess.check_output(
        ["git", "-C", str(ROOT), "rev-parse", "HEAD"], text=True).strip()
    result = subprocess.run(
        ["git", "-C", str(ROOT), "show", f"{revision}:{relative}"],
        stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    return revision if result.returncode == 0 and result.stdout == path.read_bytes() else None


def run_case(base, model, profile, manifest, router, case, seed, mode="auto"):
    messages = [{"role": "system", "content": router + "\n\n" + INSTRUCTIONS},
                {"role": "user", "content": case["prompt"]}]
    events = []
    usages = []
    fingerprints = []
    finish_reasons = []
    final = None
    phase = 0
    request_error = None
    for turn in range(8):
        body = {
            "model": model, "messages": messages,
            "temperature": 0.2, "top_p": 1.0, "top_k": 40,
            "seed": seed, "max_tokens": 256, "stream": False}
        if mode == "enforced" and phase >= 3:
            body["tools"] = [FINISH]
            body["tool_choice"] = {"type": "function", "function": {"name": "finish"}}
        else:
            body["tools"] = TOOLS
            if mode == "enforced":
                body["tools"] = [TOOLS[0] if phase == 0 else TOOLS[1]]
                body["tool_choice"] = {"type": "function", "function": {
                    "name": ("read_card" if phase == 0 else "retrieve")}}
        try:
            result = request(base, "/v1/chat/completions", body)
        except urllib.error.HTTPError as error:
            request_error = http_error(error, "initial")
            break
        usages.append(result["usage"])
        fingerprints.append(result.get("system_fingerprint"))
        finish_reasons.append(result["choices"][0]["finish_reason"])
        message = result["choices"][0]["message"]
        messages.append(message)
        calls = message.get("tool_calls") or []
        if mode == "enforced" and phase >= 3 and len(calls) == 1 \
                and calls[0]["function"]["name"] == "finish":
            final = calls[0]["function"]["arguments"]
            messages.append({"role": "tool", "tool_call_id": calls[0]["id"],
                             "content": "Recorded."})
            break
        if not calls:
            final = message.get("content") or ""
            break
        if len(calls) > 8:
            raise ValueError("model requested more than eight tools in one turn")
        for call in calls:
            function = call["function"]
            try:
                if mode == "enforced":
                    expected_tool = "read_card" if phase == 0 else "retrieve" if phase < 3 else "finish"
                    if function["name"] != expected_tool:
                        raise ValueError(f"expected {expected_tool}, got {function['name']}")
                args = json.loads(function["arguments"])
                if (mode == "enforced" and phase == 1 and isinstance(args, dict)
                        and args.get("list") is not True):
                    raise ValueError("list headings before reading a section")
                if (mode == "enforced" and phase == 2 and isinstance(args, dict)
                        and not args.get("section") and args.get("list") is not True):
                    raise ValueError("read a listed section or list headings in another file")
                output = execute_tool(profile, manifest, function["name"], args)
                if mode == "enforced" and phase == 2 and args.get("list") is not True:
                    path = args["path"].removeprefix("canonical/")
                    section = re.sub(r"^#{1,6}\s+", "", args.get("section", ""))
                    if args.get("lines", 40) > 15:
                        raise ValueError("set the lines argument to 15 or less when reading a section")
                    if section not in listed_headings(profile, manifest, events).get(path, set()):
                        raise ValueError("read a previously listed heading from the same file")
                event = {"name": function["name"], "arguments": args, "ok": True,
                         "output_bytes": len(output.encode()), "output_sha256": digest(output.encode())}
            except (ValueError, KeyError, TypeError, OSError) as error:
                output = f"ERROR: {str(error)[:512]}"
                event = {"name": function["name"], "arguments": function.get("arguments"),
                         "ok": False, "error": str(error)}
            events.append(event)
            messages.append({"role": "tool", "tool_call_id": call["id"], "content": output})
        if (mode == "enforced" and len(calls) == 1 and events[-1]["ok"] and phase < 3
                and not (phase == 2 and events[-1]["arguments"].get("list") is True)):
            phase += 1
    try:
        answer = json.loads(final) if final is not None else None
    except json.JSONDecodeError:
        answer = None
    selected = answer.get("primary") if isinstance(answer, dict) else None
    acceptable = {case["expected"]}
    if "owner" in case:
        acceptable.add(case["owner"])
    card_ok = any(e["ok"] and e["name"] == "read_card"
                  and e["arguments"]["skill"] in acceptable for e in events)
    retrieval_ok = retrieval_satisfies_case(profile, manifest, events, case)
    state_test = {"status": "not_run"}
    if final is not None:
        state = json.dumps(messages, ensure_ascii=False).encode()
        with tempfile.TemporaryFile() as checkpoint:
            checkpoint.write(state)
            checkpoint.seek(0)
            restored = json.load(checkpoint)
        restored.append({"role": "user", "content": (
            "Without calling tools, return a JSON object with key primary and the "
            "same primary skill you selected in the previous turn. Start with { "
            "and end with }; do not use Markdown fences.")})
        replay_body = {
            "model": model, "messages": restored,
            "temperature": 0.2, "top_p": 1.0, "top_k": 40,
            "seed": seed, "max_tokens": 128, "stream": False}
        if mode == "enforced":
            replay_body["tools"] = [FINISH]
            replay_body["tool_choice"] = {"type": "function", "function": {"name": "finish"}}
        else:
            replay_body["tools"] = TOOLS
        try:
            replay = request(base, "/v1/chat/completions", replay_body)
        except urllib.error.HTTPError as error:
            request_error = http_error(error, "replay")
            state_test = {"status": "fail", "checkpoint_sha256": digest(state)}
        else:
            response = replay["choices"][0]["message"]
            replay_calls = response.get("tool_calls") or []
            if (mode == "enforced" and len(replay_calls) == 1
                    and replay_calls[0]["function"]["name"] == "finish"):
                replay_text = replay_calls[0]["function"]["arguments"]
            else:
                replay_text = response.get("content") or ""
            try:
                replay_answer = json.loads(replay_text)
            except json.JSONDecodeError:
                replay_answer = None
            replay_selected = replay_answer.get("primary") if isinstance(replay_answer, dict) else None
            state_test = {"status": "pass" if replay_selected == selected and selected is not None
                          and (mode == "enforced" or not replay_calls) else "fail",
                          "checkpoint_sha256": digest(state), "selected": replay_selected,
                          "final": replay_text, "usage": replay["usage"],
                          "system_fingerprint": replay.get("system_fingerprint")}
    successful = [event["name"] for event in events if event["ok"]]
    recovered_pass = (selected in acceptable and card_ok and retrieval_ok
                      and len(successful) >= 3 and successful[0] == "read_card"
                      and all(name == "retrieve" for name in successful[1:])
                      and state_test["status"] == "pass")
    outcome = {"case": case["id"], "seed": seed, "expected": case["expected"],
               "selected": selected, "final": final, "tool_events": events,
               "usage_per_request": usages, "system_fingerprints": fingerprints,
               "finish_reasons": finish_reasons,
               "replay": state_test, "recovered_pass": recovered_pass,
               "passed": (recovered_pass and successful == ["read_card", "retrieve", "retrieve"]
                          and all(event["ok"] for event in events))}
    if request_error:
        outcome["request_error"] = request_error
    return outcome


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--profile", type=Path, required=True, help="unpacked profile directory")
    parser.add_argument("--model", type=Path, required=True, help="local GGUF loaded by server")
    parser.add_argument("--model-sha256", required=True, help="expected GGUF SHA-256")
    parser.add_argument("--server", default="http://127.0.0.1:18933")
    parser.add_argument("--seeds", default="41,42,43")
    parser.add_argument("--fixtures", type=Path, default=FIXTURES,
                        help="routing fixture JSON within this repository")
    parser.add_argument("--case", help="run one fixture ID instead of the full set")
    parser.add_argument("--mode", choices=("auto", "enforced"), default="auto",
                        help="voluntary tool use or host-enforced card, retrieval and JSON phases")
    parser.add_argument("--output", type=Path, required=True, help="new JSON report, never overwritten")
    args = parser.parse_args()
    url = urlparse(args.server)
    if url.scheme != "http" or url.hostname != "127.0.0.1" or not url.port or url.path or url.query:
        parser.error("--server must be a loopback http://127.0.0.1:PORT URL")
    try:
        if args.output.exists():
            raise ValueError("output already exists")
        seeds = [int(value) for value in args.seeds.split(",")]
        if len(set(seeds)) != len(seeds) or not seeds:
            raise ValueError("seeds must be distinct")
        model = str(args.model.resolve(strict=True))
        if file_hash(Path(model)) != args.model_sha256:
            raise ValueError("GGUF SHA-256 mismatch")
        profile = args.profile.resolve(strict=True)
        manifest_bytes = (profile / "MANIFEST.json").read_bytes()
        manifest = json.loads(manifest_bytes)
        router = checked_file(profile, manifest, "AGENTS.md").decode()
        if checked_file(profile, manifest, "small_model_read.py") != Path(small_model_read.__file__).read_bytes():
            raise ValueError("profile reader differs from the harness reader")
        small_model_read.ROOT = profile / "canonical"
        models = request(args.server, "/v1/models")["data"]
        matches = [entry for entry in models if entry["id"] == model]
        if len(matches) != 1 or matches[0]["meta"]["n_ctx"] != 32768:
            raise ValueError("server must report the specified model and 32768 context")
        fixture_path = args.fixtures.resolve(strict=True)
        if not fixture_path.is_relative_to(ROOT.resolve()):
            raise ValueError("fixtures must be within the repository")
        fixtures = json.loads(fixture_path.read_bytes())
        if args.case:
            fixtures = [case for case in fixtures if case["id"] == args.case]
            if len(fixtures) != 1:
                raise ValueError("case must match exactly one fixture")
        results = [run_case(args.server, model, profile, manifest, router, case, seed, args.mode)
                   for case in fixtures for seed in seeds]
        report = {"profile_manifest_sha256": digest(manifest_bytes),
                  "source_revision": manifest["source_revision"],
                  "router_sha256": digest(router.encode()),
                  "fixture_sha256": digest(fixture_path.read_bytes()),
                  "fixture_path": fixture_path.relative_to(ROOT).as_posix(),
                  "fixture_revision": committed_revision(fixture_path),
                  "case_filter": args.case,
                  "harness_sha256": file_hash(Path(__file__)),
                  "harness_revision": committed_revision(Path(__file__).resolve()),
                  "model_sha256": args.model_sha256, "model_file": Path(model).name,
                  "server_model_meta": matches[0]["meta"],
                  "settings": {"temperature": 0.2, "top_p": 1.0, "top_k": 40,
                               "max_tokens": 256, "context": 32768, "seeds": seeds,
                               "mode": args.mode},
                  "limits": "Model identity is server-reported; this tests routing/tools, not task correctness.",
                  "results": results}
        with args.output.open("x", encoding="utf-8") as handle:
            json.dump(report, handle, indent=2, ensure_ascii=False)
            handle.write("\n")
        passed = sum(item["passed"] for item in results)
        errors = sum("request_error" in item for item in results)
        print(f"{passed}/{len(results)} passed; {errors} HTTP errors; report: {args.output}")
        return int(passed != len(results))
    except (OSError, ValueError, KeyError, TypeError, urllib.error.URLError) as error:
        parser.exit(2, f"small-model-harness: {error}\n")


if __name__ == "__main__":
    raise SystemExit(main())
