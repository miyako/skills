#!/usr/bin/env python3
"""Build a reproducible canonical skillset ZIP from one committed revision."""
import argparse
import hashlib
import io
import json
import re
import subprocess
import tarfile
import zipfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[2]
PREFIX = "4d-skills/"
PROFILE_PATH = ".github/skills/bundles.json"
SKILL_PATH = re.compile(r"(?:skills/|(?:\.\./)+)([a-z0-9-]+)(?=/|[`#])")


def skill_mentions(text, names):
    return set(SKILL_PATH.findall(text)) & names


def build(revision, profile=None):
    commit = subprocess.check_output(
        ["git", "-C", str(ROOT), "rev-parse", "--verify", f"{revision}^{{commit}}"],
        text=True).strip()
    archive = subprocess.check_output(
        ["git", "-C", str(ROOT), "archive", "--format=tar", commit, "4d-skills"])
    files = {}
    with tarfile.open(fileobj=io.BytesIO(archive), mode="r:") as source:
        for member in source:
            if member.isdir():
                continue
            if not member.isfile() or not member.name.startswith(PREFIX):
                raise ValueError(f"unsupported archive entry: {member.name}")
            name = member.name[len(PREFIX):]
            if not name or ".." in PurePosixPath(name).parts:
                raise ValueError(f"unsafe archive entry: {member.name}")
            handle = source.extractfile(member)
            if handle is None:
                raise ValueError(f"cannot read archive entry: {member.name}")
            files[name] = (handle.read(), member.mode & 0o777)
    all_names = {name.split("/")[1] for name in files
                 if name.startswith("skills/") and name.endswith("/SKILL.md")
                 and len(name.split("/")) == 3}
    dependencies = {}
    for skill in sorted(all_names):
        prefix = f"skills/{skill}/"
        text = "\n".join(data.decode("utf-8") for name, (data, _) in files.items()
                         if name.startswith(prefix) and name.endswith(".md"))
        dependencies[skill] = sorted(skill_mentions(text, all_names) - {skill})
    configuration = {"kind": "complete canonical skillset"}
    if profile is not None:
        try:
            profile_data = subprocess.check_output(
                ["git", "-C", str(ROOT), "show", f"{commit}:{PROFILE_PATH}"],
                stderr=subprocess.PIPE)
        except subprocess.CalledProcessError as error:
            raise ValueError(
                f"cannot read {PROFILE_PATH} from revision {commit}: "
                f"{error.stderr.decode('utf-8', errors='replace').strip()}"
            ) from error
        profiles = json.loads(profile_data)
        if profile not in profiles:
            raise ValueError(f"unknown profile: {profile}")
        roots = profiles[profile]
        if not roots or set(roots) - all_names:
            raise ValueError(f"profile {profile} has missing or empty roots")
        router = files["AGENTS.md"][0].decode("utf-8")
        non_table = "\n".join(line for line in router.splitlines()
                              if not line.lstrip().startswith("|"))
        selected = set(roots) | skill_mentions(non_table, all_names)
        pending = list(selected)
        while pending:
            for dependency in dependencies[pending.pop()]:
                if dependency not in selected:
                    selected.add(dependency)
                    pending.append(dependency)
        lines = []
        for line in router.splitlines(keepends=True):
            if line.lstrip().startswith("|") and skill_mentions(line, all_names) - selected:
                continue
            lines.append(line)
        files["AGENTS.md"] = ("".join(lines).encode("utf-8"), files["AGENTS.md"][1])
        files = {name: content for name, content in files.items()
                 if not name.startswith("skills/") or name.split("/")[1] in selected}
        configuration = {
            "kind": "task-specific subset", "profile": profile, "roots": roots,
            "profile_source": f"{commit}:{PROFILE_PATH}",
            "router": "canonical AGENTS.md with table rows for excluded skills removed",
            "selection": "transitive explicit skill-path mentions, plus router non-table mentions",
            "limitations": "Path mentions are not declared dependencies; runtime requirements may be missing. MIGRATION.json covers the full canonical skillset.",
        }
    if "MANIFEST.json" in files:
        raise ValueError("canonical source already contains MANIFEST.json")
    manifest = {
        "format": 1,
        "source_revision": commit,
        "source_root": "4d-skills/",
        "configuration": configuration,
        "external_binaries": "not included",
        "skills": sorted(name.split("/")[1] for name in files
                         if name.startswith("skills/") and name.endswith("/SKILL.md")
                         and len(name.split("/")) == 3),
        "explicit_skill_links": {
            name: dependencies[name] for name in sorted(dependencies)
            if f"skills/{name}/SKILL.md" in files
        },
        "files": [{"path": name, "bytes": len(data),
                   "sha256": hashlib.sha256(data).hexdigest(),
                   "mode": f"{mode:04o}"}
                  for name, (data, mode) in sorted(files.items())],
    }
    files["MANIFEST.json"] = (
        (json.dumps(manifest, indent=2, ensure_ascii=False) + "\n").encode(), 0o644)
    result = io.BytesIO()
    with zipfile.ZipFile(result, "w", compression=zipfile.ZIP_STORED) as target:
        for name, (data, mode) in sorted(files.items()):
            info = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
            info.create_system = 3
            info.external_attr = (0o100000 | mode) << 16
            info.compress_type = zipfile.ZIP_STORED
            target.writestr(info, data)
    return result.getvalue()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--revision", default="HEAD", help="committed source revision")
    parser.add_argument("--profile", help="task profile from .github/skills/bundles.json")
    parser.add_argument("--output", required=True, type=Path, help="new ZIP path; never overwritten")
    args = parser.parse_args()
    payload = build(args.revision, args.profile)
    with args.output.open("xb") as out:
        out.write(payload)
    print(f"{args.output}: {len(payload)} bytes; sha256 {hashlib.sha256(payload).hexdigest()}")


if __name__ == "__main__":
    main()
