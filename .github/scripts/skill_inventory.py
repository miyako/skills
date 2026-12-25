#!/usr/bin/env python3
"""Inventory the canonical skillset without modifying it.

The link graph records explicit path references, not required dependencies.
Run from any directory: python3 .github/scripts/skill_inventory.py > inventory.json
"""
import argparse
import json
import hashlib
import os
import re
import subprocess
from pathlib import Path

import yaml

from skill_bundle import skill_mentions

ROOT = Path(__file__).resolve().parents[2]
SKILLSET = ROOT / "4d-skills"
SKILLS = SKILLSET / "skills"
SKILL_PATH = re.compile(r"(?:skills/|\.\./)([a-z0-9-]+)/SKILL\.md")
SCHEMA_PATH = re.compile(r"schemas/[a-zA-Z0-9_./-]+")
TOOL_PATH = re.compile(r"tools/([a-z0-9-]+)/([a-zA-Z0-9_.-]+)")
VERSION = re.compile(r"(?i)\b(?:4D|tool4d|compatibilityVersion)\s+"
                     r"(?:\d+(?:\.\d+)?(?:\s+R\d+)?|[0-9]{4})\b")


def metrics(path):
    data = path.read_bytes()
    text = data.decode("utf-8")
    return {"bytes": len(data), "lines": len(text.splitlines()),
            "words": len(text.split())}


def group(name):
    if name.startswith("technote-"):
        return "technical-note localisation"
    if name.startswith("demo-"):
        return "demonstrations"
    if name == "create-new-application-from-brief":
        return "application challenges"
    if name in {"4dform", "4dcss", "polish-ui-pass", "4dstartup"}:
        return "forms and UI"
    if name in {"4dcatalog", "4dorda", "4dlang", "4dmethods", "4dmodernise"}:
        return "language and database development"
    if name in {"4dplugin"}:
        return "plugin development"
    if name in {"4dproject", "4dsettings", "4dcomponents", "4dconversion"}:
        return "project and artifact management"
    return "tooling and development"


def file_info(path):
    data = path.read_bytes()
    return {"path": path.relative_to(ROOT).as_posix(), "bytes": len(data),
            "sha256": hashlib.sha256(data).hexdigest()}


def tracked_file_info(root, name, mode, object_id):
    """Describe the tracked entry without following symlinks or submodules."""
    path = root / name
    result = {"path": name, "index_mode": mode}
    if name == "docs/INVENTORY.json":
        result["kind"] = "generated-inventory"
        return result
    result["index_object"] = object_id
    if mode == "160000":
        result.update(kind="submodule", worktree_present=path.exists())
    elif path.is_symlink():
        result.update(kind="symlink", target=os.readlink(path))
    elif path.is_file():
        data = path.read_bytes()
        result.update(kind="file", bytes=len(data),
                      sha256=hashlib.sha256(data).hexdigest(),
                      executable=bool(path.stat().st_mode & 0o111))
    elif path.exists():
        result["kind"] = "other"
    else:
        result["kind"] = "missing"
    return result


def tracked_entries(root):
    raw = subprocess.check_output(
        ["git", "-C", str(root), "ls-files", "--stage", "-z"])
    result = []
    for entry in raw.split(b"\0"):
        if not entry:
            continue
        metadata, name = entry.split(b"\t", 1)
        mode, object_id, stage = metadata.decode("ascii").split()
        if stage != "0":
            raise ValueError(f"unmerged tracked entry: {os.fsdecode(name)}")
        result.append(tracked_file_info(root, os.fsdecode(name), mode, object_id))
    return result


def inventory(base_revision="HEAD"):
    tracked = tracked_entries(ROOT)
    tracked_files = [ROOT / item["path"] for item in tracked if item["kind"] == "file"]
    directories = sorted(path.parent for path in tracked_files
                         if path.name == "SKILL.md" and path.parent.parent == SKILLS)
    names = {p.name for p in directories}
    skills = []
    for directory in directories:
        path = directory / "SKILL.md"
        text = path.read_text(encoding="utf-8")
        header = text.split("\n---", 1)[0].removeprefix("---\n")
        metadata = yaml.safe_load(header)
        files = sorted(path for path in tracked_files if path.is_relative_to(directory))
        knowledge = "\n".join(p.read_text(encoding="utf-8") for p in files
                              if p.suffix.lower() == ".md")
        links = sorted(skill_mentions(knowledge, names) - {directory.name})
        references = [file_info(p) for p in files if "references" in p.relative_to(directory).parts]
        resources = [file_info(p) for p in files
                     if any(part in {"scripts", "assets", "templates", "examples", "tests"}
                            for part in p.relative_to(directory).parts)]
        status = "placeholder" if "placeholder" in metadata["description"].lower() else (
            "specially scoped" if directory.name.startswith(("demo-", "technote-")) else "not assessed")
        skills.append({
            "name": directory.name, "path": path.relative_to(ROOT).as_posix(),
            "group": group(directory.name), "purpose": metadata["description"].strip(),
            "description": metadata["description"].strip(), **metrics(path),
            "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
            "tokens": None, "references": references, "resources": resources,
            "schemas_mentioned": sorted(set(SCHEMA_PATH.findall(knowledge))),
            "skills_linked_to": links, "skills_linking_to": [],
            "missing_explicit_skill_links": sorted(set(SKILL_PATH.findall(knowledge)) - names),
            "tool_paths_mentioned": sorted({f"tools/{a}/{b}" for a, b in TOOL_PATH.findall(knowledge)}),
            "version_mentions": sorted(set(VERSION.findall(knowledge)), key=str.lower),
            "status": status,
        })
    by_name = {s["name"]: s for s in skills}
    for skill in skills:
        for target in skill["skills_linked_to"]:
            if target in by_name:
                by_name[target]["skills_linking_to"].append(skill["name"])
    markdown = [p for p in tracked_files if p.suffix.lower() == ".md"]
    return {
        "format": 1,
        "scope": "Tracked entries and working-tree file contents; submodule contents and generated inventory content excluded.",
        "base_revision": subprocess.check_output(
            ["git", "-C", str(ROOT), "rev-parse", "--verify",
             f"{base_revision}^{{commit}}"], text=True).strip(),
        "limitations": [
            "Token counts are not measured.",
            "Links use the bundle generator's explicit skill-path mentions, not declared or required dependencies.",
            "Missing-skill detection covers explicit SKILL.md paths only.",
            "Tool paths and version mentions are lexical matches, not a complete requirements audit.",
            "Status 'not assessed' does not mean complete; orphan and ownership analysis requires review.",
            "The generated inventory has no self-hash; submodule contents and untracked files are not inventoried.",
        ],
        "totals": {"tracked_regular_files": len(tracked_files),
                   "tracked_bytes": sum(p.stat().st_size for p in tracked_files),
                   "tracked_markdown_bytes": sum(p.stat().st_size for p in markdown),
                   "skill_count": len(skills),
                   "router": metrics(SKILLSET / "AGENTS.md")},
        "skills": skills,
        "tracked_entries": tracked,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base-revision", default="HEAD",
                        help="record this committed base revision (default: HEAD)")
    args = parser.parse_args()
    print(json.dumps(inventory(args.base_revision), indent=2, ensure_ascii=False))
