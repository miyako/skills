#!/usr/bin/env python3
"""Run a 4D reproduction project headless on one or more 4D builds.

    python3 run_repro.py --project Repro/Project/Repro.4DProject \
        [--app /path/to/4D ...] [--out DIR] [--report BUG-REPORT.md] [--timeout 300]

For each 4D executable (every one given with --app, or every 4D found in the
usual install folders when none is given) it creates a fresh data file, runs

    4D --headless --project=P --data=D --create-data --startup-method=Repro --user-param=quit

and keeps the text the project prints between REPRO-BEGIN and REPRO-END
(its first line is the 4D version and build) as results-<label>.tsv.

It records the host in environment.md (OS name, version and build;
architecture; whether a macOS process runs under Rosetta) without host,
machine or user names, and zips the project folder (without DerivedData, data,
logs, userPreferences.*), the results, environment.md and the report given
with --report into <out>/<project>-repro.zip.

Exit status: 0 when every run produced results, 1 otherwise. A run that
reports wrong cases is still a successful run.
"""
import argparse
import datetime
import glob
import os
import platform
import re
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

EXCLUDED_PARTS = {"DerivedData", "Data", "Logs", "__MACOSX"}
EXCLUDED_NAMES = {".DS_Store"}


def find_apps():
    if sys.platform == "darwin":
        pattern = "/Applications/4D*/4D.app/Contents/MacOS/4D"
    elif os.name == "nt":
        roots = [os.environ.get("ProgramFiles", r"C:\Program Files")]
        pattern = os.path.join(roots[0], "4D", "*", "4D", "4D.exe")
    else:
        return []
    return sorted(glob.glob(pattern))


def label_for(app):
    """A file-name label from the install folder, e.g. '4D 21.2 LTS (100694)'."""
    parts = Path(app).parts
    for part in reversed(parts):
        if part.startswith("4D") and part not in ("4D", "4D.app", "4D.exe"):
            return re.sub(r"[^A-Za-z0-9.]+", "-", part.replace(".app", "")).strip("-")
    return re.sub(r"[^A-Za-z0-9.]+", "-", str(Path(app).parent)).strip("-")[-40:]


def run_command(args):
    try:
        return subprocess.run(args, capture_output=True, text=True, timeout=20).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return ""


def environment():
    """Host facts 4D expects in a report; never host, machine or user names."""
    lines = []
    if sys.platform == "darwin":
        version = run_command(["sw_vers", "-productVersion"])
        build = run_command(["sw_vers", "-buildVersion"])
        lines.append(f"| OS | macOS {version} (build {build}) |")
        machine = run_command(["uname", "-m"])
        cpu = run_command(["sysctl", "-n", "machdep.cpu.brand_string"])
        translated = run_command(["sysctl", "-n", "sysctl.proc_translated"])
        native = "under Rosetta" if translated == "1" else "native"
        lines.append(f"| Architecture | {machine} ({cpu}); this script ran {native} |")
    elif os.name == "nt":
        lines.append(f"| OS | Windows {platform.release()} (version {platform.version()}) |")
        lines.append(f"| Architecture | {os.environ.get('PROCESSOR_ARCHITECTURE', platform.machine())} |")
    else:
        lines.append(f"| OS | {platform.system()} {platform.release()} |")
        lines.append(f"| Architecture | {platform.machine()} |")
    return lines


def run_one(app, project, timeout):
    data = Path(tempfile.mkdtemp(prefix="4d-repro-data-"))
    args = [app, "--headless", f"--project={project}", f"--data={data / 'data.4DD'}", "--create-data",
            "--startup-method=Repro", "--user-param=quit"]
    try:
        result = subprocess.run(args, capture_output=True, text=True, timeout=timeout)
        output = result.stdout + result.stderr
    except subprocess.TimeoutExpired as error:
        output = (error.stdout or "") if isinstance(error.stdout, str) else (error.stdout or b"").decode("utf-8", "replace")
        return None, f"timed out after {timeout} s (a dialog, a hang, or no QUIT 4D)"
    match = re.search(r"REPRO-BEGIN\n(.*?)REPRO-END", output, re.S)
    if not match:
        tail = output.strip().splitlines()[-5:]
        return None, "no REPRO-BEGIN/REPRO-END block; last output: " + " | ".join(tail)
    return match.group(1), None


def package(project_dir, out, extra):
    archive = out / f"{project_dir.name}-repro.zip"
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as zf:
        for path in sorted(project_dir.rglob("*")):
            relative = path.relative_to(project_dir.parent)
            # userPreferences.<user name> carries the OS user name: never ship it.
            if (set(relative.parts) & EXCLUDED_PARTS or path.name in EXCLUDED_NAMES
                    or any(part.startswith("userPreferences.") for part in relative.parts)
                    or path.name == "repro-results.tsv"
                    or path.suffix in (".4DD", ".4DIndx", ".journal", ".4DIndy")):
                continue
            if path.is_file():
                zf.write(path, relative.as_posix())
        for path in extra:
            zf.write(path, path.name)
    return archive


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--project", required=True, type=Path, help="path to the .4DProject file")
    parser.add_argument("--app", action="append", default=[], help="4D executable; repeat for several builds")
    parser.add_argument("--out", type=Path, help="output folder (default: next to the project folder)")
    parser.add_argument("--report", type=Path, help="bug report Markdown file to include in the zip")
    parser.add_argument("--timeout", type=int, default=300)
    args = parser.parse_args()

    project = args.project.resolve()
    if project.suffix != ".4DProject" or not project.is_file():
        parser.error("--project must point to an existing .4DProject file")
    if not (project.parent / "Sources" / "dependencies.json").is_file():
        parser.error("Project/Sources/dependencies.json is missing: headless 4D would stop at the "
                     "component import dialog. Create it with {\"version\":2100,\"dependencies\":{}}")
    project_dir = project.parent.parent
    out = (args.out or project_dir.parent).resolve()
    out.mkdir(parents=True, exist_ok=True)
    apps = args.app or find_apps()
    if not apps:
        parser.error("no 4D found; pass --app /path/to/4D (tool4d cannot run SQL, Label editor or GUI cases)")

    env = ["| | |", "| --- | --- |"] + environment()
    produced, failed = [], False
    for app in apps:
        label = label_for(app)
        text, problem = run_one(app, project, args.timeout)
        if problem:
            failed = True
            print(f"{label}: {problem}", file=sys.stderr)
            env.append(f"| {label} | run failed: {problem} |")
            continue
        first = text.splitlines()[0] if text else ""
        summary = text.strip().splitlines()[-1] if text.strip() else ""
        path = out / f"results-{label}.tsv"
        path.write_text(text, encoding="utf-8")
        produced.append(path)
        env.append(f"| {label} | {first}; {summary} |")
        print(f"{label}: {first}; {summary}")
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d %H:%M UTC")
    env_path = out / "environment.md"
    env_path.write_text(f"# Environment ({stamp})\n\n" + "\n".join(env) + "\n", encoding="utf-8")
    extra = [env_path, *produced] + ([args.report.resolve()] if args.report else [])
    archive = package(project_dir, out, extra)
    print(f"environment: {env_path}\npackage: {archive}")
    return 1 if failed or not produced else 0


if __name__ == "__main__":
    sys.exit(main())
