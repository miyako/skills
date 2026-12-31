"""One line of advice for an error, taken from the skills, so that it arrives when it is needed.

dist/hints.json is generated from the tables in 4dlang/references/runtime-errors.md. Runtime errors
are looked up by 4D's error code, which is the same in every language of 4D, names by the name.
"""
import json, re
from pathlib import Path

MAX_HINTS = 2
UNKNOWN = re.compile(r"^`([^`]+)` is not a 4D command")
MEMBER = re.compile(r"\.([^\W\d]\w*)")
NO_MEMBER = {"-10729", "317", "-10716"}   # errors about what follows a dot


class Hints:
    def __init__(self, data):
        self.codes, self.names, self.members = data["codes"], data["names"], data["members"]

    def for_error(self, result):
        """For what run_check got from 4D: the errors, outermost first, and the failing statement."""
        codes = [str(e["errCode"]) for e in result.get("errors") or [] if e.get("errCode") is not None]
        codes = codes or [str(result.get("error"))]
        found = []
        if NO_MEMBER & set(codes):   # a known wrong name says more than the general advice
            found = self.member(result.get("formula") or "")
        found = found or [self.codes[c] for c in codes if c in self.codes]
        if "-10508" in codes:
            text = (result.get("formula") or "").lower()
            found = [h for n, h in self.names.items() if re.search(rf"(?<![\w$.]){re.escape(n)}\s*\(", text)] or found
        return lines(found)

    def member(self, statement):
        if re.search(r"\bcs\.", statement):   # a class of the project; the table is about collections and objects
            return []
        return [f"`.{m}` does not exist: {self.members[m.lower()]}" for m in MEMBER.findall(statement) if m.lower() in self.members]

    def for_compiler(self, messages, sources):
        """For the messages of compile_check.describe and the source line of each."""
        found = []
        for message, source in zip(messages, sources):
            for part in message.split("; "):
                m = UNKNOWN.match(part)
                if m and m[1].lower() in self.names:
                    found.append(f"instead of `{m[1]}`: {self.names[m[1].lower()]}")
        return lines(found)


def lines(found):
    return ["Hint: " + h for h in list(dict.fromkeys(found))[:MAX_HINTS]]


def load(dist):
    """None when the distribution has no hints; errors are then shown as they are."""
    path = Path(dist) / "hints.json"
    return Hints(json.loads(path.read_text(encoding="utf-8"))) if path.is_file() else None
