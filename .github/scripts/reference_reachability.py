#!/usr/bin/env python3
"""Report reference Markdown files not lexically reachable from their skill."""
import argparse
import json
import posixpath
import re
from pathlib import Path, PurePosixPath
from urllib.parse import unquote

from skill_inventory import inventory

ROOT = Path(__file__).resolve().parents[2]
LINK = re.compile(r"(?<!!)\[[^\]]*\]\(([^)\s]+)")
CODE_PATH = re.compile(r"`([^`\n]+\.md(?:#[^`\n]*)?)`")
FENCE = re.compile(r"^\s*(`{3,}|~{3,})(.*)$")


def targets(text):
    """Extract literal Markdown paths outside fenced code blocks."""
    fence = None
    for line in text.splitlines():
        match = FENCE.match(line)
        if match:
            marker, suffix = match.groups()
            if fence is None:
                fence = marker
            elif (marker[0] == fence[0] and len(marker) >= len(fence)
                  and not suffix.strip()):
                fence = None
        elif fence is None:
            for value in LINK.findall(line):
                yield "link", value
            for value in CODE_PATH.findall(line):
                yield "code", value


def local_target(source, kind, target, skill_root, available):
    target = unquote(target.split("#", 1)[0].split("?", 1)[0])
    if not target or target.startswith("/") or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", target):
        return []
    candidates = {posixpath.normpath(posixpath.join(posixpath.dirname(source), target))}
    if kind == "code":
        candidates.add(posixpath.normpath(posixpath.join(skill_root, target)))
    prefix = skill_root + "/"
    return sorted(path for path in candidates if path.startswith(prefix) and path in available)


def is_local_reference(source, kind, target, skill_root):
    target = unquote(target.split("#", 1)[0].split("?", 1)[0])
    if (not target.lower().endswith(".md") or any(c in target for c in "<>{}*?$|")
            or target.startswith("/") or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", target)):
        return False
    if kind == "code":
        if not target.startswith("references/"):
            return False
        path = posixpath.normpath(posixpath.join(skill_root, target))
    else:
        path = posixpath.normpath(posixpath.join(posixpath.dirname(source), target))
    return path.startswith(skill_root + "/")


def report(root, inventory):
    cross_lookup = {}
    for skill in inventory["skills"]:
        prefix = f"4d-skills/skills/{skill['name']}/"
        for item in skill["references"]:
            path = item["path"]
            if path.startswith(prefix + "references/") and path.lower().endswith(".md"):
                cross_lookup.setdefault(path[len(prefix):], set()).add(skill["name"])
    skills = []
    for skill in sorted(inventory["skills"], key=lambda item: item["name"]):
        entry = skill["path"]
        if not re.fullmatch(r"[a-z0-9-]+", skill["name"]):
            raise ValueError(f"invalid skill name: {skill['name']}")
        skill_root = f"4d-skills/skills/{skill['name']}"
        if entry != skill_root + "/SKILL.md":
            raise ValueError(f"invalid skill entry: {entry}")
        references = {item["path"] for item in skill["references"]
                      if item["path"].lower().endswith(".md")}
        for path in references:
            if (not path.startswith(skill_root + "/references/")
                    or str(PurePosixPath(path)) != path or ".." in PurePosixPath(path).parts):
                raise ValueError(f"invalid reference path: {path}")
        available = references | {entry}
        visited = set()
        unresolved = set()
        cross_owner = set()
        pending = [entry]
        while pending:
            path = pending.pop()
            if path in visited:
                continue
            visited.add(path)
            current = root
            for part in PurePosixPath(path).parts:
                current = current / part
                if current.is_symlink():
                    raise ValueError(f"reference path contains a symlink: {path}")
            text = current.read_text(encoding="utf-8")
            for kind, target in targets(text):
                found = local_target(path, kind, target, skill_root, available)
                pending.extend(found)
                if not found and is_local_reference(path, kind, target, skill_root):
                    key = target.split("#", 1)[0].split("?", 1)[0]
                    owners = sorted(cross_lookup.get(key, set()) - {skill["name"]})
                    if kind == "code" and owners:
                        cross_owner.add((path, target, tuple(owners)))
                    else:
                        unresolved.add((path, target))
        skills.append({
            "skill": skill["name"],
            "reference_markdown_count": len(references),
            "reachable": sorted(references & visited),
            "unreached_candidates": sorted(references - visited),
            "unresolved_candidates": [
                {"source": source, "target": target}
                for source, target in sorted(unresolved)
            ],
            "cross_owner_candidates": [
                {"source": source, "target": target, "possible_owners": list(owners)}
                for source, target, owners in sorted(cross_owner)
            ],
        })
    return {
        "interpretation": "Literal Markdown links and backticked paths outside fenced code; candidates and possible cross-skill owners require manual review and are not proof of missing or orphaned content.",
        "skills": skills,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inventory", type=Path,
                        help="read a saved inventory instead of inspecting the current tracked files")
    parser.add_argument("--check", action="store_true",
                        help="exit nonzero if any reference requires review")
    args = parser.parse_args()
    data = (json.loads(args.inventory.read_text(encoding="utf-8"))
            if args.inventory else inventory())
    result = report(ROOT, data)
    print(json.dumps(result, indent=2, ensure_ascii=False))
    needs_review = any(skill[key] for skill in result["skills"]
                       for key in ("unreached_candidates", "unresolved_candidates",
                                   "cross_owner_candidates"))
    return int(args.check and needs_review)


if __name__ == "__main__":
    raise SystemExit(main())
