#!/usr/bin/env python3
"""List or read bounded sections from the packaged canonical skillset."""
import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent / "canonical"
MAX_BYTES = 8192
HEADING = re.compile(r"^(#{1,6})\s+(.+?)\s*$")


def headings(lines):
    found = []
    fence = None
    for i, line in enumerate(lines):
        stripped = line.lstrip()
        marker = re.match(r"(`{3,}|~{3,})", stripped)
        if marker:
            token = marker.group(1)
            if fence is None:
                fence = token
            elif token[0] == fence[0] and len(token) >= len(fence):
                fence = None
            continue
        if fence is None:
            match = HEADING.match(line)
            if match:
                found.append((i, len(match.group(1)), match.group(2)))
    return found


def select(path, section=None, start=1, count=40, listing=False):
    base = ROOT.resolve()
    target = (base / path).resolve()
    if not target.is_relative_to(base) or not target.is_file() or target.suffix.lower() != ".md":
        raise ValueError("path must identify a packaged canonical Markdown file")
    if start < 1 or not 1 <= count <= 100:
        raise ValueError("start must be positive and lines must be between 1 and 100")
    lines = target.read_text(encoding="utf-8").splitlines(keepends=True)
    entries = headings(lines)
    if listing:
        lines = [f"{line + 1}: {'#' * level} {title}\n"
                 for line, level, title in entries]
    else:
        if section:
            matches = [(index, level) for index, level, title in entries if title == section]
            if not matches:
                plain = re.sub(r"^#{1,6}\s+", "", section)
                matches = [(index, level) for index, level, title in entries if title == plain]
            if len(matches) != 1:
                raise ValueError("section must match exactly one heading; list headings first")
            begin, level = matches[0]
            end = next((index for index, other_level, _ in entries
                        if index > begin and other_level <= level), len(lines))
            lines = lines[begin:end]
    total = len(lines)
    if start > total and total:
        raise ValueError(f"start exceeds available {total} lines")
    text = "".join(lines[start - 1:start - 1 + count])
    if start - 1 + count < total:
        text += f"\n[More available: use --start {start + count}; total {total}]\n"
    if len(text.encode("utf-8")) > MAX_BYTES:
        raise ValueError("output exceeds 8192 bytes; request a smaller line range")
    return text


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", help="Markdown path relative to canonical/")
    parser.add_argument("--list", action="store_true", help="list section headings")
    parser.add_argument("--section", help="exact heading text")
    parser.add_argument("--start", type=int, default=1,
                        help="1-based offset within the section or heading list, not a source line number")
    parser.add_argument("--lines", type=int, default=40)
    args = parser.parse_args()
    if args.list and args.section:
        parser.error("--list cannot be combined with --section")
    try:
        sys.stdout.write(select(args.path, args.section, args.start, args.lines, args.list))
    except (OSError, UnicodeError, ValueError) as error:
        parser.exit(1, f"small-model-read: {error}\n")


if __name__ == "__main__":
    main()
