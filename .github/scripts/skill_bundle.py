#!/usr/bin/env python3
"""Build a reproducible canonical skillset ZIP from one committed revision."""
import argparse
import hashlib
import io
import json
import subprocess
import tarfile
import zipfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[2]
PREFIX = "4d-skills/"


def build(revision):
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
    if "MANIFEST.json" in files:
        raise ValueError("canonical source already contains MANIFEST.json")
    manifest = {
        "format": 1,
        "source_revision": commit,
        "source_root": "4d-skills/",
        "configuration": "complete canonical skillset, no external binaries",
        "skills": sorted(name.split("/")[1] for name in files
                         if name.startswith("skills/") and name.endswith("/SKILL.md")
                         and len(name.split("/")) == 3),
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
    parser.add_argument("--output", required=True, type=Path, help="new ZIP path; never overwritten")
    args = parser.parse_args()
    payload = build(args.revision)
    with args.output.open("xb") as out:
        out.write(payload)
    print(f"{args.output}: {len(payload)} bytes; sha256 {hashlib.sha256(payload).hexdigest()}")


if __name__ == "__main__":
    main()
