"""Run one project method that the user named, after the project compiles, and tell the model the result.

Off unless the proxy is started with --run-check. Unlike the compile check this EXECUTES the project's
code, with the user's rights. It runs on a copy, with a new empty data file and without On Startup, but
code that writes to an absolute path, calls a server or starts a program still does so.

The method takes no parameters. It fails when it raises an error, or returns False, a text or a
collection that is not empty. So it can return "expected 11, got 5", or use ASSERT.
"""
import json, re, shutil, subprocess, tempfile
from pathlib import Path

import compile_check as C

MAX_TEXT, TIMEOUT = 300, 30
RUNNER, HANDLER = "fourDRunCheck", "fourDRunCheckError"
INSTRUCTION = ("When there are no errors, the method `%s` is run on a copy of the project and its result is added as well. "
               "You are finished only when it says that the check passed. Do not change `%s`; correct the code it tests.")
# An error may be left over from the start of tool4d. Until the marker exists it is not the project's.
RUN = '''var $got : Variant
ON ERR CALL("%s")
File("/PACKAGE/started").setText("1")
EXECUTE METHOD("%s"; $got)
File("/PACKAGE/result.json").setText(JSON Stringify({got: $got}))
QUIT 4D
'''
ON_ERROR = '''If (File("/PACKAGE/started").exists)
	If (Not(File("/PACKAGE/result.json").exists))
		File("/PACKAGE/result.json").setText(JSON Stringify({error: Error; method: Error method; line: Error line; formula: Error formula; errors: Last errors}))
	End if
	QUIT 4D
	ABORT
End if
'''
HEADER = r"^\s*(?:\w+\s+)*?Function\s+(?:(?:get|set|query|orderBy|event)\s+)?%s\s*(?:\(|:|$)"


def find_method(project, method):
    path = project.parent / "Sources/Methods" / f"{method}.4dm"
    if not re.fullmatch(r"[^\W\d][\w ]*", method) or not path.is_file():
        raise SystemExit(f"the check must be a project method without parameters; {path} was not found")
    return path


def run_copy(project, tool4d, method, source, timeout=TIMEOUT):
    """What the method did, on a copy where its own file has the content `source` (bytes)."""
    with tempfile.TemporaryDirectory(prefix="4drun-", ignore_cleanup_errors=True) as tmp:
        root = Path(tmp).resolve()
        # links are followed: through a copied link the code would change the original
        shutil.copytree(project.parent, root / "Project", ignore_dangling_symlinks=True,
                        ignore=shutil.ignore_patterns("DerivedData", "Trash", ".git"))
        for name in ("Components", "Plugins", "Resources"):
            if (project.parent.parent / name).is_dir():
                shutil.copytree(project.parent.parent / name, root / name, ignore_dangling_symlinks=True)
        methods = root / "Project/Sources/Methods"
        (methods / f"{method}.4dm").write_bytes(source)
        (methods / f"{RUNNER}.4dm").write_text(RUN % (HANDLER, method), encoding="utf-8")
        (methods / f"{HANDLER}.4dm").write_text(ON_ERROR, encoding="utf-8")
        (root / "Data").mkdir()
        started, result, late = root / "started", root / "result.json", False
        for _ in range(2):  # tool4d sometimes exits at startup without doing anything
            try:
                subprocess.run([str(tool4d), "--project", str(root / "Project" / project.name),
                                f"--startup-method={RUNNER}", "--skip-onstartup",
                                f"--data={root / 'Data/check.4DD'}", "--create-data"],
                               capture_output=True, timeout=timeout, stdin=subprocess.DEVNULL)
            except subprocess.TimeoutExpired:
                late = True
            except OSError as e:
                raise C.CheckFailed(f"cannot run tool4d: {e}")
            if started.exists() or late:
                break
        if result.exists():
            return json.loads(result.read_text(encoding="utf-8"))
        if not started.exists():
            raise C.CheckFailed("tool4d did not start the method")
        return {"timeout": timeout} if late else {"ended": True}


def squash(text):
    return re.sub(r"\s+", "", text).lower()


def locate(where, line, formula, read):
    """(file, line in that file) for 4D's `Error method` and `Error line`, or None for what is not certain.

    4D does not count a first line `//%attributes`, and counts from the declaration inside a class. The
    result is compared with the failing statement, because a wrong line misleads more than none."""
    owner, sep, member = where.partition(":") if where.endswith(":constructor") else where.partition(".")
    file = f"Sources/{'Classes' if sep else 'Methods'}/{owner}.4dm"
    lines = read(file)
    if not lines:
        return None, None
    base = 1 if lines[0].lstrip("\ufeff \t").startswith("//%attributes") else 0
    if sep:
        head = r"^\s*(?:\w+\s+)*?Class\s+constructor\b" if where.endswith(":constructor") else HEADER % re.escape(member.split(" ")[-1])
        base = next((n for n, text in enumerate(lines, 1) if re.match(head, text, re.I)), None)
    want = squash(formula or "")
    if not want:
        return file, None
    if base is not None and 0 < base + line <= len(lines) and want in squash(lines[base + line - 1]):
        return file, base + line
    hits = [n for n, text in enumerate(lines, 1) if want in squash(text)]
    return file, hits[0] if len(hits) == 1 else None


def short(text, limit=MAX_TEXT):
    text = " ".join(str(text).split())
    return text if len(text) <= limit else text[:limit] + " ..."


def describe(method, result, read, hints=None):
    """(passed, text for the model)"""
    start = f"[Check `{method}`, run automatically] "
    if "timeout" in result:
        return False, start + f"Failed: it did not finish in {result['timeout']} s and was stopped. Look for a loop that never ends."
    if "ended" in result:
        return False, start + "Failed: 4D ended before the method did. Look for QUIT 4D or ABORT, or for endless recursion."
    if "error" in result:
        said = [e.get("message") for e in result.get("errors") or [] if e.get("message")] or [f"error {result['error']}"]
        file, line = locate(result.get("method") or "", result.get("line") or 0, result.get("formula"), read)
        place = (file or result.get("method") or "an unknown place") + (f" line {line}" if line else "")
        formula = short(result.get("formula") or "", C.MAX_LINE)
        return False, start + f"Failed with a runtime error in {place}" + (f": `{formula}`" if formula else "") + f" -> {short(said[0])}" + "".join(
            "\n" + h for h in (hints.for_error(result) if hints else ()))
    got = result.get("got")
    if got is False or (isinstance(got, (str, list)) and got):
        text = "it returned False" if got is False else got if isinstance(got, str) else json.dumps(got, ensure_ascii=False)
        return False, start + "Failed: " + short(text)
    return True, start + "Passed."


class Runner:
    """Runs the check as it was when the proxy started, so that a changed check cannot hide a failure."""

    def __init__(self, project, tool4d, method, run=run_copy, hints=None):
        self.project, self.tool4d, self.method, self.run = project, tool4d, method, run
        self.hints = hints
        self.path = find_method(project, method)
        self.source = self.path.read_bytes()
        self.instruction = INSTRUCTION % (method, method)
        self.problem = None

    def read(self, file):
        try:
            return (self.project.parent / file).read_text(encoding="utf-8", errors="replace").splitlines()
        except OSError:
            return []

    def result(self):
        return describe(self.method, self.run(self.project, self.tool4d, self.method, self.source), self.read, self.hints)

    def report(self):
        """Text for the model. A check that could not run is not a failure of the code."""
        self.problem = None
        try:
            passed, text = self.result()
        except C.CheckFailed as e:
            self.problem = str(e)
            return f"[Check `{self.method}`] It could not be run this time. This says nothing about the code."
        if not passed:
            text += "\nCorrect the code. The check is run again after each change that compiles."
        try:
            changed = self.path.read_bytes() != self.source
        except OSError:
            changed = True
        return text + (f"\nYour change to `{self.method}` was not used." if changed else "")
