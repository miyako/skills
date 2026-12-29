"""Deterministic router: file suffixes, paths and specific terms -> skills, with reasons."""
import json, re
from pathlib import Path

CONTEXT_4D = re.compile(r"(?<![\w-])4D(?![\w-]*chess)|\.4D\w+|\.4dm\b|tool4d|\bORDA\b|\bds\.|\bcs\.|:C\d+|\bForm\.|Project/Sources")
THRESHOLD, MAX_SKILLS = 3, 3


class Router:
    def __init__(self, rules_path):
        cfg = json.loads(Path(rules_path).read_text())
        self.hints = cfg["hints"]
        self.rules = {
            n: {"ext": r.get("ext", []), "ext_score": r.get("ext_score", THRESHOLD),
                "strong": [re.compile(p, re.I) for p in r.get("strong", [])],
                "weak": [re.compile(p, re.I) for p in r.get("weak", [])]}
            for n, r in cfg["skills"].items()
        }
        self.companion = cfg.get("companion") or {"skill": None, "always": [], "if_code": [], "code": []}
        self.code = [re.compile(p, re.I) for p in self.companion["code"]]

    def pair(self, picked, task, files=()):
        """Selected skills plus the language card when they mean writing 4D code. Never selects anything on its own.

        The companion may be a fourth skill: it supports the topics chosen and must not displace one."""
        c = self.companion
        if not picked or not c["skill"] or c["skill"] in picked:
            return picked
        text = " ".join([task, *files])
        if any(s in c["always"] for s in picked) or (
                any(s in c["if_code"] for s in picked) and any(p.search(text) for p in self.code)):
            return picked + [c["skill"]]
        return picked

    def route(self, task, files=()):
        """{'skills': [...], 'confident': bool, 'context4d': bool, 'why': {skill: [signals]}}"""
        files = [f.lower() for f in files]
        mentioned = [m.lower() for m in re.findall(r"[\w/\\.-]*\.\w{2,9}\b", task)]
        names = files + mentioned
        context = bool(CONTEXT_4D.search(task + " " + " ".join(files)) or any(".4d" in f for f in files))
        scores, why = {}, {}
        for skill, r in self.rules.items():
            score, reasons = 0, []
            for e in r["ext"]:
                if any(f.endswith(e) for f in names):
                    score += r["ext_score"]
                    reasons.append("file " + e)
                    break
            for p in r["strong"]:
                if p.search(task):
                    score += 3
                    reasons.append("term " + p.pattern)
            if context:
                for p in r["weak"]:
                    if p.search(task):
                        score += 1
                        reasons.append("weak " + p.pattern)
            if score:
                scores[skill], why[skill] = score, reasons
        chosen = sorted((s for s in scores if scores[s] >= THRESHOLD), key=lambda s: (-scores[s], s))[:MAX_SKILLS]
        return {"skills": chosen, "confident": bool(chosen), "context4d": context, "scores": scores,
                "why": {s: why[s] for s in chosen}}
