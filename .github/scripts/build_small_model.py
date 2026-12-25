#!/usr/bin/env python3
"""Generate a small-model knowledge profile from a committed canonical snapshot."""
import argparse
import hashlib
import io
import json
import re
import subprocess
import zipfile
from pathlib import Path

import skill_bundle

ROOT = Path(__file__).resolve().parents[2]
SKILLS = ("4dproject", "4dcatalog", "4dorda", "4dform", "4dlang",
          "4dlsp", "4dcli", "4dcompile-errors", "4dmodernise")
FALLBACKS = ("4dcss", "4dcomponents", "4dplugin", "4dmethods",
             "4dlocalise", "4dsettings")
CHECKER = ROOT / ".github/scripts/small_model_read.py"
GENERATOR = Path(__file__)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def scope(text):
    match = re.search(r"(?ms)^## Scope\s*\n(.*?)(?=^#{2,3} |\Z)", text)
    if not match:
        raise ValueError("missing Scope section")
    return match.group(1).strip()


def build(revision):
    canonical_zip = skill_bundle.build(revision)
    with zipfile.ZipFile(io.BytesIO(canonical_zip)) as source:
        canonical = {name: source.read(name) for name in source.namelist()
                     if name != "MANIFEST.json"}
        modes = {f"canonical/{info.filename}": info.external_attr >> 16 & 0o777
                 for info in source.infolist() if info.filename != "MANIFEST.json"}
        source_manifest = json.loads(source.read("MANIFEST.json"))
    router_source = canonical["AGENTS.md"].decode("utf-8")
    rows = []
    for skill in SKILLS:
        candidates = [line for line in router_source.splitlines()
                      if re.search(rf"\|\s*{re.escape(skill)}\s*\|", line)]
        if len(candidates) != 1:
            raise ValueError(f"expected exactly one canonical router row for {skill}")
        row = candidates[0]
        if skill == "4dproject":
            row = row.replace(", token suffixes, `.gitignore`, `menus.json`, component release tags / Dependency manager version rules, hosted CI release-pipeline failure triage", "")
        elif skill == "4dcli":
            if ";" not in row:
                raise ValueError("4dcli router row changed; review its compact summary")
            row = row.split(";", 1)[0] + " | 4dcli | `skills/4dcli/SKILL.md` |"
        rows.append(row.replace("`skills/", "`canonical/skills/"))
    fallback_topics = []
    for skill in FALLBACKS:
        candidates = [line for line in router_source.splitlines()
                      if re.search(rf"\|\s*{re.escape(skill)}\s*\|", line)]
        if len(candidates) != 1:
            raise ValueError(f"expected exactly one canonical router row for {skill}")
        topic = candidates[0].split("|")[1].strip()
        if skill == "4dlocalise":
            topic = topic.split(", stored enumerations", 1)[0]
        fallback_topics.append(f"{topic} ({skill})")

    router = (
        "# 4D small-model router\n\n"
        "Inspect the project first. Select one primary card; add others only when needed. "
        "Cards are excerpts, not complete instructions. For exact details retrieve canonical "
        "sections before acting; if a task is outside these nine, use the canonical router. "
        "Do not guess APIs. Validate changes and distinguish syntax checks from runtime tests.\n\n"
        "| Task / artifact | Skill | Canonical path |\n|---|---|---|\n"
        + "\n".join(rows) + "\n\n"
        "The following are outside the nine cards; select the canonical router: "
        + "; ".join(fallback_topics) + ".\n\n"
        "Read `cards/<skill>.md` and `cards/pitfalls.md` only when relevant. "
        "Canonical material is under `canonical/`; provision tools in the consumer project, "
        "not inside the skillset. Before tool4d or LSP, check declared components and follow "
        "`canonical/skills/4dcomponents/SKILL.md` as needed.\n\n"
        "Use `python3 small_model_read.py skills/4dlang/SKILL.md --list` to discover "
        "sections, then `python3 small_model_read.py skills/4dlang/SKILL.md "
        "--section 'Tool location' --lines 40`. `--start` pages within the selected "
        "section or heading list, not by the source line numbers shown in a listing. "
        "The checker caps each output at 8192 bytes; use fewer lines if it refuses. "
        "List and retrieve only what the task needs. For unlisted tasks start with "
        "`canonical/AGENTS.md`; canonical paths and tools remain authoritative.\n"
    )
    files = {"AGENTS.md": router.encode(), "small_model_read.py": CHECKER.read_bytes()}
    for skill in SKILLS:
        source = f"skills/{skill}/SKILL.md"
        content = scope(canonical[source].decode("utf-8"))
        files[f"cards/{skill}.md"] = (
            f"# {skill}\n\n{content.replace('](../', '](../canonical/skills/')}\n\n"
            f"Canonical source: `canonical/{source}`. List and read relevant sections "
            "with `small_model_read.py` before implementing.\n").encode()
    pitfalls = canonical["skills/4dlang/references/pitfalls.md"].decode("utf-8")
    lines = pitfalls.splitlines()
    selected = []
    for prefix in ("| No arithmetic precedence |", "| Negation |", "| Text `=` is not exact |",
                   "| No implicit number-to-text conversion |"):
        matches = [line for line in lines if line.startswith(prefix)]
        if len(matches) != 1:
            raise ValueError(f"missing unique pitfalls row: {prefix}")
        selected.extend(matches)
    files["cards/pitfalls.md"] = (
        "# 4D language pitfalls\n\n| Pitfall | Rule |\n|---|---|\n"
        + "\n".join(selected)
        + "\n\nSee `canonical/skills/4dlang/references/pitfalls.md` for context.\n"
    ).encode()
    files.update({f"canonical/{name}": data for name, data in canonical.items()})
    files["LICENSE"] = subprocess.check_output(
        ["git", "-C", str(ROOT), "show", f"{source_manifest['source_revision']}:LICENSE"])
    generator_head = subprocess.check_output(
        ["git", "-C", str(ROOT), "rev-parse", "HEAD"], text=True).strip()
    generator_paths = [GENERATOR, Path(skill_bundle.__file__), CHECKER]
    for path in generator_paths:
        relative = path.relative_to(ROOT).as_posix()
        committed = subprocess.run(
            ["git", "-C", str(ROOT), "show", f"{generator_head}:{relative}"],
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        if committed.returncode or committed.stdout != path.read_bytes():
            generator_head = None
            break
    manifest = {
        "format": 1, "profile": "small-model-32k",
        "source_revision": source_manifest["source_revision"],
        "generator": {"path": ".github/scripts/build_small_model.py", "revision": generator_head,
                      "sha256": sha(GENERATOR.read_bytes())},
        "generator_dependencies": {
            ".github/scripts/skill_bundle.py": sha(Path(skill_bundle.__file__).read_bytes()),
            ".github/scripts/small_model_read.py": sha(CHECKER.read_bytes())},
        "skills": list(SKILLS),
        "measurements": {
            "router_bytes": len(files["AGENTS.md"]),
            "card_bytes": {skill: len(files[f"cards/{skill}.md"]) for skill in SKILLS},
            "pitfalls_bytes": len(files["cards/pitfalls.md"]),
            "exact_tokens": "unavailable: no tokenizer used by generator; measure actual joined payload separately",
            "loaded_knowledge": "router plus task-selected cards and retrieved sections, not the full archive",
        },
        "files": [{"path": name, "bytes": len(data), "sha256": sha(data),
                   "mode": f"{modes.get(name, 0o644):04o}"}
                  for name, data in sorted(files.items())],
    }
    files["MANIFEST.json"] = (json.dumps(manifest, indent=2, ensure_ascii=False) + "\n").encode()
    result = io.BytesIO()
    with zipfile.ZipFile(result, "w", compression=zipfile.ZIP_STORED) as target:
        for name, data in sorted(files.items()):
            info = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
            info.create_system = 3
            info.external_attr = (0o100000 | modes.get(name, 0o644)) << 16
            target.writestr(info, data)
    return result.getvalue()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--revision", default="HEAD")
    parser.add_argument("--output", type=Path, required=True, help="new ZIP; never overwritten")
    args = parser.parse_args()
    payload = build(args.revision)
    with args.output.open("xb") as target:
        target.write(payload)
    print(f"{args.output}: {len(payload)} bytes; sha256 {sha(payload)}")


if __name__ == "__main__":
    main()
