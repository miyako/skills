"""Read canonical skills: frontmatter, sections and reference files."""
import re
from pathlib import Path

HEAD = re.compile(r"^(#{1,4})\s+(.*?)\s*$")


def frontmatter(text):
    m = re.match(r"---\n(.*?)\n---\n", text, re.S)
    if not m:
        return {}, text
    meta, key = {}, None
    for line in m.group(1).splitlines():
        k = re.match(r"^([\w-]+):\s*(.*)$", line)
        if k:
            key = k.group(1)
            meta[key] = "" if k.group(2) in (">", "|", ">-", "|-") else k.group(2)
        elif key:
            meta[key] = (meta[key] + " " + line.strip()).strip()
    return meta, text[m.end():]


def slug(title):
    return re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-") or "section"


def sections(text):
    """Split Markdown into heading-delimited sections; fenced '#' lines are not headings."""
    out, cur, fence, seen = [], {"id": "intro", "title": "Introduction", "level": 1, "lines": []}, False, {}
    for line in text.splitlines():
        if line.lstrip().startswith("```"):
            fence = not fence
        m = None if fence else HEAD.match(line)
        if m:
            out.append(cur)
            title = m.group(2)
            base = slug(title)
            seen[base] = seen.get(base, 0) + 1
            sid = base if seen[base] == 1 else f"{base}-{seen[base]}"
            cur = {"id": sid, "title": title, "level": len(m.group(1)), "lines": [line]}
        else:
            cur["lines"].append(line)
    out.append(cur)
    for s in out:
        s["text"] = "\n".join(s.pop("lines")).strip()
    return [s for s in out if s["text"]]


def load(root):
    """{skill: {description, body, docs: {relpath: text}}} from a skillset root."""
    skills = {}
    for d in sorted(Path(root, "skills").iterdir()):
        f = d / "SKILL.md"
        if not f.is_file():
            continue
        meta, body = frontmatter(f.read_text(encoding="utf-8"))
        docs = {"SKILL.md": body}
        for r in sorted((d / "references").rglob("*.md")) if (d / "references").is_dir() else []:
            docs[r.relative_to(d).as_posix()] = r.read_text(encoding="utf-8")
        skills[d.name] = {"description": " ".join(meta.get("description", "").split()), "docs": docs}
    return skills
