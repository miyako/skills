#!/usr/bin/env python3
"""Plan or apply reviewed replacements for obsolete 4D button commands."""

# Replacement approach adapted from miyako/fixerupper; see ../THIRD_PARTY_LICENSE.
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import tempfile


COMMAND = re.compile(
    r"(?<![.\w$<>])(?:_O_)?(?P<action>ENABLE|DISABLE)[ \t]+BUTTON"
    r"(?!\w)(?:[ \t]*:C(?P<number>\d+))?",
    re.IGNORECASE,
)
UNRECOGNIZED_TOKEN = re.compile(r":C(?:192|193)\b", re.IGNORECASE)
VARIABLE = re.compile(r"(?:<>|\$)?[^\W\d]\w*", re.UNICODE)
QUOTED = re.compile(r'"(?:[^"\\]|\\.|"")*"')


def quoted_end(text, start):
    i = start + 1
    while i < len(text):
        if text[i] == "\\":
            i += 2
        elif text[i] == '"':
            if i + 1 < len(text) and text[i + 1] == '"':
                i += 2
            else:
                return i + 1
        else:
            i += 1
    return None


def scan_text(text, relative):
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    candidates, skipped = [], []
    i = 0
    while i < len(text):
        if text.startswith("//", i):
            end = text.find("\n", i)
            i = len(text) if end < 0 else end
            continue
        if text.startswith("/*", i):
            end = text.find("*/", i + 2)
            if end < 0:
                skipped.append({"file": relative, "line": text.count("\n", 0, i) + 1, "reason": "unterminated block comment"})
                break
            i = end + 2
            continue
        if text[i] == '"':
            end = quoted_end(text, i)
            if end is None:
                skipped.append({"file": relative, "line": text.count("\n", 0, i) + 1, "reason": "unterminated string"})
                break
            i = end
            continue
        match = COMMAND.match(text, i)
        if not match:
            token = UNRECOGNIZED_TOKEN.match(text, i)
            if token:
                skipped.append({
                    "file": relative, "line": text.count("\n", 0, i) + 1,
                    "reason": "unrecognized command spelling or syntax for " + token.group(),
                })
                i = token.end()
                continue
            i += 1
            continue
        start = i
        line = text.count("\n", 0, start) + 1
        i = match.end()
        while i < len(text) and text[i] in " \t":
            i += 1
        if i >= len(text) or text[i] != "(":
            skipped.append({"file": relative, "line": line, "reason": "unsupported command syntax"})
            continue
        i += 1
        argument_start = i
        depth = 1
        while i < len(text) and depth:
            if text[i] == '"':
                end = quoted_end(text, i)
                if end is None:
                    break
                i = end
            elif text.startswith("//", i) or text.startswith("/*", i):
                break
            elif text[i] == "(":
                depth += 1
                i += 1
            elif text[i] == ")":
                depth -= 1
                i += 1
            else:
                i += 1
        if depth:
            skipped.append({"file": relative, "line": line, "reason": "unterminated or commented argument"})
            continue
        original = text[start:i]
        argument = text[argument_start:i - 1].strip()
        action = match.group("action").upper()
        number = match.group("number")
        if number and number != ("192" if action == "ENABLE" else "193"):
            reason = "command name and numeric identifier disagree"
        elif not number and not match.group().upper().startswith("_O_"):
            reason = "bare spelling may be a project method; verify command identity"
        elif "\n" in original or "\r" in original:
            reason = "multiline call"
        elif VARIABLE.fullmatch(argument):
            reason = None
            new_argument = argument
        else:
            star = re.fullmatch(r"\*\s*;\s*(.*)", argument)
            if star and QUOTED.fullmatch(star.group(1).strip()):
                reason = None
                new_argument = "*; " + star.group(1).strip()
            else:
                reason = "dynamic, complex or unrecognized target"
        if reason:
            skipped.append({"file": relative, "line": line, "original": original, "reason": reason})
            continue
        replacement = f"OBJECT SET ENABLED({new_argument}; {'True' if action == 'ENABLE' else 'False'})"
        candidates.append({
            "file": relative, "line": line, "start": start, "end": i,
            "fileSha256": digest, "original": original, "replacement": replacement,
            "approved": False,
        })
    return candidates, skipped


def make_plan(root):
    candidates, skipped = [], []
    for path in sorted(root.rglob("*.4dm")):
        relative = path.relative_to(root)
        if path.is_symlink() or any(parent.is_symlink() for parent in path.parents if parent != root and root in parent.parents):
            skipped.append({"file": str(relative), "reason": "symbolic link"})
            continue
        try:
            text = path.read_bytes().decode("utf-8")
        except (OSError, UnicodeError) as exc:
            raise ValueError(f"cannot read {relative}: {exc}") from exc
        found, rejected = scan_text(text, relative.as_posix())
        candidates.extend(found)
        skipped.extend(rejected)
    return {
        "version": 1, "root": str(root),
        "scopeWarning": "Legacy commands can affect all instances of a variable; OBJECT SET ENABLED affects the current form. Review every occurrence.",
        "candidates": candidates, "skipped": skipped,
    }


def apply_plan(root, reviewed):
    if not isinstance(reviewed, dict) or reviewed.get("version") != 1 or reviewed.get("root") != str(root):
        raise ValueError("plan version or root does not match")
    if not isinstance(reviewed.get("candidates"), list):
        raise ValueError("plan must contain a candidate list")
    current = make_plan(root)
    expected = {(x["file"], x["start"]): x for x in current["candidates"]}
    selected = {}
    for item in reviewed.get("candidates", []):
        if not isinstance(item, dict) or not isinstance(item.get("approved"), bool):
            raise ValueError("every candidate must have a boolean approved field")
        if not item["approved"]:
            continue
        key = (item.get("file"), item.get("start"))
        actual = expected.get(key)
        if actual is None or any(item.get(k) != v for k, v in actual.items() if k != "approved"):
            raise ValueError(f"approved candidate is stale or modified: {key}")
        if key in selected:
            raise ValueError(f"duplicate approved candidate: {key}")
        selected[key] = actual
    by_file = {}
    for item in selected.values():
        by_file.setdefault(item["file"], []).append(item)
    changes = {}
    for relative, entries in by_file.items():
        path = root / relative
        text = path.read_bytes().decode("utf-8")
        if hashlib.sha256(text.encode("utf-8")).hexdigest() != entries[0]["fileSha256"]:
            raise ValueError(f"file changed since planning: {relative}")
        for item in sorted(entries, key=lambda x: x["start"], reverse=True):
            text = text[:item["start"]] + item["replacement"] + text[item["end"]:]
        changes[path] = text.encode("utf-8")
    staged = []
    try:
        for path, content in changes.items():
            fd, name = tempfile.mkstemp(prefix=".enable-button-", dir=path.parent)
            staged.append((path, Path(name)))
            with os.fdopen(fd, "wb") as stream:
                stream.write(content)
            os.chmod(name, path.stat().st_mode & 0o777)
        for path, temporary in staged:
            os.replace(temporary, path)
    finally:
        for _, temporary in staged:
            if temporary.exists():
                temporary.unlink()
    return {"applied": len(selected), "files": len(changes), "unapproved": len(reviewed.get("candidates", [])) - len(selected)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", required=True, type=Path, help="copied project Sources directory")
    parser.add_argument("--apply-reviewed", type=Path, help="JSON plan with individually approved candidates")
    parser.add_argument("--confirm-isolated-copy", action="store_true")
    args = parser.parse_args()
    if args.root.is_symlink():
        parser.error("--root must not be a symbolic link")
    root = args.root.resolve()
    if not root.is_dir():
        parser.error("--root must be an existing directory")
    if args.apply_reviewed and not args.confirm_isolated_copy:
        parser.error("applying requires --confirm-isolated-copy")
    try:
        if args.apply_reviewed:
            reviewed = json.loads(args.apply_reviewed.read_text(encoding="utf-8"))
            result = apply_plan(root, reviewed)
        else:
            result = make_plan(root)
    except (OSError, UnicodeError, ValueError, KeyError, TypeError, json.JSONDecodeError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1
    print(json.dumps(result, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
