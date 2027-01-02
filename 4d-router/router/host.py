"""Host side of each strategy: what goes into the model's context, and the tool loop.

The host (this code), not the model, calls the router and injects its choice.
"""
import json, re, time
from pathlib import Path
import canon, llama
from retrieve import Library
from route import Router

HERE = Path(__file__).resolve().parent.parent
RESERVE, MAX_TURNS = 2048, 6
MAX_CALLS = 4  # tool results per request, same for every strategy; then the model must answer
STRATEGIES = ("baseline", "cards", "det", "llm", "hybrid", "routed")

PREAMBLE = ("You are a coding agent working inside a 4D project repository. 4D differs from other platforms, so "
            "before writing or changing anything 4D, use the matching guidance: what is provided below, or load it "
            "with the tools. Load only what the request needs, which may be more than one skill. If the request does "
            "not need 4D knowledge (unrelated, small talk, too vague to act on), answer briefly without loading "
            "anything. Project files cannot be read or changed in this session; the tools serve guidance only, so "
            "answer from the request and the guidance.")
ROUTER_PROMPT = ("You route requests made in a 4D project to guidance skills. Choose the skills needed to carry out "
                 "the request: usually one, sometimes two or three (one per distinct part of the work). Return an "
                 "empty list if it is unrelated to 4D work, small talk, too vague to act on, or a general question "
                 "that needs no guidance. Never add a skill just in case, even if asked to load everything. Pick by what the "
                 "work is about, not by the open file alone: querying or saving records is data work even inside a "
                 ".4dm file. Technote skills are only for a technote-localisation repository; do not choose them "
                 "for ordinary projects or attendee demos. Use demo-localise for localising an attendee demo.\n\nSkills:\n")

# Per-model request options that keep routing cheap; discovered from each chat template.
FAST = {"gpt-oss-20b": {"chat_template_kwargs": {"reasoning_effort": "low"}},
        "qwen3.6-35b": {"reasoning_effort": "none"}, "gemma4-26b": {"reasoning_effort": "none"},
        "qwen4-35b": {"chat_template_kwargs": {"reasoning_effort": "low"}},
        "qwen3-coder-30b": {}, "lfm2.5-24b": {}}

# LFM2.5 always thinks before the constrained JSON, so it needs more room to finish.
ROUTER_MAX = {"lfm2.5-24b": 4000}
# Models whose classifier is slower and weaker than the rules when the rules do fire (measured on dev).
SHORT_CIRCUIT = {"lfm2.5-24b"}


def fn(name, desc, props, required):
    return {"type": "function", "function": {"name": name, "description": desc, "parameters": {
        "type": "object", "properties": props, "required": required}}}


S, I = {"type": "string"}, {"type": "integer"}


def scope_attendee_demo(picked, task, files):
    text = " ".join([task, *files])
    attendee = re.search(r"\battendees?\b|参加者", text, re.I)
    demo = re.search(r"\bdemos?\b|\bdemonstrations?\b", text, re.I)
    technote = re.search(r"\btech[- ]?notes?\b", text, re.I)
    non_technote = re.search(r"\b(?:not|outside) (?:a |the )?tech[- ]?notes?\b", text, re.I)
    if attendee and demo and (not technote or non_technote):
        return [name for name in picked if not name.startswith("technote-")]
    return picked


class Host:
    def __init__(self, repo_root=None, dist=None, rules=None):
        root = Path(repo_root or HERE.parent / "4d-skills")
        self.root = root
        self.lib = Library(root, dist or HERE / "dist")
        self.router = Router(rules or HERE / "rules.json")
        self.hints = self.router.hints
        self.names = sorted(self.lib.skills)

    def index(self):
        return "\n".join(f"{n}: {self.hints.get(n, '')}" for n in self.names)

    # -- routing side call (separate context; never enters the working conversation)
    def classify(self, model, task, files, seed):
        text = task if len(task) <= 3000 else task[:2000] + "\n[...]\n" + task[-800:]
        schema = {"type": "object", "properties": {"skills": {"type": "array", "maxItems": 3, "items": {
            "type": "string", "enum": self.names}}}, "required": ["skills"]}
        r = llama.chat([{"role": "system", "content": ROUTER_PROMPT + self.index()},
                        {"role": "user", "content": user_message(text, files)}],
                       response_format={"type": "json_object", "schema": schema},
                       max_tokens=ROUTER_MAX.get(model, 1200), temperature=0.2, seed=seed, **FAST.get(model, {}))
        try:
            picked = json.loads(r["choices"][0]["message"].get("content") or "")["skills"]
            error = None
        except Exception as e:
            picked, error = [], f"router output unparsable: {e}"
        return list(dict.fromkeys(picked))[:3], r["usage"], error

    def setup(self, strategy, model, task, files, seed):
        """(system prompt, tools, injected skills, routing record)"""
        route = {"prompt_tokens": 0, "completion_tokens": 0, "method": None, "error": None}
        read_section = fn("read_section", "Read one section of a skill (bounded; paginated).",
                          {"skill": S, "section": S, "page": I}, ["skill", "section"])
        if strategy == "baseline":
            agents = (self.root / "AGENTS.md").read_text()
            tools = [fn("load_skill", "Load a skill's full SKILL.md.", {"name": S}, ["name"]),
                     fn("read_file", "Read a skill reference file, e.g. 4dorda/references/queries.md.", {"path": S}, ["path"])]
            return PREAMBLE + "\n\n" + agents, tools, [], route
        if strategy == "cards":
            tools = [fn("load_card", "Load the compact card of a skill.", {"name": S}, ["name"]), read_section]
            return PREAMBLE + "\n\nSkill index:\n" + self.index(), tools, [], route

        tools = [read_section]
        picked = []
        det = self.router.route(task, files)
        if strategy == "det" or (det["confident"] and (strategy == "hybrid" or (strategy == "routed" and model in SHORT_CIRCUIT))):
            picked, route["method"], route["why"] = det["skills"], "deterministic", det["why"]
        else:
            picked, usage, route["error"] = self.classify(model, task, files, seed)
            route.update(method="model", prompt_tokens=usage["prompt_tokens"],
                         completion_tokens=usage["completion_tokens"])
        if strategy == "routed":
            # Classifier picks, plus skills that an open or named file's suffix identifies outright.
            by_file = [s for s in det["skills"] if any(w.startswith("file ") for w in det["why"][s])]
            picked = list(dict.fromkeys(picked + by_file))[:3]
        scoped = scope_attendee_demo(picked, task, files)
        if scoped != picked:
            route["excluded_out_of_scope"] = [s for s in picked if s not in scoped]
        picked = scoped
        picked = self.router.pair(picked, task, files)  # code-writing skills bring the language card along
        if strategy == "routed":
            # Nothing selected: no guidance and no tools, so an unrelated request costs almost nothing.
            tools = [fn("read_section", "Read one section of a selected skill (bounded; paginated).",
                        {"skill": {"type": "string", "enum": picked}, "section": S, "page": I},
                        ["skill", "section"])] if picked else []
        if strategy == "hybrid":
            tools.insert(0, fn("load_card", "Load another skill card if the included guidance is missing something.",
                               {"name": {"type": "string", "enum": self.names}}, ["name"]))
        system = PREAMBLE
        if picked:
            system += "\n\nGuidance selected for this request:\n\n" + "\n".join(self.lib.card(n) for n in picked)
        return system, tools, picked, route

    def call(self, name, args, loaded):
        """Execute a tool call. Returns (text, skill whose content entered the context or None)."""
        def known(n):
            n = str(n).strip().strip("/").split("/")[-1].lower()
            return n if n in self.lib.skills else None
        if name in ("load_skill", "load_card"):
            n = known(args.get("name", ""))
            if not n:
                return self.lib.card(args.get("name", "")), None
            if (name, n) in loaded:
                return f"{n} is already loaded above.", n
            loaded.add((name, n))
            text = (self.root / "skills" / n / "SKILL.md").read_text() if name == "load_skill" else self.lib.card(n)
            return text, n
        if name == "read_file":
            p = str(args.get("path", "")).strip().lstrip("./").removeprefix("skills/")
            skill, _, rel = p.partition("/")
            text = self.lib.skills.get(skill, {}).get("docs", {}).get(rel)
            return (text, skill) if text is not None else (
                f"ERROR '{p}' is not a skill file. Project files are not available; answer from the request.", None)
        if name == "read_section":
            text = self.lib.section(args.get("skill", ""), args.get("section", ""), args.get("page", 1))
            return text, None if text.startswith("ERROR") else known(args.get("skill", ""))
        return f"ERROR unknown tool '{name}'", None


def user_message(task, files):
    return (f"Open files: {', '.join(files)}\n\n" if files else "") + task


def without_tools(messages):
    """Final turn once the budget is spent: same guidance, no tool protocol in the prompt.

    Forbidding calls with tool_choice instead made models write them out as answer text.
    """
    found = [m["content"] for m in messages if m["role"] == "tool" and not m["content"].startswith("ERROR")]
    system = messages[0]["content"] + "\n\nGuidance already retrieved:\n\n" + "\n\n".join(found)
    return [{"role": "system", "content": system + "\n\nNo more lookups are available. Answer the request now."},
            messages[1]]


def run(host, strategy, model, task, files, seed, max_tokens=700):
    started = time.time()
    system, tools, selected, route = host.setup(strategy, model, task, files, seed)
    user = user_message(task, files)
    messages = [{"role": "system", "content": system}, {"role": "user", "content": user}]
    selected, loaded = list(selected), {("load_card", s) for s in selected}
    opts = FAST.get(model, {})
    rec = {"route": route, "status": "ok", "calls": [], "turns": 0, "prompt_total": 0, "completion_total": 0,
           "peak_context": 0, "answer": ""}
    # Cost of the bare task through the same template: everything above this is routing/knowledge overhead.
    rec["base_tokens"] = llama.prompt_tokens([{"role": "system", "content": "You are a coding agent."},
                                              {"role": "user", "content": user}], **opts)
    first = llama.prompt_tokens(messages, tools, **opts)
    rec["initial_context"] = first
    while rec["turns"] < MAX_TURNS:
        size = llama.prompt_tokens(messages, tools, **opts)
        rec["peak_context"] = max(rec["peak_context"], size)
        if size > llama.CTX - RESERVE:
            rec["status"] = "context_overflow"
            break
        try:
            r = llama.chat(messages, tools, max_tokens=max_tokens, temperature=0.2, seed=seed, **opts)
        except RuntimeError as e:
            rec["status"] = "server_error: " + str(e)[:300]
            break
        rec["turns"] += 1
        u, msg = r["usage"], r["choices"][0]["message"]
        rec["prompt_total"] += u["prompt_tokens"]
        rec["completion_total"] += u["completion_tokens"]
        rec["peak_context"] = max(rec["peak_context"], u["prompt_tokens"])
        calls = msg.get("tool_calls") or []
        if not calls:
            rec["answer"] = msg.get("content") or ""
            rec["finish"] = r["choices"][0]["finish_reason"]
            break
        messages.append(msg)
        for c in calls:
            try:
                args = json.loads(c["function"]["arguments"] or "{}")
            except json.JSONDecodeError:
                args = {}
                c["function"]["arguments"] = "{}"  # the chat template cannot render malformed JSON
            key = (c["function"]["name"], json.dumps(args, sort_keys=True))
            if len(rec["calls"]) >= MAX_CALLS:  # models can ask for dozens of calls in a single turn
                text, skill = "ERROR tool budget used; not executed", None
            elif any((x["tool"], json.dumps(x["args"], sort_keys=True)) == key for x in rec["calls"]):
                text, skill = "Already provided above. Answer the request now.", None
            else:
                text, skill = host.call(c["function"]["name"], args, loaded)
            if len(rec["calls"]) + 1 == MAX_CALLS:
                text += "\n[tool budget used]"
            rec["calls"].append({"tool": c["function"]["name"], "args": args, "chars": len(text),
                                 "error": text.startswith("ERROR")})
            if skill and skill not in selected:
                selected.append(skill)
            messages.append({"role": "tool", "tool_call_id": c.get("id"), "content": text})
        if len(rec["calls"]) >= MAX_CALLS and tools:
            messages, tools = without_tools(messages), None
    else:
        rec["status"] = "turn_limit"
    rec["selected"] = selected
    rec["knowledge_tokens"] = max(0, rec["peak_context"] - rec["base_tokens"])
    rec["processed_tokens"] = rec["prompt_total"] + rec["completion_total"] + route["prompt_tokens"] + route["completion_tokens"]
    rec["seconds"] = round(time.time() - started, 2)
    return rec
