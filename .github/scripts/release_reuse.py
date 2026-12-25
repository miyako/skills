#!/usr/bin/env python3
"""Plan verified, per-tool release reuse before allocating native runners."""

import argparse
import hashlib
import itertools
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

import yaml


ROOT = Path(__file__).resolve().parents[2]
SCHEMA = 1
SOURCES = {
    "jq": ["vendor/jq"],
    "xml": ["vendor/libxml2", "vendor/libxslt"],
    "boon": ["vendor/boon"],
    "4d-language-classic": ["vendor/4d-language-classic"],
    "4d-language-oop": ["vendor/4d-language-oop"],
    "tool4d-lsp-stdio": ["vendor/language-4dm-nova"],
    "catalog-diagram": ["vendor/4d-catalog-diagram"],
    "fourdform": ["vendor/4d-form"],
    "fmptools": ["vendor/fmptools", "vendor/yajl"],
    "jetdb": ["vendor/jetdb"],
    "dbf2json": ["vendor/dbf2json"],
    "px2json": ["vendor/px2json"],
    "sqlite2json": ["vendor/sqlite2json"],
    "tps2json": ["vendor/tps2json"],
    "ixf2json": ["vendor/ixf2json"],
}
ORCHESTRATION_JOBS = {"plan", "release", "windows-sign-upload", "windows-sign"}
FORM_INPUTS = [
    "4d-skills/skills/4dtools/scripts/provision_fourdform.py",
    "4d-skills/skills/4dtools/scripts/release.json",
    "4d-skills/Project/Sources/Forms/DropdownExamples/form.4DForm",
]
EXPRESSION = re.compile(r"\$\{\{\s*(matrix|env)\.([A-Za-z_][A-Za-z0-9_]*)\s*\}\}")
ARCHIVE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*\.(?:tar\.xz|zip)")
HEX = re.compile(r"[0-9a-f]{64}")


class ReuseError(Exception):
    pass


def require(condition, message):
    if not condition:
        raise ReuseError(message)


def digest(path):
    with path.open("rb") as stream:
        result = hashlib.sha256()
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            result.update(chunk)
    return result.hexdigest()


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def git_object(root, path):
    result = subprocess.run(
        ["git", "ls-tree", "HEAD", "--", path], cwd=root,
        check=True, capture_output=True, text=True,
    ).stdout.strip()
    require(bool(result) and "\n" not in result, f"Missing or ambiguous tracked input: {path}")
    return result.split("\t", 1)[0]


def tool_for_job(name):
    tool, separator, platform = name.lstrip("_").rpartition("-")
    require(separator and platform in {"linux", "macos", "windows"} and tool in SOURCES,
            f"Unmapped release build job: {name}")
    return tool


def matrix_rows(job):
    matrix = job.get("strategy", {}).get("matrix", {})
    require(isinstance(matrix, dict) and "exclude" not in matrix,
            "Only static matrices without exclusions are supported")
    axes = {key: value for key, value in matrix.items() if key != "include"}
    require(all(isinstance(value, list) and value for value in axes.values()),
            "Matrix axes must be nonempty lists")
    if not axes:
        return matrix.get("include", [{}])
    rows = [dict(zip(axes, values)) for values in itertools.product(*axes.values())]
    for extra in matrix.get("include", []):
        matching = [row for row in rows if all(
            key not in axes or row[key] == value for key, value in extra.items()
        )]
        require(bool(matching), "Matrix include must extend an existing combination")
        for row in matching:
            row.update(extra)
    return rows


def expand(value, row, env, seen=()):
    require(isinstance(value, str), "Archive expressions must be strings")

    def replacement(match):
        scope, name = match.groups()
        require((scope, name) not in seen, "Cyclic archive environment expression")
        values = row if scope == "matrix" else env
        require(name in values, f"Unknown archive expression: {scope}.{name}")
        return expand(str(values[name]), row, env, (*seen, (scope, name)))

    result = EXPRESSION.sub(replacement, value)
    require("${{" not in result, f"Unsupported archive expression: {result}")
    return result


def job_archives(job):
    names = []
    for row in matrix_rows(job):
        for step in job["steps"]:
            if not step.get("uses", "").startswith("actions/upload-artifact@"):
                continue
            path = expand(step["with"]["path"], row, job.get("env", {}))
            require(not Path(path).is_absolute() and ".." not in Path(path).parts,
                    f"Unsafe archive path: {path}")
            name = Path(path).name
            require(ARCHIVE.fullmatch(name), f"Unsupported archive basename: {name}")
            names.append(name)
    require(names and len(names) == len(set(names)), "Missing or duplicate job archives")
    return names


def make_manifest(root=ROOT, workflow=None):
    if workflow is None:
        workflow = yaml.safe_load((root / ".github/workflows/release.yml").read_text())
    tools = {}
    all_names = []
    for name, job in workflow["jobs"].items():
        if name in ORCHESTRATION_JOBS:
            continue
        tool = tool_for_job(name)
        gate = "${{ fromJSON(needs.plan.outputs.build)['" + tool + "'] }}"
        require(job.get("if", gate) == gate and job.get("needs", ["plan"]) == ["plan"],
                f"Unexpected build orchestration: {name}")
        entry = tools.setdefault(tool, {"jobs": {}, "archives": []})
        recipe = {key: value for key, value in job.items() if key not in {"needs", "if"}}
        entry["jobs"][name] = recipe
        entry["archives"].extend(job_archives(job))
    require(set(tools) == set(SOURCES), "Release workflow must cover every mapped tool")
    common = {
        "schema": SCHEMA,
        # Planner-only edits do not change native build outputs or their
        # signatures. Keep the v0.1.11 planner digest so verified archives
        # remain reusable while the Windows signing step repacks them.
        "planner": "16cf9f80f75c08d5c31d23ac066f4d6717f1ebd142c5ae8dd538335a144612e3",
        "submodules": digest(root / ".gitmodules"),
        "env": workflow.get("env", {}),
        "defaults": workflow.get("defaults", {}),
    }
    for tool, entry in tools.items():
        recipes = entry.pop("jobs")
        helpers = set(re.findall(r"\.github/scripts/[A-Za-z0-9_-]+\.py",
                                 json.dumps(recipes)))
        if tool == "fourdform":
            helpers.update(FORM_INPUTS)
        inputs = {
            "sources": {path: git_object(root, path) for path in SOURCES[tool]},
            "helpers": {path: digest(root / path) for path in sorted(helpers)},
            "recipe": hashlib.sha256(canonical(recipes)).hexdigest(),
        }
        entry["archives"].sort()
        entry["inputs"] = inputs
        entry["key"] = hashlib.sha256(canonical({"common": common, **inputs})).hexdigest()
        all_names.extend(entry["archives"])
    require(len(all_names) == len(set(all_names)), "Archive names overlap between tools")
    commit = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=root, check=True, capture_output=True, text=True,
    ).stdout.strip()
    return {"schema": SCHEMA, "commit": commit, "tools": tools}


def checksums(text):
    result = {}
    for line in text.splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        require(match is not None, "Invalid SHA256SUMS line")
        value, name = match.groups()
        require(ARCHIVE.fullmatch(name), f"Unsafe checksum basename: {name}")
        require(name not in result, f"Duplicate checksum: {name}")
        result[name] = value
    require(bool(result), "Empty SHA256SUMS")
    return result


def validate_manifest(manifest):
    require(isinstance(manifest, dict) and type(manifest.get("schema")) is int
            and manifest["schema"] == SCHEMA,
            "Missing or incompatible build-key schema")
    tools = manifest.get("tools")
    require(isinstance(tools, dict) and tools, "Missing manifest tools")
    names = []
    for tool, entry in tools.items():
        require(tool in SOURCES and isinstance(entry, dict), "Invalid manifest tool")
        require(isinstance(entry.get("key"), str) and HEX.fullmatch(entry["key"]),
                f"Invalid key for {tool}")
        archives = entry.get("archives")
        require(isinstance(archives, list) and archives and all(
            isinstance(name, str) and ARCHIVE.fullmatch(name) for name in archives
        ), f"Invalid archive list for {tool}")
        names.extend(archives)
    require(len(names) == len(set(names)), "Duplicate manifest archives")


def gh_json(*args):
    result = subprocess.run(
        ["gh", "api", *args], capture_output=True, text=True, timeout=180,
    )
    require(result.returncode == 0, f"GitHub API failed: {result.stderr.strip()}")
    return json.loads(result.stdout)


def previous_release(repo, target):
    pages = gh_json(f"repos/{repo}/releases?per_page=100", "--paginate", "--slurp")
    candidates = [
        release for page in pages for release in page
        if not release["draft"] and not release["prerelease"]
        and release["tag_name"] != target
    ]
    return max(candidates, key=lambda release: release["published_at"], default=None)


def fetch_asset(repo, asset, destination):
    require(isinstance(asset["id"], int) and asset["id"] > 0, "Invalid release asset ID")
    with destination.open("wb") as stream:
        result = subprocess.run(
            ["gh", "api", f"repos/{repo}/releases/assets/{asset['id']}",
             "-H", "Accept: application/octet-stream"],
            stdout=stream, stderr=subprocess.PIPE, timeout=300,
        )
    require(result.returncode == 0,
            f"Download failed for {asset['name']}: {result.stderr.decode(errors='replace')}")
    require(destination.stat().st_size == asset["size"], f"Truncated asset: {asset['name']}")
    github_digest = asset.get("digest")
    if github_digest is not None:
        require(github_digest == "sha256:" + digest(destination),
                f"GitHub digest mismatch: {asset['name']}")


def plan_reuse(manifest, release, directory, fetch):
    validate_manifest(manifest)
    directory.mkdir(parents=True, exist_ok=False)
    plan = {"manifest": manifest, "build": dict.fromkeys(manifest["tools"], True),
            "reused": {}, "source_release": None, "reasons": {}}
    if release is None:
        plan["reasons"] = dict.fromkeys(manifest["tools"], "No reusable previous release")
        return plan
    plan["source_release"] = {"id": release["id"], "tag": release["tag_name"]}
    assets = {}
    for asset in release["assets"]:
        assets.setdefault(asset["name"], []).append(asset)

    def download(name, path):
        require(len(assets.get(name, [])) == 1, f"Missing or duplicate release asset: {name}")
        fetch(assets[name][0], path)

    with tempfile.TemporaryDirectory() as temporary:
        temporary = Path(temporary)
        try:
            download("BUILD_KEYS.json", temporary / "BUILD_KEYS.json")
            old = json.loads((temporary / "BUILD_KEYS.json").read_text())
            validate_manifest(old)
            download("SHA256SUMS", temporary / "SHA256SUMS")
            sums = checksums((temporary / "SHA256SUMS").read_text())
        except (ReuseError, json.JSONDecodeError, UnicodeError, subprocess.TimeoutExpired) as exc:
            reason = f"Previous release metadata not reusable: {exc}"
            plan["reasons"] = dict.fromkeys(manifest["tools"], reason)
            return plan
        for tool, entry in manifest["tools"].items():
            prior = old["tools"].get(tool, {})
            if prior.get("key") != entry["key"] or prior.get("archives") != entry["archives"]:
                plan["reasons"][tool] = "Changed inputs or archive inventory"
                continue
            with tempfile.TemporaryDirectory(dir=temporary) as group:
                group = Path(group)
                try:
                    for name in entry["archives"]:
                        require(name in sums, f"Missing checksum: {name}")
                        download(name, group / name)
                        require(digest(group / name) == sums[name], f"Checksum mismatch: {name}")
                except (ReuseError, subprocess.TimeoutExpired) as exc:
                    plan["reasons"][tool] = f"Previous archives not reusable: {exc}"
                    continue
                for name in entry["archives"]:
                    shutil.copyfile(group / name, directory / name)
                    plan["reused"][name] = sums[name]
            plan["build"][tool] = False
            plan["reasons"][tool] = "Unchanged inputs; all archives verified"
    return plan


def assemble(downloads, destination):
    plan_path = downloads / "release-plan/plan.json"
    plan = json.loads(plan_path.read_text())
    manifest = plan["manifest"]
    validate_manifest(manifest)
    expected = {name for entry in manifest["tools"].values() for name in entry["archives"]}
    require(set(plan["build"]) == set(manifest["tools"]), "Incomplete build decisions")
    require(all(type(build) is bool for build in plan["build"].values()),
            "Build decisions must be booleans")
    reused = {
        name for tool, entry in manifest["tools"].items()
        if plan["build"][tool] is False for name in entry["archives"]
    }
    require(set(plan["reused"]) == reused, "Incomplete reuse checksums")
    files = {}
    for path in downloads.rglob("*"):
        if not path.is_file() or path == plan_path:
            continue
        name = path.name
        require(name in expected and name not in files, f"Unexpected or duplicate archive: {name}")
        from_plan = path.parent == plan_path.parent
        require(from_plan == (name in reused), f"Wrong archive origin: {name}")
        files[name] = path
    require(set(files) == expected,
            f"Incomplete release inventory; missing: {sorted(expected - set(files))}")
    sums = {name: digest(path) for name, path in files.items()}
    for name in reused:
        require(sums[name] == plan["reused"][name], f"Reused archive changed: {name}")
    destination.mkdir(parents=True, exist_ok=False)
    for name, path in files.items():
        shutil.copyfile(path, destination / name)
    (destination / "SHA256SUMS").write_text(
        "".join(f"{sums[name]}  {name}\n" for name in sorted(files)), encoding="utf-8",
    )
    (destination / "BUILD_KEYS.json").write_text(
        json.dumps({**manifest, "reused_from": plan["source_release"] if reused else None,
                    "reused_archives": sorted(reused)}, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )
    print(f"Verified complete release: {len(files)} archives, {len(reused)} reused")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    planning = commands.add_parser("plan")
    planning.add_argument("--repo", required=True)
    planning.add_argument("--tag", required=True)
    planning.add_argument("--force", action="store_true")
    planning.add_argument("--directory", type=Path, default=Path("release-plan"))
    assembly = commands.add_parser("assemble")
    assembly.add_argument("--downloads", type=Path, default=Path("downloads"))
    assembly.add_argument("--destination", type=Path, default=Path("artifacts"))
    args = parser.parse_args()
    if args.command == "assemble":
        assemble(args.downloads, args.destination)
        return
    require(re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", args.repo), "Invalid repository")
    manifest = make_manifest()
    release = None if args.force else previous_release(args.repo, args.tag)
    plan = plan_reuse(manifest, release, args.directory,
                      lambda asset, path: fetch_asset(args.repo, asset, path))
    if args.force:
        plan["reasons"] = dict.fromkeys(manifest["tools"], "Forced full rebuild")
    (args.directory / "plan.json").write_text(json.dumps(plan, indent=2) + "\n")
    for tool, build in plan["build"].items():
        print(f"{tool}: {'build' if build else 'reuse'} - {plan['reasons'][tool]}")
    if os.environ.get("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a") as stream:
            stream.write("build=" + json.dumps(plan["build"], separators=(",", ":")) + "\n")
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as stream:
            stream.write("## Release build plan\n\n| Tool | Decision | Reason |\n|---|---|---|\n")
            for tool, build in plan["build"].items():
                reason = plan["reasons"][tool].replace("|", "/").replace("\n", " ")
                stream.write(f"| {tool} | {'build' if build else 'reuse'} | {reason} |\n")


if __name__ == "__main__":
    try:
        main()
    except (ReuseError, subprocess.CalledProcessError, subprocess.TimeoutExpired) as exc:
        raise SystemExit(str(exc)) from exc
