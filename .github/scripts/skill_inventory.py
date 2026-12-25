#!/usr/bin/env python3
"""Inventory the canonical skillset without modifying it.

The link graph records explicit path references, not required dependencies.
Run from any directory: python3 .github/scripts/skill_inventory.py > inventory.json
"""
import argparse
import json
import hashlib
import re
import subprocess
from pathlib import Path

import yaml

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


def inventory(base_revision="HEAD"):
    directories = sorted(p for p in SKILLS.iterdir() if (p / "SKILL.md").is_file())
    names = {p.name for p in directories}
    skills = []
    for directory in directories:
        path = directory / "SKILL.md"
        text = path.read_text(encoding="utf-8")
        header = text.split("\n---", 1)[0].removeprefix("---\n")
        metadata = yaml.safe_load(header)
        files = sorted(p for p in directory.rglob("*") if p.is_file())
        knowledge = "\n".join(p.read_text(encoding="utf-8") for p in files
                              if p.suffix.lower() == ".md")
        links = sorted(set(SKILL_PATH.findall(knowledge)) - {directory.name})
        references = [file_info(p) for p in files if "references" in p.relative_to(directory).parts]
        resources = [file_info(p) for p in files
                     if any(part in {"scripts", "assets", "templates", "examples"}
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
            "missing_explicit_skill_links": sorted(set(links) - names),
            "tool_paths_mentioned": sorted({f"tools/{a}/{b}" for a, b in TOOL_PATH.findall(knowledge)}),
            "version_mentions": sorted(set(VERSION.findall(knowledge)), key=str.lower),
            "status": status,
        })
    by_name = {s["name"]: s for s in skills}
    for skill in skills:
        for target in skill["skills_linked_to"]:
            if target in by_name:
                by_name[target]["skills_linking_to"].append(skill["name"])
    tracked = subprocess.check_output(
        ["git", "-C", str(ROOT), "ls-files", "-z"], text=True).split("\0")
    tracked_files = [ROOT / p for p in tracked if p and p != "docs/INVENTORY.json"
                     and (ROOT / p).is_file()
                     and not (ROOT / p).is_symlink()]
    markdown = [p for p in tracked_files if p.suffix.lower() == ".md"]
    return {
        "format": 1,
        "scope": "Working-tree content of tracked regular files; submodule contents and generated inventory excluded.",
        "base_revision": subprocess.check_output(
            ["git", "-C", str(ROOT), "rev-parse", "--verify",
             f"{base_revision}^{{commit}}"], text=True).strip(),
        "limitations": [
            "Token counts are not measured.",
            "Links are explicit path mentions in skill Markdown, not declared or required dependencies.",
            "Tool paths and version mentions are lexical matches, not a complete requirements audit.",
            "Status 'not assessed' does not mean complete; orphan and ownership analysis requires review.",
        ],
        "totals": {"tracked_regular_files": len(tracked_files),
                   "tracked_bytes": sum(p.stat().st_size for p in tracked_files),
                   "tracked_markdown_bytes": sum(p.stat().st_size for p in markdown),
                   "skill_count": len(skills),
                   "router": metrics(SKILLSET / "AGENTS.md")},
        "skills": skills,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base-revision", default="HEAD",
                        help="record this committed base revision (default: HEAD)")
    args = parser.parse_args()
    print(json.dumps(inventory(args.base_revision), indent=2, ensure_ascii=False))
