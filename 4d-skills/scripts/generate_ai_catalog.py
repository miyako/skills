#!/usr/bin/env python3
"""Generate the ARD catalog for the 4D Agent Skills in this skillset."""

import argparse
import json
import re
import sys
from pathlib import Path

import yaml

SKILLSET_ROOT = Path(__file__).resolve().parents[1]
CATALOG_PATH = Path(".well-known/ai-catalog.json")
QUERY_PATH = Path("discovery/queries.json")
REPOSITORY = "miyako/skills"
DEFAULT_BRANCH = "main"
PUBLISHER_DOMAIN = "miyako.github.io"
SKILL_MEDIA_TYPE = "application/agent-skills+md"
NAME_PATTERN = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")


class CatalogError(ValueError):
    """Raised when source metadata cannot produce a valid catalog."""


def _unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise CatalogError(f"duplicate JSON object key: {key!r}")
        result[key] = value
    return result


def _relative(path, root):
    try:
        return path.relative_to(root).as_posix()
    except ValueError:
        return str(path)


def catalog_path(root=SKILLSET_ROOT):
    """Return the single generated catalog path at the repository root."""
    return Path(root).resolve().parent / CATALOG_PATH


def _read_frontmatter(path, root):
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except (OSError, UnicodeError) as error:
        raise CatalogError(f"{_relative(path, root)}: cannot read UTF-8: {error}") from error

    if not lines or lines[0] != "---":
        raise CatalogError(f"{_relative(path, root)}: missing YAML frontmatter")
    try:
        closing = lines.index("---", 1)
    except ValueError as error:
        raise CatalogError(f"{_relative(path, root)}: unterminated YAML frontmatter") from error

    try:
        metadata = yaml.safe_load("\n".join(lines[1:closing]))
    except yaml.YAMLError as error:
        raise CatalogError(f"{_relative(path, root)}: invalid YAML frontmatter: {error}") from error
    if not isinstance(metadata, dict):
        raise CatalogError(f"{_relative(path, root)}: frontmatter must be a YAML mapping")
    return metadata


def _read_overrides(root):
    path = root / QUERY_PATH
    if not path.exists():
        return {}
    try:
        overrides = json.loads(
            path.read_text(encoding="utf-8"), object_pairs_hook=_unique_object
        )
    except (OSError, UnicodeError, json.JSONDecodeError, CatalogError) as error:
        raise CatalogError(f"{_relative(path, root)}: invalid query overrides: {error}") from error
    if not isinstance(overrides, dict):
        raise CatalogError(f"{_relative(path, root)}: query overrides must be a JSON object")
    return overrides


def _fallback_queries(name, description):
    label = name.replace("-", " ")
    summary = " ".join(description.split())
    return [
        f"How do I use {label}?",
        f"I need help with {summary}",
    ]


def resource_identifier(name):
    """Return a stable publisher-scoped identifier based only on the skill name."""
    return f"urn:air:{PUBLISHER_DOMAIN}:4d-skills/{name}:skill"


def resource_url(name):
    """Return the raw Markdown URL for a skill on the repository default branch."""
    return (
        f"https://raw.githubusercontent.com/{REPOSITORY}/{DEFAULT_BRANCH}/"
        f"4d-skills/skills/{name}/SKILL.md"
    )


def build_catalog(root=SKILLSET_ROOT):
    root = Path(root).resolve()
    skills_dir = root / "skills"
    if not skills_dir.is_dir():
        raise CatalogError(f"{_relative(skills_dir, root)}: skills directory does not exist")

    overrides = _read_overrides(root)
    skill_paths = sorted(skills_dir.glob("*/SKILL.md"), key=lambda path: path.parent.name)
    source_skills = []
    seen_names = set()

    for path in skill_paths:
        metadata = _read_frontmatter(path, root)
        name = metadata.get("name")
        description = metadata.get("description")
        location = _relative(path, root)
        if not isinstance(name, str) or not NAME_PATTERN.fullmatch(name):
            raise CatalogError(f"{location}: missing or invalid skill name {name!r}")
        if name in seen_names:
            raise CatalogError(f"{location}: duplicate skill name {name!r}")
        seen_names.add(name)
        if not isinstance(description, str) or not description.strip():
            raise CatalogError(f"{location}: missing or empty description")
        if len(description) > 1024:
            raise CatalogError(f"{location}: description exceeds 1024 characters")
        source_skills.append((path, name, description.strip()))

    for path, name, _ in source_skills:
        if name != path.parent.name:
            raise CatalogError(
                f"{_relative(path, root)}: frontmatter name {name!r} does not match "
                f"directory {path.parent.name!r}"
            )

    unknown_overrides = sorted(set(overrides) - seen_names)
    if unknown_overrides:
        raise CatalogError(
            f"{_relative(root / QUERY_PATH, root)}: overrides reference unknown skills: "
            + ", ".join(unknown_overrides)
        )

    entries = []
    for _, name, description in source_skills:
        queries = overrides.get(name, _fallback_queries(name, description))
        if (
            not isinstance(queries, list)
            or not 2 <= len(queries) <= 5
            or any(not isinstance(query, str) or not query.strip() for query in queries)
        ):
            raise CatalogError(
                f"{_relative(root / QUERY_PATH, root)}: {name!r} must have 2 to 5 "
                "non-empty representative queries"
            )
        entries.append(
            {
                "identifier": resource_identifier(name),
                "displayName": name,
                "type": SKILL_MEDIA_TYPE,
                "url": resource_url(name),
                "description": description,
                "representativeQueries": [query.strip() for query in queries],
            }
        )

    return {"specVersion": "0.9", "entries": entries}


def render_catalog(catalog):
    return json.dumps(catalog, ensure_ascii=False, indent=2) + "\n"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=SKILLSET_ROOT, help="skillset root")
    parser.add_argument(
        "--check",
        action="store_true",
        help="fail if the committed catalog differs from generated output",
    )
    args = parser.parse_args(argv)
    root = args.root.resolve()
    destination = catalog_path(root)
    try:
        rendered = render_catalog(build_catalog(root))
        if args.check:
            try:
                current = destination.read_text(encoding="utf-8")
            except (OSError, UnicodeError) as error:
                raise CatalogError(
                    f"{_relative(destination, root)}: cannot read catalog: {error}"
                ) from error
            if current != rendered:
                raise CatalogError(
                    f"{_relative(destination, root)} is stale; run "
                    "python3 4d-skills/scripts/generate_ai_catalog.py"
                )
            print(f"OK: {_relative(destination, root)} is current")
        else:
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_text(rendered, encoding="utf-8", newline="\n")
            print(f"Wrote {_relative(destination, root)}")
    except CatalogError as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
