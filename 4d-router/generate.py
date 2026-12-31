#!/usr/bin/env python3
"""Generate compact cards and the retrieval index from the canonical skills.

Everything written under --out is derived; never edit it by hand.
    python3 4d-router/generate.py [--root 4d-skills] [--out 4d-router/dist] [--check]
"""
import argparse, hashlib, json, re, subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "router"))
import canon

CARD_CHARS = 2400
SECTION_CHARS, CODE_SECTION_CHARS = 1300, 2700  # rows per included section; "+code" sections carry the syntax itself
HINTS = ("4dlang", "references/runtime-errors.md")  # shown with an error by router/hints.py
RULE = re.compile(r"\b(never|do not|don't|must|always)\b", re.I)


def clip(text, limit):
    if len(text) <= limit:
        return text
    cut = text[:limit]
    return cut[: max(cut.rfind(". "), cut.rfind("\n"), limit // 2) + 1].rstrip() + " …"


def first_sentences(text, limit):
    out = ""
    for s in re.split(r"(?<=\.)\s+", text):
        if out and len(out) + len(s) > limit:
            break
        out = (out + " " + s).strip()
    return clip(out, limit)


def rules(body, limit):
    """Whole bullet items / paragraphs that state an obligation, in document order."""
    out, used = [], 0
    prose = re.sub(r"```.*?```", "", body, flags=re.S)
    for block in re.split(r"\n\s*\n|\n(?=\s*(?:[*-]|\d+\.) )", prose):
        b = " ".join(block.split()).lstrip("*- ").strip()
        if not b or b.startswith(("#", "|")) or not RULE.search(b) or len(b) > 320:
            continue
        if b.endswith(":") or used + len(b) > limit:
            continue
        out.append("- " + b)
        used += len(b)
    return out


def table_rows(sec_list, limit):
    """Compact 'task -> place' lines from route tables, keeping only the first two columns."""
    out, used = [], 0
    for s in sec_list:
        if not re.search(r"rout", s["title"], re.I):
            continue
        for line in s["text"].splitlines():
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if not line.startswith("|") or len(cells) < 2 or set(cells[0]) <= set("-: ") or cells[0].lower() in ("task", "need", "task involves"):
                continue
            row = "- " + re.sub(r"\[([^\]]+)\]\([^)]*\)", r"\1", f"{cells[0]} -> {cells[1]}")
            if used + len(row) > limit:
                return out
            out.append(row)
            used += len(row)
    return out


class MissingInclude(Exception):
    pass


def essentials(skill, specs, limit):
    """Extract sections that rules.json marks as essential: one line per table row or bullet."""
    out, used = [], 0
    for spec in specs:
        optional = spec.startswith("?")  # a section that may not exist on this branch yet
        with_code = spec.endswith("+code")  # also copy the section's 4d examples, outside the row budget
        doc, _, sid = spec.lstrip("?").removesuffix("+code").partition("#")
        sec = next((s for s in canon.sections(skill["docs"].get(doc, "")) if s["id"] == sid), None)
        if not sec:
            if optional:
                continue
            raise MissingInclude(spec)
        lines = sec["text"].splitlines()
        for line, following in zip(lines, lines[1:] + [""]):
            if re.match(r"\|[\s:|-]+$", following):  # a table's header row states no fact
                continue
            cells = [c.strip().replace("\\|", "|") for c in re.split(r"(?<!\\)\|", line.strip().strip("|"))]
            if line.startswith("|") and len(cells) >= 2 and not set(cells[0]) <= set("-: "):
                row = f"- {cells[0]}: {first_sentences(cells[1], 110)}"
            elif re.match(r"[*-] ", line):
                row = "- " + first_sentences(line[2:], 160)
            else:
                continue
            row = re.sub(r"\[([^\]]+)\]\([^)]*\)", r"\1", row)
            if used + len(row) > limit:
                break
            out.append(row)
            used += len(row)
        if with_code:
            out += re.findall(r"^```4d\n.*?^```", sec["text"], re.S | re.M)
    return out


def card(name, skill, include=(), prose_rules=True):
    body = skill["docs"]["SKILL.md"]
    secs = canon.sections(body)
    parts = [f"## {name}", first_sentences(skill["description"], 420)]
    # Each included section has its own budget, so adding one cannot push another off the card.
    groups = [essentials(skill, [spec], CODE_SECTION_CHARS if spec.endswith("+code") else SECTION_CHARS) for spec in include]
    groups = [g for g in groups if g]
    e = [row for g in groups for row in g]
    size = [sum(len(row) + 1 for row in g) for g in groups] or [0]
    extra = max(0, size[0] - SECTION_CHARS) + sum(size[1:])
    if e:
        parts += ["Essential facts (extracted):", *e]
    r = [x for x in rules(body, 900) if x not in e] if prose_rules else []
    if r:
        parts += ["Rules (extracted):", *r]
    t = table_rows(secs, 600)
    if t:
        parts += ["Routes (extracted):", *t]
    refs = [p for p in skill["docs"] if p != "SKILL.md"]
    ids = [s["id"] for s in secs if s["level"] == 2]
    tail = f"More: read_section(\"{name}\", id). Sections: " + ", ".join(ids)
    if refs:
        tail += ". Reference files: " + ", ".join(refs)
    tail = clip(tail, 650)
    return clip("\n".join(parts), CARD_CHARS + extra - len(tail)) + "\n" + tail + "\n"


def hints(skills):
    """Error code or unknown name -> what to do, from the tables of one reference file (see HINTS)."""
    skill, doc = HINTS
    out = {"codes": {}, "names": {}, "members": {}}
    for sec in canon.sections(skills[skill]["docs"].get(doc, "") if skill in skills else ""):
        kind = {"runtime-errors-by-code": "codes", "names-that-do-not-exist": "names"}.get(sec["id"])
        for line in sec["text"].splitlines() if kind else ():
            cells = [c.strip().replace("\\|", "|") for c in re.split(r"(?<!\\)\|", line.strip().strip("|"))]
            for key in re.findall(r"`([^`]+)`", cells[0]) if line.startswith("|") else ():
                if key.startswith("."):
                    out["members"][key.strip(".()").lower()] = cells[-1]
                else:
                    out[kind][key.lower()] = cells[-1]
    return out


def sha(data):
    return hashlib.sha256(data).hexdigest()


def git(*a, cwd):
    try:
        return subprocess.check_output(["git", *a], cwd=cwd, text=True, stderr=subprocess.DEVNULL).strip()
    except Exception:
        return "unknown"


def build(root, out):
    skills = canon.load(root)
    rules_cfg = json.loads((HERE / "rules.json").read_text())
    no_rules = rules_cfg.get("omit_rules", ())  # skills whose own prose rules are not about writing code
    (out / "cards").mkdir(parents=True, exist_ok=True)
    for old in (out / "cards").glob("*.md"):
        old.unlink()
    index, sources, missing = {}, {}, []
    for name, sk in skills.items():
        try:
            text = card(name, sk, rules_cfg.get("include", {}).get(name, ()), name not in no_rules)
        except MissingInclude as err:
            missing.append(f"{name}: {err}")
            text = card(name, sk, prose_rules=name not in no_rules)
        (out / "cards" / f"{name}.md").write_text(text, encoding="utf-8")
        hint = rules_cfg["hints"].get(name) or first_sentences(sk["description"], 110)
        index[name] = {
            "hint": hint,
            "card_chars": len(text),
            "docs": {p: [{"id": s["id"], "title": s["title"], "chars": len(s["text"])} for s in canon.sections(d)]
                     for p, d in sk["docs"].items()},
        }
        for p in sk["docs"]:
            f = Path(root, "skills", name, p)
            sources[f"skills/{name}/{p}"] = sha(f.read_bytes())
    (out / "index.json").write_text(json.dumps(index, indent=1, sort_keys=True) + "\n")
    found = hints(skills)
    if not found["codes"] or not found["names"]:
        missing.append(f"hints: no tables in {'/'.join(HINTS)}")
    (out / "hints.json").write_text(json.dumps(found, indent=1, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8")
    repo = Path(root).resolve().parent
    outputs = {p.relative_to(out).as_posix(): sha(p.read_bytes())
               for p in sorted(out.rglob("*")) if p.is_file() and p.name != "manifest.json"}
    manifest = {
        "profile": "small-model-32k",
        "source_commit": git("log", "-1", "--format=%H", "--", Path(root).name, cwd=repo),
        "source_dirty": bool(git("status", "--porcelain", "--", Path(root).name, cwd=repo)),
        "generator_sha256": sha(Path(__file__).read_bytes() + (HERE / "router/canon.py").read_bytes()),
        "rules_sha256": sha((HERE / "rules.json").read_bytes()),
        "limits": {"card_chars": CARD_CHARS},
        "sources": sources,
        "outputs": outputs,
    }
    (out / "manifest.json").write_text(json.dumps(manifest, indent=1, sort_keys=True) + "\n")
    unmapped = sorted(set(skills) - set(rules_cfg["skills"]))
    stale = sorted(set(rules_cfg["skills"]) - set(skills))
    return unmapped, stale, missing


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--root", default=str(HERE.parent / "4d-skills"))
    ap.add_argument("--out", default=str(HERE / "dist"))
    ap.add_argument("--check", action="store_true", help="fail on unmapped skills or non-reproducible output")
    a = ap.parse_args()
    unmapped, stale, missing = build(a.root, Path(a.out))
    for n in missing:
        print(f"REVIEW: essential section no longer exists: {n}")
    for n in unmapped:
        print(f"REVIEW: skill '{n}' has no routing entry in rules.json")
    for n in stale:
        print(f"REVIEW: rules.json names missing skill '{n}'")
    if a.check:
        with tempfile.TemporaryDirectory() as t:
            build(a.root, Path(t))
            for p in Path(t).rglob("*"):
                if p.is_file() and p.read_bytes() != (Path(a.out) / p.relative_to(t)).read_bytes():
                    print(f"FAIL: non-reproducible {p.relative_to(t)}")
                    return 1
        return 1 if unmapped or stale or missing else 0
    return 0


if __name__ == "__main__":
    sys.exit(main())
