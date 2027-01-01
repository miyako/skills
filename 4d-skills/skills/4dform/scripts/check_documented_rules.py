#!/usr/bin/env python3
"""Run the documented per-object rules over 4D project forms.

Every rule checked here is written down in the object references
(button.md, input.md, listbox.md, ...) -- and every one of them has been
violated in a shipped port anyway, because prose is not re-read at ship
time. This script re-checks them mechanically so the audit does not
depend on recall. Run it in the Definition of Done, next to
check_object_methods.py.

Usage: check_documented_rules.py [Project/Sources/Forms | <form dir> | <form.4DForm> ...]
Exit code 0 when clean, 1 for findings, 2 for invalid input.
Warnings (review flags) exit 0.
"""
import json, os, re, sys
from pathlib import Path

from form_paths import form_directories

SCHEMA = Path(__file__).resolve().parents[3] / "schemas/4dform/formsSchema.json"


def load_format_patterns():
    with SCHEMA.open(encoding="utf-8-sig") as fh:
        types = json.load(fh)["definitions"]["types"]
    return {key: re.compile(types[key]["pattern"]) for key in ("dateFormat", "timeFormat")}


def objects(form):
    for page in form.get("pages", []):
        if isinstance(page, dict):
            yield from page.get("objects", {}).items()


def check(form_dir, format_patterns=None):
    form_path = os.path.join(form_dir, "form.4DForm")
    with open(form_path, encoding="utf-8-sig") as fh:
        form = json.load(fh)
    if not isinstance(form, dict):
        raise ValueError(f"{form_path}: form root must be a JSON object")
    if format_patterns is None:
        format_patterns = load_format_patterns()
    problems, warnings = [], []
    objs = objects(form)
    # Print forms (they declare print markers) never have a frontmost window.
    if "menuBar" not in form and "markerBody" not in form:
        warnings.append(f"{form_path}: no associated menuBar (edit actions rely on it "
                        "when the window is frontmost -- input.md, Associated menu bar)")
    for name, o in objs:
        t = o.get("type")
        # Picture inputs have no text to wrap (form_audit.py skips them too).
        if (t == "input" and "multiline" not in o
                and o.get("dataSourceTypeHint") != "picture"):
            problems.append(f"{form_path}: {name}: input without \"multiline\" "
                            "(automatic accepts Return and wraps -- input.md)")
        if t == "listbox":
            ds = o.get("dataSource", "")
            cols = json.dumps(o.get("columns", []))
            if "listboxType" not in o and ("This." in cols or "selection" in ds.lower()):
                problems.append(f"{form_path}: {name}: list box without \"listboxType\" "
                                "(entity selection / collection stays EMPTY with no error "
                                "-- listbox.md)")
        if t == "button":
            style = o.get("style", "regular")
            if style == "flat" and o.get("borderStyle") == "none":
                problems.append(f"{form_path}: {name}: flat + borderStyle none paints a "
                                "white pill (use style toolbar -- button.md)")
            if (o.get("borderFillColor") or o.get("borderColor")) and not (
                    style == "custom" and o.get("borderStyle") == "custom"):
                problems.append(f"{form_path}: {name}: border colours without "
                                "style custom + borderStyle custom are ignored "
                                "(button.md, Coloured buttons)")
            if o.get("defaultButton"):
                warnings.append(f"{form_path}: {name}: defaultButton captures the Return "
                                "key -- confirm this form has an accept/confirm flow "
                                "(button.md, checkbox.md)")
        for key, pattern in format_patterns.items():
            v = o.get(key)
            if isinstance(v, str) and not pattern.search(v):
                problems.append(f"{form_path}: {name}: {key} \"{v}\" is not permitted "
                                "by the bundled schema (input.md)")
    return problems, warnings


def main():
    roots = sys.argv[1:] or ["Project/Sources/Forms"]
    try:
        dirs = form_directories(roots)
    except (OSError, ValueError) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        sys.exit(2)
    problems, warnings = [], []
    try:
        format_patterns = load_format_patterns()
        for d in dirs:
            p, w = check(d, format_patterns)
            problems += p
            warnings += w
    except (OSError, ValueError, KeyError, re.error) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        sys.exit(2)
    for line in problems:
        print("ERROR:", line)
    for line in warnings:
        print("REVIEW:", line)
    if problems:
        sys.exit(1)


if __name__ == "__main__":
    main()
