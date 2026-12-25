#!/usr/bin/env python3
"""Run the documented per-object rules over 4D project forms.

Every rule checked here is written down in the object references
(button.md, input.md, listbox.md, ...) -- and every one of them has been
violated in a shipped port anyway, because prose is not re-read at ship
time. This script re-checks them mechanically so the audit does not
depend on recall. Run it in the Definition of Done, next to
check_object_methods.py.

Usage: check_documented_rules.py [Project/Sources/Forms | <form dir> ...]
Exit code 0 when clean, 1 for findings, 2 for invalid input.
Warnings (review flags) exit 0.
"""
import json, os, sys

from form_paths import form_directories

DATE_FORMAT_ENUMS = {
    "systemShort", "systemLong", "systemMedium", "systemShort blankIfNull",
    "systemLong blankIfNull", "systemMedium blankIfNull",
    "ISO8601", "RFC2822", "RFC1123", "blankIfNull",
}


def objects(form):
    out = {}
    for page in form.get("pages", []):
        if isinstance(page, dict):
            out.update(page.get("objects", {}))
    return out


def check(form_dir):
    form_path = os.path.join(form_dir, "form.4DForm")
    with open(form_path, encoding="utf-8-sig") as fh:
        form = json.load(fh)
    if not isinstance(form, dict):
        raise ValueError(f"{form_path}: form root must be a JSON object")
    problems, warnings = [], []
    objs = objects(form)
    if "menuBar" not in form:
        warnings.append(f"{form_path}: no associated menuBar (edit actions rely on it "
                        "when the window is frontmost -- input.md, Associated menu bar)")
    for name, o in objs.items():
        t = o.get("type")
        if t == "input" and "multiline" not in o:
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
        for key in ("dateFormat", "timeFormat"):
            v = o.get(key)
            if isinstance(v, str) and v not in DATE_FORMAT_ENUMS:
                problems.append(f"{form_path}: {name}: {key} \"{v}\" is not a named enum "
                                "(custom patterns fail schema validation -- input.md)")
    return problems, warnings


def main():
    roots = sys.argv[1:] or ["Project/Sources/Forms"]
    try:
        dirs = form_directories(roots)
    except ValueError as error:
        print(f"ERROR: {error}", file=sys.stderr)
        sys.exit(2)
    problems, warnings = [], []
    try:
        for d in dirs:
            p, w = check(d)
            problems += p
            warnings += w
    except (OSError, ValueError) as error:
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
