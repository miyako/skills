#!/usr/bin/env python3
"""Replace literal user-visible strings in .4DForm files with :xliff: references, byte-safely.

mapping.json: {"<literal text>": "<XLIFF id>", ...}   (exact, whole-value matches only)

Touched properties: text, windowTitle, tooltip, placeholder, and string items
of labels. Each file is first round-tripped (json.loads -> json.dumps with tab
indent, ensure_ascii=False, no trailing newline; a leading UTF-8 BOM, which
4D writes in some files, is kept). A file whose bytes differ is
SKIPPED, because 4D wrote it in a form this script cannot reproduce: edit it
by hand. Any skipped file prevents all writes. Unmatched literals are listed
so that nothing is missed silently. The default is a dry run; --apply requires
the mapping and form SHA-256 values printed by the reviewed dry run.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import tempfile

BOM = "\ufeff"
PROPS = ("text", "windowTitle", "tooltip", "placeholder")


def dump(obj):
    return json.dumps(obj, indent="\t", ensure_ascii=False)


def walk(node, mapping, hits, misses):
    if isinstance(node, dict):
        for key, value in node.items():
            if key in PROPS and isinstance(value, str) and value.strip() and not value.startswith(":xliff:"):
                if value in mapping:
                    node[key] = ":xliff:" + mapping[value]
                    hits.append(value)
                else:
                    misses.append(f"{key}={value!r}")
            elif key == "labels" and isinstance(value, list):
                for i, item in enumerate(value):
                    if isinstance(item, str) and item.strip() and not item.startswith(":xliff:"):
                        if item in mapping:
                            value[i] = ":xliff:" + mapping[item]
                            hits.append(item)
                        else:
                            misses.append(f"labels[{i}]={item!r}")
            else:
                walk(value, mapping, hits, misses)
    elif isinstance(node, list):
        for value in node:
            walk(value, mapping, hits, misses)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("mapping", help="JSON object: literal text -> XLIFF id")
    parser.add_argument("forms", nargs="+", help=".4DForm files")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--dry-run", action="store_true", help="report only (the default)")
    mode.add_argument("--apply", action="store_true", help="write reviewed changes to the named forms")
    parser.add_argument("--expect-mapping-sha256", help="mapping digest from the reviewed dry run")
    parser.add_argument("--expect-sha256", action="append", default=[], metavar="SHA256",
                        help="form digest from the reviewed dry run; repeat in forms order")
    args = parser.parse_args()

    if args.apply:
        expected = [args.expect_mapping_sha256, *args.expect_sha256]
        if (len(args.expect_sha256) != len(args.forms)
                or any(not value or not re.fullmatch(r"[0-9a-f]{64}", value) for value in expected)):
            parser.error("--apply requires the reviewed mapping digest and one form digest per form")
    elif args.expect_mapping_sha256 or args.expect_sha256:
        parser.error("expected digests are only used with --apply")
    mapping_bytes = Path(args.mapping).read_bytes()
    mapping_digest = hashlib.sha256(mapping_bytes).hexdigest()
    print(f"SHA256 mapping {args.mapping}: {mapping_digest}")
    if args.apply and mapping_digest != args.expect_mapping_sha256:
        parser.error("mapping changed since the reviewed dry run")
    mapping = json.loads(mapping_bytes.decode("utf-8"))
    if not isinstance(mapping, dict) or not all(
            isinstance(key, str) and isinstance(value, str) for key, value in mapping.items()):
        parser.error("mapping must be a JSON object of string values")
    skipped = 0
    changes = []
    seen = set()
    for index, name in enumerate(args.forms):
        path = Path(name)
        if path.is_symlink():
            parser.error(f"refusing form symlink: {path}")
        resolved = path.resolve()
        if resolved in seen:
            parser.error(f"duplicate form path: {path}")
        seen.add(resolved)
        form_bytes = path.read_bytes()
        digest = hashlib.sha256(form_bytes).hexdigest()
        print(f"SHA256 form {path}: {digest}")
        if args.apply and digest != args.expect_sha256[index]:
            parser.error(f"form changed since the reviewed dry run: {path}")
        raw = form_bytes.decode("utf-8")
        bom = BOM if raw.startswith(BOM) else ""
        obj = json.loads(raw[len(bom):])
        if bom + dump(obj) != raw:
            print(f"SKIP {path}: not byte-exact on round-trip")
            skipped += 1
            continue
        hits, misses = [], []
        walk(obj, mapping, hits, misses)
        print(f"{path}: {len(hits)} matched, {len(misses)} unmatched")
        for hit in sorted(set(hits)):
            print("   matched", repr(hit), "->", repr(":xliff:" + mapping[hit]))
        for miss in misses:
            print("   unmatched", miss)
        if hits:
            changes.append((path, form_bytes, (bom + dump(obj)).encode("utf-8")))
    if skipped:
        print(f"{skipped} file(s) skipped: edit them by hand")
        return 1
    if not args.apply:
        print("Dry run: no files written; retain these digests for a reviewed --apply.")
        return 0
    for path, raw, _ in changes:
        if path.is_symlink() or path.read_bytes() != raw:
            parser.error(f"form changed during review: {path}")
    written = []
    try:
        for path, raw, result in changes:
            if path.is_symlink() or path.read_bytes() != raw:
                raise OSError(f"form changed during apply: {path}")
            temporary = None
            try:
                with tempfile.NamedTemporaryFile(
                        mode="wb", dir=path.parent,
                        prefix=f".{path.name}.", delete=False) as f:
                    temporary = Path(f.name)
                    f.write(result)
                os.chmod(temporary, path.stat().st_mode & 0o777)
                if path.is_symlink() or path.read_bytes() != raw:
                    raise OSError(f"form changed during apply: {path}")
                os.replace(temporary, path)
                written.append(path)
            finally:
                if temporary is not None and temporary.exists():
                    temporary.unlink()
    except OSError as exc:
        parser.exit(1, f"failed to apply changes: {exc}; written files: "
                    + (", ".join(map(str, written)) or "none") + "\n")
    print(f"Applied changes to {len(written)} file(s).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
