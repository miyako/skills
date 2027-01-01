#!/usr/bin/env python3
"""Report orphaned object methods in 4D project forms.

An ObjectMethods/*.4dm file that no object references through a "method"
property is never called: no error, the control just does nothing.

Usage: check_object_methods.py [Project/Sources/Forms | <form dir> | <form.4DForm> ...]
Exit code 0 when every form is wired, 1 for findings, 2 for invalid input.
"""
import json, os, sys

from form_paths import form_directories


def walk(node, found):
    if isinstance(node, dict):
        if isinstance(node.get("method"), str):
            found.append(node)
        for v in node.values():
            walk(v, found)
    elif isinstance(node, list):
        for v in node:
            walk(v, found)


def check(form_dir):
    form = os.path.join(form_dir, "form.4DForm")
    with open(form, encoding="utf-8-sig") as fh:
        data = json.load(fh)
    if not isinstance(data, dict):
        raise ValueError(f"{form}: form root must be a JSON object")
    nodes = []
    walk(data, nodes)
    refs = {n["method"] for n in nodes}
    problems = []
    om = os.path.join(form_dir, "ObjectMethods")
    files = sorted(os.listdir(om)) if os.path.isdir(om) else []
    for name in files:
        if name.endswith(".4dm") and f"ObjectMethods/{name}" not in refs:
            problems.append(f"{form}: ObjectMethods/{name} is never referenced (orphaned, will not run)")
    for ref in sorted(refs):
        if not os.path.isfile(os.path.join(form_dir, ref)):
            problems.append(f"{form}: \"method\": \"{ref}\" points to a missing file")
    for node in nodes:
        ref = node["method"]
        if (ref.startswith("ObjectMethods/") and not node.get("events")
                and os.path.isfile(os.path.join(form_dir, ref))):
            problems.append(f"{form}: {ref} has no \"events\" on its object (will not be triggered)")
    return problems


def main(argv):
    roots = argv or ["Project/Sources/Forms"]
    try:
        dirs = form_directories(roots)
    except (OSError, ValueError) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        return 2
    try:
        problems = [p for d in dirs for p in check(d)]
    except (OSError, ValueError) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        return 2
    print("\n".join(problems) if problems else f"ok: {len(dirs)} form(s), every object method is wired")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
