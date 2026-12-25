#!/usr/bin/env python3
"""Report reference Markdown files not lexically reachable from their skill."""
import json
import posixpath
import re
from pathlib import Path, PurePosixPath
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[2]
LINK = re.compile(r"(?<!!)\[[^\]]*\]\(([^)\s]+)")
CODE_PATH = re.compile(r"`([^`\n]+\.md(?:#[^`\n]*)?)`")
FENCE = re.compile(r"^\s*(```|~~~)")


def targets(text):
    """Extract literal Markdown paths outside fenced code blocks."""
    fence = None
    for line in text.splitlines():
        match = FENCE.match(line)
        if match:
            if fence is None:
                fence = match.group(1)
            elif fence == match.group(1):
                fence = None
        elif fence is None:
            yield from LINK.findall(line)
            yield from CODE_PATH.findall(line)


def local_target(source, target, skill_root, available):
    target = unquote(target.split("#", 1)[0].split("?", 1)[0])
    if not target or target.startswith("/") or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", target):
        return []
    candidates = {
        posixpath.normpath(posixpath.join(posixpath.dirname(source), target)),
        posixpath.normpath(posixpath.join(skill_root, target)),
    }
    prefix = skill_root + "/"
    return sorted(path for path in candidates if path.startswith(prefix) and path in available)


def report(root, inventory):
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
            for target in targets(text):
                pending.extend(local_target(path, target, skill_root, available))
        skills.append({
            "skill": skill["name"],
            "reference_markdown_count": len(references),
            "reachable": sorted(references & visited),
            "unreached_candidates": sorted(references - visited),
        })
    return {
        "interpretation": "Literal local Markdown links and backticked paths outside fenced code; candidates require manual review and are not proof of orphaned content.",
        "skills": skills,
    }


if __name__ == "__main__":
    inventory = json.loads((ROOT / "docs" / "INVENTORY.json").read_text(encoding="utf-8"))
    print(json.dumps(report(ROOT, inventory), indent=2, ensure_ascii=False))
