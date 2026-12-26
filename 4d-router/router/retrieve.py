"""Bounded, explicit-error access to cards and canonical sections."""
import json
from pathlib import Path
import canon

PAGE_CHARS = 5000


class Library:
    def __init__(self, root, dist):
        self.skills = canon.load(root)
        self.dist = Path(dist)
        self.index = json.loads((self.dist / "index.json").read_text())

    def _name(self, name):
        n = str(name).strip().strip("/").split("/")[-1].lower()
        if n in self.skills:
            return n, None
        near = [s for s in self.skills if n and (n in s or s in n)]
        hint = ", ".join(near) if near else ", ".join(self.skills)
        return None, f"ERROR unknown skill '{name}'. Did you mean: {hint}"

    def card(self, name):
        n, err = self._name(name)
        return err or (self.dist / "cards" / f"{n}.md").read_text()

    def section(self, skill, section="", page=1):
        n, err = self._name(skill)
        if err:
            return err
        docs = self.skills[n]["docs"]
        want = str(section).strip().lstrip("#")
        doc, _, frag = want.partition("#")
        if doc in docs:
            text = docs[doc]
            if frag:
                hits = [s for s in canon.sections(text) if s["id"] == canon.slug(frag)]
                if not hits:
                    return f"ERROR no section '{frag}' in {doc}. Sections: " + ", ".join(s["id"] for s in canon.sections(text))
                text = subtree(text, hits[0]["id"])
        else:
            key = canon.slug(want)
            found = [(p, s) for p, d in docs.items() for s in canon.sections(d)]
            hits = [x for x in found if x[1]["id"] == key] or [x for x in found if want and key in x[1]["id"]]
            main = [x for x in hits if x[0] == "SKILL.md"]
            if len(hits) > 1 and len(main) != 1:
                return "ERROR ambiguous section; use one of: " + ", ".join(f"{p}#{s['id']}" for p, s in hits[:12])
            if not hits:
                return f"ERROR no section '{section}' in {n}. Sections: " + ", ".join(
                    s["id"] for s in canon.sections(docs["SKILL.md"])) + ". Files: " + ", ".join(docs)
            path, sec = (main or hits)[0]
            text = subtree(docs[path], sec["id"])
        pages = paginate(text)
        try:
            page = int(page or 1)
        except (TypeError, ValueError):
            return f"ERROR page must be a number, got {page!r}"
        if not 1 <= page <= len(pages):
            return f"ERROR page {page} out of range 1..{len(pages)}"
        more = f"\n[truncated: page {page}/{len(pages)}; call again with page={page + 1}]" if page < len(pages) else ""
        return pages[page - 1] + more


def subtree(doc, sid):
    """A section together with its subsections, so a parent heading is not returned empty."""
    secs = canon.sections(doc)
    i = next(i for i, s in enumerate(secs) if s["id"] == sid)
    out = [secs[i]["text"]]
    for s in secs[i + 1:]:
        if secs[i]["id"] == "intro" or s["level"] <= secs[i]["level"]:
            break
        out.append(s["text"])
    return "\n\n".join(out)


def paginate(text, limit=PAGE_CHARS):
    """Split on line boundaries (hard split only for a single oversize line); lossless."""
    pages, cur = [], ""
    for line in text.splitlines(keepends=True):
        while len(line) > limit:
            if cur:
                pages.append(cur)
                cur = ""
            pages.append(line[:limit])
            line = line[limit:]
        if len(cur) + len(line) > limit:
            pages.append(cur)
            cur = ""
        cur += line
    if cur or not pages:
        pages.append(cur)
    return pages
