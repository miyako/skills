#!/usr/bin/env python3
"""Validate generated catalog JSON and consistency with the skill sources."""

import argparse
import json
import sys
from pathlib import Path

from generate_ai_catalog import (
    CATALOG_PATH,
    CatalogError,
    SKILLSET_ROOT,
    _read_overrides,
    _unique_object,
    build_catalog,
    render_catalog,
)


def validate_catalog(root=SKILLSET_ROOT):
    root = Path(root).resolve()
    path = root / CATALOG_PATH
    errors = []
    try:
        raw = path.read_bytes()
        text = raw.decode("utf-8")
    except (OSError, UnicodeError) as error:
        return [f"{path}: cannot read UTF-8 JSON: {error}"], None
    try:
        catalog = json.loads(text, object_pairs_hook=_unique_object)
    except (json.JSONDecodeError, CatalogError) as error:
        return [f"{path}: invalid JSON: {error}"], None

    try:
        expected = build_catalog(root)
    except CatalogError as error:
        return [str(error)], catalog

    if not isinstance(catalog, dict):
        errors.append("catalog root must be a JSON object")
    elif not isinstance(catalog.get("entries"), list):
        errors.append("catalog entries must be an array")
    elif catalog != expected:
        errors.append("catalog is inconsistent with skill frontmatter or query overrides")
    if text != render_catalog(expected):
        errors.append("catalog is not the deterministic generated representation")
    return errors, catalog


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=SKILLSET_ROOT, help="skillset root")
    args = parser.parse_args(argv)
    errors, catalog = validate_catalog(args.root)
    if errors:
        print("\n".join(f"error: {error}" for error in errors), file=sys.stderr)
        return 1
    entries = catalog["entries"]
    curated = len(_read_overrides(args.root.resolve()))
    restricted = sum(
        1
        for entry in entries
        if entry["displayName"].startswith(("demo-", "technote-"))
    )
    print(
        f"OK: {len(entries)} entries, {curated} curated representative-query sets, "
        f"{restricted} demo/technote-specific skills"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
