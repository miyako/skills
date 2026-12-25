#!/usr/bin/env python3
"""Compare canonical files with a committed baseline; this is not a semantic audit."""
import argparse
import csv
import hashlib
import io
import json
import os
import re
import subprocess
import tarfile
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SKILLSET = ROOT / "4d-skills"
PREFIX = "4d-skills/"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def compare(original, current):
    """Compare path -> (bytes, executable) snapshots."""
    records = []
    for path in sorted(original.keys() | current.keys()):
        before = original.get(path)
        after = current.get(path)
        if before is None:
            status = "added"
        elif after is None:
            status = "removed"
        elif before == after:
            status = "unchanged"
        else:
            status = "changed"
        records.append({
            "path": path, "status": status,
            "baseline_sha256": digest(before[0]) if before else None,
            "current_sha256": digest(after[0]) if after else None,
            "baseline_executable": before[1] if before else None,
            "current_executable": after[1] if after else None,
        })
    return records


def snapshot_baseline(revision):
    commit = subprocess.check_output(
        ["git", "-C", str(ROOT), "rev-parse", "--verify", f"{revision}^{{commit}}"],
        text=True).strip()
    data = subprocess.check_output(
        ["git", "-C", str(ROOT), "archive", "--format=tar", commit, "4d-skills"])
    snapshot = {}
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:") as archive:
        for item in archive:
            if item.isdir():
                continue
            if not item.isfile() or not item.name.startswith(PREFIX):
                raise ValueError(f"unsupported baseline entry: {item.name}")
            handle = archive.extractfile(item)
            if handle is None:
                raise ValueError(f"cannot read baseline entry: {item.name}")
            snapshot[item.name] = (handle.read(), bool(item.mode & 0o111))
    return commit, snapshot


def snapshot_worktree():
    snapshot = {}
    for directory, dirs, names in os.walk(SKILLSET, followlinks=False):
        dirs.sort()
        names.sort()
        for name in dirs + names:
            path = Path(directory) / name
            if path.is_symlink():
                raise ValueError(f"unsupported symlink in skillset: {path}")
        for name in names:
            path = Path(directory) / name
            if not path.is_file():
                raise ValueError(f"unsupported entry in skillset: {path}")
            snapshot[path.relative_to(ROOT).as_posix()] = (
                path.read_bytes(), bool(path.stat().st_mode & 0o111))
    return snapshot


def ledger_sources(ledger):
    with ledger.open(encoding="utf-8", newline="") as handle:
        reader = csv.DictReader(handle)
        if not reader.fieldnames or "original source" not in reader.fieldnames:
            raise ValueError(f"{ledger}: missing 'original source' column")
        return {row["original source"] for row in reader}


def unaccounted_changes(records, ledger):
    documented = ledger_sources(ledger)
    return [record["path"] for record in records
            if record["status"] == "removed"
            or (record["status"] == "changed" and record["path"] not in documented)]


def baseline_markdown_mentions(baseline, ledger):
    """Identify unmentioned files; a mention does not establish semantic coverage."""
    markdown = {path for path in baseline if path.lower().endswith(".md")}
    documented = ledger_sources(ledger)
    unmentioned = sorted(markdown - documented)
    return {
        "baseline_files": len(markdown),
        "files_with_any_source_entry": len(markdown & documented),
        "files_without_source_entry": unmentioned,
        "limitations": "A source entry is not proof of inspection or rule coverage; non-Markdown files are excluded.",
    }


def heading_key(value):
    value = unicodedata.normalize("NFKC", value)
    return " ".join(re.sub(r"[`*_]", "", value).casefold().split())


def section_candidates(baseline, ledger):
    """Find ATX headings lacking an exact normalized ledger heading mention."""
    with ledger.open(encoding="utf-8", newline="") as handle:
        reader = csv.DictReader(handle)
        if not reader.fieldnames or not {"original source", "original heading"} <= set(reader.fieldnames):
            raise ValueError(f"{ledger}: missing original source or original heading column")
        documented = {(row["original source"], heading_key(row["original heading"]))
                      for row in reader}
    fence_re = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
    heading_re = re.compile(r"^ {0,3}(#{1,6})[ \t]+(.*?)(?:[ \t]+#+)?[ \t]*$")
    candidates = []
    total = matched = 0
    for path, (data, _) in sorted(baseline.items()):
        if not path.lower().endswith(".md"):
            continue
        fence = None
        for line_number, line in enumerate(data.decode("utf-8").splitlines(), 1):
            fence_match = fence_re.match(line)
            if fence_match:
                marker, suffix = fence_match.groups()
                if fence is None:
                    fence = marker
                elif marker[0] == fence[0] and len(marker) >= len(fence) and not suffix.strip():
                    fence = None
                continue
            if fence is not None:
                continue
            match = heading_re.match(line)
            if not match:
                continue
            heading = match.group(2).strip()
            total += 1
            if (path, heading_key(heading)) in documented:
                matched += 1
            else:
                candidates.append({"path": path, "line": line_number, "heading": heading})
    return {
        "atx_headings": total,
        "headings_with_matching_ledger_text": matched,
        "unmatched_candidates": candidates,
        "limitations": (
            "Exact normalized heading mentions are not rule coverage; grouped or differently "
            "named entries may cover unmatched headings. Duplicate names are not disambiguated. "
            "Setext headings, preambles, non-Markdown files and rules within sections are excluded."
        ),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", required=True, help="committed baseline revision")
    parser.add_argument("--check-ledger", type=Path,
                        help="fail on any removed file or a changed file without a ledger source entry")
    parser.add_argument("--section-candidates", action="store_true",
                        help="report baseline ATX headings without matching ledger heading text")
    args = parser.parse_args()
    if args.section_candidates and not args.check_ledger:
        parser.error("--section-candidates requires --check-ledger")
    commit, baseline = snapshot_baseline(args.base)
    records = compare(baseline, snapshot_worktree())
    counts = {status: sum(r["status"] == status for r in records)
              for status in ("unchanged", "changed", "removed", "added")}
    result = {"baseline_revision": commit, "counts": counts,
              "limitations": "Byte and executable-bit comparison only; file entries do not establish rule-level coverage.",
              "files": records}
    if args.check_ledger:
        result["unaccounted_files"] = unaccounted_changes(records, args.check_ledger)
        result["baseline_markdown_ledger_mentions"] = baseline_markdown_mentions(
            baseline, args.check_ledger)
        if args.section_candidates:
            result["baseline_heading_candidates"] = section_candidates(baseline, args.check_ledger)
    print(json.dumps(result, indent=2))
    if args.check_ledger and result["unaccounted_files"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
