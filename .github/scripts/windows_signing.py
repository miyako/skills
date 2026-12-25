#!/usr/bin/env python3
"""Stage unsigned Windows release executables and reinsert signed copies."""

import argparse
from io import BytesIO
import json
from pathlib import Path
import tarfile
import tempfile
import zipfile


# The central signing policy authorizes these exact paths. Keep this mapping in
# sync with policy/signing-policy.json in miyako/4d-windows-signing.
ARCHIVE_EXES = {
    "jq-windows-x64.tar.xz": ("jq.exe",),
    "jq-windows-arm64.tar.xz": ("jq.exe",),
    "xmllint-windows-x64.tar.xz": ("xmllint.exe",),
    "xsltproc-windows-x64.tar.xz": ("xsltproc.exe",),
    "xmllint-windows-arm64.tar.xz": ("xmllint.exe",),
    "xsltproc-windows-arm64.tar.xz": ("xsltproc.exe",),
    "boon-windows-x64.tar.xz": ("boon.exe",),
    "boon-windows-arm64.tar.xz": ("boon.exe",),
    "4d-language-classic-windows-x64.tar.xz": ("4d-language-classic.exe",),
    "4d-language-classic-windows-arm64.tar.xz": ("4d-language-classic.exe",),
    "4d-language-oop-windows-x64.tar.xz": ("4d-language-oop.exe",),
    "4d-language-oop-windows-arm64.tar.xz": ("4d-language-oop.exe",),
    "tool4d-lsp-stdio-windows-x64.tar.xz": ("tool4d-lsp-stdio.exe",),
    "tool4d-lsp-stdio-windows-arm64.tar.xz": ("tool4d-lsp-stdio.exe",),
    "4d-catalog-diagram-windows-x64.tar.xz": ("4d-catalog-diagram.exe",),
    "4d-catalog-diagram-windows-arm64.tar.xz": ("4d-catalog-diagram.exe",),
    "fourdform-windows-x64.zip": ("fourdform.exe",),
    "fourdform-windows-arm64.zip": ("fourdform.exe",),
    "fmp2json-windows-x64.tar.xz": ("fmp2json.exe",),
    "fmp2sqlite-windows-x64.tar.xz": ("fmp2sqlite.exe",),
    "jetdb-windows-x64.tar.xz": ("jetdb.exe",),
    "dbf2json-windows-x64.tar.xz": ("dbf2json.exe",),
    "px2json-windows-x64.tar.xz": ("px2json.exe",),
    "sqlite2json-windows-x64.tar.xz": ("sqlite2json.exe",),
    "tps2json-windows-x64.tar.xz": ("tps2json.exe",),
    "ixf2json-windows-x64.tar.xz": ("ixf2json.exe",),
}


class SigningError(Exception):
    pass


def require(condition, message):
    if not condition:
        raise SigningError(message)


def stem(name):
    for suffix in (".tar.xz", ".zip"):
        if name.endswith(suffix):
            return name[: -len(suffix)]
    raise SigningError(f"Unsupported Windows archive: {name}")


def expected_files():
    return {
        f"{stem(archive)}/{exe}"
        for archive, exes in ARCHIVE_EXES.items()
        for exe in exes
    }


def find_archives(downloads):
    found = {}
    for path in downloads.rglob("*"):
        if path.is_file() and path.name in ARCHIVE_EXES:
            found.setdefault(path.name, []).append(path)
    require(set(found) == set(ARCHIVE_EXES),
            f"Windows archive inventory mismatch: missing={sorted(set(ARCHIVE_EXES) - set(found))}, "
            f"unexpected={sorted(set(found) - set(ARCHIVE_EXES))}")
    for name, paths in found.items():
        require(len(paths) == 1, f"Duplicate Windows archive: {name}")
    return {name: paths[0] for name, paths in found.items()}


def read_archive_exes(path):
    if path.name.endswith(".tar.xz"):
        with tarfile.open(path, "r:xz") as archive:
            members = {member.name: member for member in archive.getmembers()}
            values = {}
            for exe in ARCHIVE_EXES[path.name]:
                member = members.get(exe)
                require(member is not None and member.isfile(),
                        f"{path.name} is missing {exe}")
                stream = archive.extractfile(member)
                require(stream is not None, f"{path.name} cannot read {exe}")
                values[exe] = stream.read()
            return values
    with zipfile.ZipFile(path) as archive:
        names = set(archive.namelist())
        values = {}
        for exe in ARCHIVE_EXES[path.name]:
            require(exe in names, f"{path.name} is missing {exe}")
            values[exe] = archive.read(exe)
        return values


def write_tar(path, replacements):
    with tarfile.open(path, "r:xz") as source:
        entries = []
        for member in source.getmembers():
            data = None
            if member.isfile():
                stream = source.extractfile(member)
                require(stream is not None, f"Cannot read {path.name}:{member.name}")
                data = replacements.get(member.name, stream.read())
                member.size = len(data)
            entries.append((member, data))
    with tempfile.NamedTemporaryFile(dir=path.parent, suffix=".tar.xz", delete=False) as temp:
        temporary = Path(temp.name)
    try:
        with tarfile.open(temporary, "w:xz", preset=9) as target:
            for member, data in entries:
                target.addfile(member, None if data is None else BytesIO(data))
        temporary.replace(path)
    finally:
        temporary.unlink(missing_ok=True)


def write_zip(path, replacements):
    with zipfile.ZipFile(path) as source:
        entries = [(info, source.read(info)) for info in source.infolist()]
    with tempfile.NamedTemporaryFile(dir=path.parent, suffix=".zip", delete=False) as temp:
        temporary = Path(temp.name)
    try:
        with zipfile.ZipFile(temporary, "w") as target:
            for info, data in entries:
                target.writestr(info, replacements.get(info.filename, data))
        temporary.replace(path)
    finally:
        temporary.unlink(missing_ok=True)


def stage(downloads, output):
    output.mkdir(parents=True, exist_ok=False)
    archives = find_archives(downloads)
    for name, path in sorted(archives.items()):
        for exe, data in read_archive_exes(path).items():
            destination = output / stem(name) / exe
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(data)
    actual = {path.relative_to(output).as_posix()
              for path in output.rglob("*") if path.is_file()}
    require(actual == expected_files(),
            f"Staged Windows executable inventory mismatch: {sorted(actual ^ expected_files())}")
    print(f"Staged {len(actual)} Windows executables from {len(archives)} archives")


def apply(downloads):
    signed_roots = sorted(path for path in downloads.glob("*/signed") if path.is_dir())
    require(len(signed_roots) == 1,
            f"Expected exactly one signed Windows artifact, found {len(signed_roots)}")
    signed_root = signed_roots[0]
    archives = find_archives(downloads)
    plan_path = downloads / "release-plan" / "plan.json"
    plan = json.loads(plan_path.read_text(encoding="utf-8"))
    manifest = plan.get("manifest", {})
    require(isinstance(manifest, dict), "Release plan manifest is invalid")

    repacked = downloads / "windows-signed-archives"
    for name, path in sorted(archives.items()):
        replacements = {}
        for exe in ARCHIVE_EXES[name]:
            source = signed_root / stem(name) / exe
            require(source.is_file(), f"Missing signed executable: {source.relative_to(downloads)}")
            replacements[exe] = source.read_bytes()
        if path.name.endswith(".tar.xz"):
            write_tar(path, replacements)
        else:
            write_zip(path, replacements)
        if path.parent == plan_path.parent:
            repacked.mkdir(parents=True, exist_ok=True)
            target = repacked / name
            path.replace(target)
            path = target
        for tool, entry in manifest.get("tools", {}).items():
            if name in entry.get("archives", []):
                plan["build"][tool] = True
                for archive_name in entry["archives"]:
                    plan["reused"].pop(archive_name, None)
                break

    plan_path.write_text(json.dumps(plan, indent=2) + "\n", encoding="utf-8")
    print(f"Replaced executables in {len(archives)} Windows archives")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    staging = commands.add_parser("stage")
    staging.add_argument("--downloads", type=Path, required=True)
    staging.add_argument("--output", type=Path, required=True)
    applying = commands.add_parser("apply")
    applying.add_argument("--downloads", type=Path, required=True)
    args = parser.parse_args()
    if args.command == "stage":
        stage(args.downloads, args.output)
        return
    apply(args.downloads)


if __name__ == "__main__":
    try:
        main()
    except SigningError as error:
        raise SystemExit(f"windows_signing: {error}") from error
