#!/usr/bin/env python3
"""Run a 4D reproduction project headless on one or more 4D builds.

    python3 run_repro.py --project Repro/Project/Repro.4DProject \
        [--app /path/to/4D ...] [--out DIR] [--report BUG-REPORT.md] [--timeout 300]

For each 4D executable (every one given with --app, or every 4D found in the
usual install folders when none is given) it creates a fresh data file, runs

    4D --headless --project=P --data=D --create-data --startup-method=Repro --user-param=quit

on a disposable copy of the project and keeps the text printed between REPRO-BEGIN and REPRO-END
(its first line is the 4D version and build) as results-<label>.tsv.

It records selected environment facts and zips the project folder (without
DerivedData, data, logs, userPreferences.*), the results, environment.md and
the report given with --report into <out>/<project>-repro.zip. The output
directory must be new and outside the supplied project. Review every packaged
file for private data before sharing; exclusions cannot guarantee sanitization.

Exit status: 0 when every run produced results, 1 otherwise. A run that
reports wrong cases is still a successful run.
"""
import argparse
import datetime
import glob
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

EXCLUDED_PARTS = {"DerivedData", "Data", "Logs", "__MACOSX", ".git"}
EXCLUDED_NAMES = {".DS_Store"}
EXCLUDED_SUFFIXES = {".4dd", ".4dindx", ".journal", ".4dindy"}


def excluded(parts):
    return (any(part in EXCLUDED_PARTS or part in EXCLUDED_NAMES
                or part.startswith("userPreferences.") for part in parts)
            or parts[-1] == "repro-results.tsv"
            or Path(parts[-1]).suffix.lower() in EXCLUDED_SUFFIXES)


def find_apps():
    if sys.platform == "darwin":
        pattern = "/Applications/4D*/4D.app/Contents/MacOS/4D"
    elif os.name == "nt":
        roots = [os.environ.get("ProgramFiles", r"C:\Program Files")]
        pattern = os.path.join(roots[0], "4D", "*", "4D", "4D.exe")
    else:
        return []
    return sorted(glob.glob(pattern))


def run_command(args):
    try:
        result = subprocess.run(args, capture_output=True, text=True, timeout=20, check=True)
        return result.stdout.strip() or "unavailable"
    except (OSError, subprocess.SubprocessError) as error:
        print(f"Environment probe failed ({args[0]}): {error}", file=sys.stderr)
        return "unavailable"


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
        native = {"1": "under Rosetta", "0": "native"}.get(translated, "translation unknown")
        lines.append(f"| Architecture | {machine} ({cpu}); this script ran {native} |")
    elif os.name == "nt":
        lines.append(f"| OS | Windows {platform.release()} (version {platform.version()}) |")
        lines.append(f"| Architecture | {os.environ.get('PROCESSOR_ARCHITECTURE', platform.machine())} |")
    else:
        lines.append(f"| OS | {platform.system()} {platform.release()} |")
        lines.append(f"| Architecture | {platform.machine()} |")
    return lines


def diagnostic_text(stdout, stderr):
    def as_text(value):
        return value.decode("utf-8", "replace") if isinstance(value, bytes) else (value or "")

    return f"stdout:\n{as_text(stdout)}\nstderr:\n{as_text(stderr)}\n"


def run_one(app, project, timeout):
    with tempfile.TemporaryDirectory(prefix="4d-repro-data-") as directory:
        data = Path(directory)
        args = [app, "--headless", f"--project={project}", f"--data={data / 'data.4DD'}", "--create-data",
                "--startup-method=Repro", "--user-param=quit"]
        try:
            result = subprocess.run(args, capture_output=True, text=True, timeout=timeout)
        except subprocess.TimeoutExpired as error:
            return (None, f"timed out after {timeout} s (a dialog, a hang, or no QUIT 4D)",
                    diagnostic_text(error.stdout, error.stderr))
        except OSError as error:
            return None, f"could not start 4D: {error}", ""
    if result.returncode != 0:
        return None, f"4D exited with status {result.returncode}", diagnostic_text(result.stdout, result.stderr)
    output = result.stdout
    if output.count("REPRO-BEGIN") != 1 or output.count("REPRO-END") != 1:
        return None, "missing or ambiguous REPRO-BEGIN/REPRO-END markers", diagnostic_text(output, result.stderr)
    match = re.search(r"^REPRO-BEGIN\n(.*?)^REPRO-END(?:\n|$)", output, re.S | re.M)
    if not match:
        tail = (output + result.stderr).strip().splitlines()[-5:]
        return (None, "no REPRO-BEGIN/REPRO-END block; last output: " + " | ".join(tail),
                diagnostic_text(output, result.stderr))
    text = match.group(1)
    lines = text.strip().splitlines()
    header = "result\tcase\texpected\tactual"
    if not lines or lines.count(header) != 1:
        return (None, "incomplete reproduction results: missing or duplicate table header",
                diagnostic_text(output, result.stderr))
    summary = re.fullmatch(r"(\d+) wrong of (\d+)", lines[-1])
    rows = lines[lines.index(header) + 1:-1]
    if (not summary or not lines[0].startswith("4D ")
            or int(summary.group(2)) == 0 or len(rows) != int(summary.group(2))
            or any(len(row.split("\t", 3)) != 4 or row.split("\t", 1)[0] not in ("ok", "WRONG")
                   for row in rows)
            or sum(row.startswith("WRONG\t") for row in rows) != int(summary.group(1))):
        return None, "incomplete or inconsistent reproduction results", diagnostic_text(output, result.stderr)
    return text, None, result.stderr


def copy_project(project_dir, destination):
    def ignore(directory, names):
        omitted = []
        for name in names:
            path = Path(directory) / name
            relative = path.relative_to(project_dir)
            if excluded(relative.parts):
                omitted.append(name)
            elif path.is_symlink():
                raise ValueError(f"project contains a symlink: {relative}")
        return omitted

    shutil.copytree(project_dir, destination, ignore=ignore)


def package(project_dir, out, extra):
    archive = out / f"{project_dir.name}-repro.zip"
    with zipfile.ZipFile(archive, "x", zipfile.ZIP_DEFLATED) as zf:
        for path in sorted(project_dir.rglob("*")):
            relative = path.relative_to(project_dir)
            if excluded(relative.parts):
                continue
            if path.is_symlink():
                raise ValueError(f"reproduction contains a symlink: {relative}")
            if path.is_file():
                zf.write(path, (Path(project_dir.name) / relative).as_posix())
        for path, archive_name in extra:
            zf.write(path, archive_name)
    return archive


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--project", required=True, type=Path, help="path to the .4DProject file")
    parser.add_argument("--app", action="append", default=[], help="4D executable; repeat for several builds")
    parser.add_argument("--out", type=Path, help="new output folder outside the project")
    parser.add_argument("--report", type=Path, help="bug report Markdown file to include in the zip")
    parser.add_argument("--timeout", type=int, default=300)
    args = parser.parse_args()

    if args.timeout <= 0:
        parser.error("--timeout must be positive")
    project = args.project.resolve()
    if project.suffix != ".4DProject" or not project.is_file():
        parser.error("--project must point to an existing .4DProject file")
    if not (project.parent / "Sources" / "dependencies.json").is_file():
        parser.error("Project/Sources/dependencies.json is missing: headless 4D would stop at the "
                     "component import dialog. Create it with {\"version\":2100,\"dependencies\":{}}")
    project_dir = project.parent.parent
    out = (args.out or (project_dir.parent / f"{project_dir.name}-repro-output")).resolve()
    if out == project_dir or project_dir in out.parents:
        parser.error("--out must be outside the project directory")
    if out.exists():
        parser.error(f"output directory already exists: {out}")
    if not out.parent.is_dir():
        parser.error(f"output parent directory does not exist: {out.parent}")
    report = args.report.resolve() if args.report else None
    if report is not None and not report.is_file():
        parser.error("--report must point to an existing file")
    apps = args.app or find_apps()
    if not apps:
        parser.error("no 4D found; pass --app /path/to/4D (tool4d cannot run SQL, Label editor or GUI cases)")
    labels = [f"run-{index:03d}" for index in range(1, len(apps) + 1)]

    with tempfile.TemporaryDirectory(prefix="4d-repro-project-") as directory:
        isolated = Path(directory) / "snapshot" / project_dir.name
        try:
            copy_project(project_dir, isolated)
        except (OSError, ValueError) as error:
            parser.error(f"could not isolate project: {error}")
        out.mkdir()
        env = ["| | |", "| --- | --- |"] + environment()
        produced, failed = [], False
        for app, label in zip(apps, labels):
            with tempfile.TemporaryDirectory(prefix="run-", dir=directory) as run_directory:
                run_project_dir = Path(run_directory) / project_dir.name
                copy_project(isolated, run_project_dir)
                run_project = run_project_dir / project.relative_to(project_dir)
                text, problem, diagnostic = run_one(app, run_project, args.timeout)
            if diagnostic:
                diagnostic_path = out / f"diagnostics-{label}.txt"
                with diagnostic_path.open("x", encoding="utf-8") as diagnostic_file:
                    diagnostic_file.write(diagnostic)
                print(f"{label}: diagnostics saved locally to {diagnostic_path}; review them", file=sys.stderr)
            if problem:
                failed = True
                print(f"{label}: {problem}", file=sys.stderr)
                env.append(f"| {label} | run failed; see runner output and any local diagnostics |")
                continue
            first = text.splitlines()[0] if text else ""
            summary = text.strip().splitlines()[-1] if text.strip() else ""
            path = out / f"results-{label}.tsv"
            with path.open("x", encoding="utf-8") as result_file:
                result_file.write(text)
            produced.append(path)
            env.append(f"| {label} | {first}; {summary} |")
            print(f"{label}: {first}; {summary}")
        stamp = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d %H:%M UTC")
        env_path = out / "environment.md"
        with env_path.open("x", encoding="utf-8") as environment_file:
            environment_file.write(f"# Environment ({stamp})\n\n" + "\n".join(env) + "\n")
        extra = [(path, path.name) for path in (env_path, *produced)]
        if report is not None:
            report_folder = "report-attachment" if project_dir.name.casefold() == "report" else "report"
            extra.append((report, f"{report_folder}/{report.name}"))
        archive = package(isolated, out, extra)
    print(f"environment: {env_path}\npackage: {archive}")
    return 1 if failed or not produced else 0


if __name__ == "__main__":
    sys.exit(main())
