"""Compile a 4D project whenever its source files change, and tell the model what is wrong.

The proxy calls Watcher.apply() on each request. When a tool has just run and a .4dm file is
different, a copy of the project is compiled with tool4d and the first errors are appended to
that tool's result. The model neither has to ask for the check nor can skip it. Only the newest
report stays in the conversation, so repeated attempts do not fill the context.

The project's own code is compiled, never executed: a separate, empty project calls
`Compile project` on the copy. Only with a runner (see run_check.py, off by default) is a method
of the project also run, when nothing is left to correct for the compiler.
"""
import hashlib, json, re, shutil, subprocess, sys, tempfile, threading, unicodedata
from pathlib import Path

MAX_ERRORS, MAX_LINE, TIMEOUT = 5, 160, 60
DONE = "You are finished only when it reports no errors."
INSTRUCTION = ("Write code into the project's files with your tools, not in the chat. After each change to a .4dm file "
               "the 4D project is compiled automatically and the result is added to that tool's output. If it lists "
               "errors, fix the file and look at the next result. " + DONE)
CLEAN = "[4D compiler, run automatically after this change] No errors in "
UNDECLARED = re.compile(r"^The variable ([^$].*) has not been explicitly declared\.?$")
DRIVER = '''var $r : Object:=Compile project(File("/PACKAGE/copy/Project/%s"); {targets: []})
var $out : Collection:=[]
var $e : Object
For each ($e; $r.errors)
	If ($e.isError)
		$out.push({message: $e.message; line: $e.lineInFile; path: ($e.code.file=Null) ? "" : $e.code.file.path})
	End if
End for each
File("/PACKAGE/report.json").setText(JSON Stringify({errors: $out}))
QUIT 4D
'''


class CheckFailed(Exception):
    """The check itself did not work; says nothing about the code."""


def name(path):
    return unicodedata.normalize("NFC", path)  # macOS may hand out the decomposed form


def find_project(folder):
    folder = Path(folder).resolve()
    found = sorted((folder / "Project").glob("*.4DProject")) or sorted(folder.glob("*.4DProject"))
    if len(found) != 1:
        raise SystemExit(f"expected one .4DProject in {folder}/Project, found {len(found)}")
    return found[0]


def compile_copy(project, tool4d):
    """[{file, line, message}] for the project file `project`; `file` is relative to its Project folder."""
    with tempfile.TemporaryDirectory(prefix="4dcheck-") as tmp:
        root = Path(tmp).resolve()
        shutil.copytree(project.parent, root / "copy/Project", symlinks=True,
                        ignore=shutil.ignore_patterns("DerivedData", "Trash", ".git"))
        components = project.parent.parent / "Components"
        if components.is_dir():
            shutil.copytree(components, root / "copy/Components", symlinks=True)
        methods = root / "Project/Sources/Methods"
        methods.mkdir(parents=True)
        (root / "Project/Driver.4DProject").write_text('{"compatibilityVersion":2100}')
        (methods / "check.4dm").write_text(DRIVER % project.name.replace('"', '\\"'), encoding="utf-8")
        report = root / "report.json"
        for _ in range(2):  # tool4d sometimes exits at startup without doing anything
            try:
                subprocess.run([str(tool4d), "--project", str(root / "Project/Driver.4DProject"),
                                "--startup-method=check", "--dataless", "--skip-onstartup"],
                               capture_output=True, timeout=TIMEOUT, stdin=subprocess.DEVNULL)
            except subprocess.TimeoutExpired:
                raise CheckFailed(f"tool4d did not finish in {TIMEOUT} s")
            except OSError as e:
                raise CheckFailed(f"cannot run tool4d: {e}")
            if report.exists():
                break
        else:
            raise CheckFailed("tool4d wrote no report")
        out = []
        for e in json.loads(report.read_text(encoding="utf-8"))["errors"]:
            # 4D gives "/SOURCES/Methods/a.4dm", or nothing for an error that belongs to no file
            out.append({"file": name(re.sub(r"^/SOURCES/", "Sources/", e.get("path") or "")),
                        "line": e.get("line"), "message": e["message"]})
        return out


def explain(message, source):
    """4D takes an unknown command for a variable. Say so when the source calls it like a command."""
    m = UNDECLARED.match(message)
    call = m and re.search(r"(?<![\w$.])" + re.escape(m[1]) + r"(?=\s*\()", source, re.I)
    return f"`{call[0]}` is not a 4D command or a method of this project" if call else message


def describe(errors, changed, before, read, hints=None):
    """Text for the model: errors in changed files, then errors elsewhere that were not there before."""
    mine = [e for e in errors if e["file"] in changed]
    other = [e for e in errors if e["file"] not in changed and (e["file"], e["message"]) not in before]
    lines_hit = {}  # one row per source line, with at most two messages; more only repeat the cause
    for e in sorted(mine, key=lambda e: (e["file"], e["line"] or 0)) + other:
        said = lines_hit.setdefault((e["file"], e["line"]), [])
        text = explain(e["message"], read(e["file"], e["line"]))
        if text not in said:
            said.append(text)
    rows = [{"file": f, "line": n, "message": "; ".join(sorted(said, key=lambda t: "is not a 4D command" not in t)[:2])} for (f, n), said in lines_hit.items()]
    if not rows:
        return CLEAN + f"{', '.join(sorted(changed))}."
    lines = [f"[4D compiler, run automatically after this change] {len(rows)} line(s) with errors:"]
    for e in rows[:MAX_ERRORS]:
        source = read(e["file"], e["line"])
        lines.append(f"- {e['file'] or 'project'}" + (f" line {e['line']}" if e["line"] else "") +
                     (f": `{source[:MAX_LINE]}`" if source else "") + f" -> {e['message']}")
    if len(rows) > MAX_ERRORS:
        lines.append(f"- and {len(rows) - MAX_ERRORS} more; fix these first.")
    if hints:
        lines += hints.for_compiler([e["message"] for e in rows[:MAX_ERRORS]], [read(e["file"], e["line"]) for e in rows[:MAX_ERRORS]])
    lines.append("Fix these in the file. It is compiled again after each change.")
    return "\n".join(lines)


class Watcher:
    def __init__(self, folder, tool4d, compile=compile_copy, runner=None, hints=None):
        self.project = find_project(folder)
        self.tool4d, self.compile, self.runner, self.hints = tool4d, compile, runner, hints
        self.lock = threading.Lock()
        self.start = self.seen = self.snapshot()
        self.before = None         # errors that existed before the model changed anything
        self.note = None           # (key of the tool message, report)
        self.runs = 0
        self.baseline()

    def snapshot(self):
        root = self.project.parent
        out = {}
        for p in sorted(root.glob("Sources/**/*.4dm")):
            try:
                out[name(p.relative_to(root).as_posix())] = hashlib.sha256(p.read_bytes()).hexdigest()
            except OSError:
                pass  # deleted or being written; the next request sees it
        return out

    def baseline(self):
        self.before = {(e["file"], e["message"]) for e in self.compile(self.project, self.tool4d)}

    def source(self, rel, line):
        try:
            return (self.project.parent / rel).read_text(encoding="utf-8", errors="replace").splitlines()[line - 1].strip()
        except (OSError, IndexError, TypeError):
            return ""

    def check(self):
        """Report for the model; None if nothing changed since the last check, "" if nothing is left to say."""
        now = self.snapshot()
        if now == self.seen:
            return None
        changed = {p for p in now if self.start.get(p) != now[p]}
        errors = self.compile(self.project, self.tool4d)
        self.seen = now
        self.runs += 1
        if not changed:
            return ""
        report = describe(errors, changed, self.before, self.source, self.hints)
        return f"{report}\n{self.runner.report()}" if self.runner and report.startswith(CLEAN) else report

    def apply(self, body):
        """The request with the instruction (only if the client offers tools) and the newest report."""
        messages = self.attach(body.get("messages") or [])
        if body.get("tools"):
            instruction = INSTRUCTION.removesuffix(DONE) + self.runner.instruction if self.runner else INSTRUCTION
            if messages and messages[0].get("role") in ("system", "developer"):
                messages = [append(messages[0], instruction), *messages[1:]]
            else:
                messages = [{"role": "system", "content": instruction}, *messages]
        return {**body, "messages": messages}

    def attach(self, messages):
        """The messages, with the newest report appended to the tool result it belongs to."""
        with self.lock:
            last = messages[-1] if messages else {}
            if last.get("role") == "tool":
                report = self.check()
                if report is not None:  # an undone change also withdraws the old report
                    self.note = (key(messages, len(messages) - 1), report) if report else None
            if not self.note:
                return messages
            return [append(m, self.note[1]) if m.get("role") == "tool" and key(messages, i) == self.note[0] else m
                    for i, m in enumerate(messages)]


def key(messages, i):
    return messages[i].get("tool_call_id") or "", i


def append(message, text):
    content = message.get("content")
    if isinstance(content, list):
        return {**message, "content": [*content, {"type": "text", "text": text}]}
    return {**message, "content": f"{content or ''}\n\n{text}".strip()}


def main():
    """compile_check.py PROJECT_FOLDER TOOL4D: compile once and print the errors, to try the setup."""
    project, tool4d = find_project(sys.argv[1]), sys.argv[2]
    errors = compile_copy(project, tool4d)
    for e in errors:
        print(f"{e['file'] or 'project'}:{e['line'] or ''} {e['message']}")
    print(f"{len(errors)} error(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
