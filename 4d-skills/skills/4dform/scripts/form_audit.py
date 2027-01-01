#!/usr/bin/env python3
"""Static audit of 4D form JSON files for the recurring silent layout and
property mistakes that schema validation cannot see (the schema accepts
everything). Complements form_layout_calc.py, which owns object overlap.

Checks, each tied to an observed live failure:

1. single-line inputs without an explicit "multiline" -- the "automatic"
   default lets a short field accept Return and wrap (input.md). Also the
   opposite mistake, "wordwrap": "normal" with "multiline": "no", which
   cuts wrapping text to one line (seen when "no" was applied in bulk).
2. inputs with no "fill" that sit on a filled rectangle -- an input with no
   fill paints white, so on a dark banner it is white-on-white and invisible
   (property-reference.md, "Background Color").
3. list box column width / minWidth sums that do not leave room for the
   vertical scroll bar (~15 px) -- permanent horizontal scroll bar and a cut
   last column (listbox.md).
4. picture-typed list box columns without "pictureFormat" -- the default
   display truncates instead of scaling (listbox.md).
5. forms without an associated menu bar while the project's menus.json
   defines bars -- the bar then only exists while the start method's
   process keeps it installed (menus.md). menus.json is read from
   --project DIR when given, otherwise from the Sources folder above each
   form (Project/Sources/Forms/<name>/form.4DForm); when none is found the
   check is skipped and a NOTE says so, so a run that cannot see menus.json
   does not pass for a clean one.

Usage:
    python3 form_audit.py <Project/Sources/Forms | <form dir> | <form.4DForm>> [...] [--project DIR]

Exit code 1 for findings, 2 for invalid input, 0 otherwise. stdlib only.
"""

import json
import sys
from pathlib import Path

from form_paths import form_files

SCROLLBAR_RESERVE = 15  # vertical scroll bar width, listbox.md


def load(path):
    with open(path, encoding="utf-8-sig") as f:
        return json.load(f)


def objects_on_all_pages(form):
    pages = form.get("pages") or []
    for i, page in enumerate(pages):
        if page is None:
            continue
        for name, obj in (page.get("objects") or {}).items():
            yield i, name, obj


def boxes_intersect(a, b):
    return not (
        a["left"] + a["width"] <= b["left"]
        or b["left"] + b["width"] <= a["left"]
        or a["top"] + a["height"] <= b["top"]
        or b["top"] + b["height"] <= a["top"]
    )


def audit_form(path, bar_names):
    form = load(path)
    if not isinstance(form, dict):
        raise ValueError(f"{path}: form root must be a JSON object")
    findings = []
    rects = [
        (name, obj)
        for _, name, obj in objects_on_all_pages(form)
        if obj.get("type") == "rectangle"
    ]
    for page, name, obj in objects_on_all_pages(form):
        where = f"{Path(path).name}:{name} (page {page})"

        if obj.get("type") == "input":
            multiline = obj.get("multiline")
            is_picture = obj.get("dataSourceTypeHint") == "picture"
            if multiline == "no" and obj.get("wordwrap") == "normal":
                findings.append(
                    f"{where}: \"wordwrap\": \"normal\" has no effect with "
                    f"\"multiline\": \"no\"; the text is cut to one line (objects/input.md)"
                )
            if multiline is None and not is_picture:
                findings.append(
                    f"{where}: input has no \"multiline\"; set \"no\" explicitly "
                    "on single-line inputs (the \"automatic\" default accepts "
                    "Return and wraps)"
                )
            if "fill" not in obj:
                dark_bands = [
                    rname
                    for rname, r in rects
                    if boxes_intersect(obj, r)
                    and r.get("fill")
                    and r["fill"] not in ("transparent", "#FFFFFF", "white")
                ]
                if dark_bands:
                    findings.append(
                        f"{where}: input has no \"fill\" and sits on rectangle "
                        f"{', '.join(dark_bands)} -- an input with no fill "
                        "paints white: white-on-white on a dark band"
                    )

        if obj.get("type") == "listbox":
            cols = obj.get("columns") or []
            width = obj.get("width") or 0
            wsum = sum(c.get("width") or 0 for c in cols)
            mnsum = sum(c.get("minWidth") or 0 for c in cols)
            budget = width - SCROLLBAR_RESERVE
            if wsum > budget:
                findings.append(
                    f"{where}: column width sum {wsum} exceeds list box width "
                    f"{width} minus {SCROLLBAR_RESERVE}px scroll bar reserve "
                    f"({budget}) -- "
                    + ("columns are clipped, with the horizontal bar hidden"
                       if obj.get("scrollbarHorizontal") == "hidden"
                       else "permanent horizontal scroll bar")
                )
            if mnsum > budget:
                findings.append(
                    f"{where}: column minWidth sum {mnsum} exceeds {budget} "
                    "-- horizontal scroll bar appears as soon as columns "
                    "shrink to minWidth"
                )
            for c in cols:
                if c.get("dataSourceTypeHint") == "picture" and not c.get(
                    "pictureFormat"
                ):
                    findings.append(
                        f"{where}: picture column {c.get('name')} has no "
                        "\"pictureFormat\" -- the default display truncates; "
                        "set \"scaled\" (or proportional*) explicitly"
                    )

    if bar_names is not None and not form.get("menuBar") and "markerBody" not in form:
        findings.append(
            f"{Path(path).parent.name}: form has no associated menu bar "
            f"(\"menuBar\"; project defines: {', '.join(bar_names)}) -- the "
            "bar is then only what SET MENU BAR installed in the start "
            "process (menus.md)"
        )
    return findings


def bar_names_from(menus):
    data = load(menus)
    return [b.get("name") for b in data.get("bars", []) if b.get("name")]


def menus_for_form(path):
    """menus.json of the project a form belongs to: the nearest ancestor
    folder named Sources that holds one (Project/Sources/Forms/X/form.4DForm)."""
    for parent in Path(path).resolve().parents:
        if parent.name == "Sources" and (parent / "menus.json").exists():
            return parent / "menus.json"
    return None


def main(argv):
    argv = list(argv[1:])
    project = None
    if "--project" in argv:
        i = argv.index("--project")
        if i + 1 == len(argv) or argv[i + 1].startswith("--"):
            print("ERROR: --project requires a directory", file=sys.stderr)
            return 2
        project = Path(argv[i + 1])
        del argv[i : i + 2]
    args = argv
    if not args:
        print("ERROR: provide at least one form path", file=sys.stderr)
        return 2
    if project is not None and not project.is_dir():
        print(f"ERROR: project is not a directory: {project}", file=sys.stderr)
        return 2
    try:
        paths = form_files(args)
    except (OSError, ValueError) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        return 2
    notes = []
    project_menus = None
    if project is not None:
        project_menus = project / "Project/Sources/menus.json"
        if not project_menus.exists():
            project_menus = project / "Sources/menus.json"
        if not project_menus.exists():
            project_menus = None
            notes.append(
                f"no menus.json under {project} -- menu bar check skipped"
            )

    all_findings = []
    skipped = 0
    for path in paths:
        menus = project_menus if project is not None else menus_for_form(path)
        if menus is None and project is None:
            skipped += 1
        try:
            bar_names = bar_names_from(menus) if menus is not None else None
            all_findings += audit_form(path, bar_names)
        except (OSError, ValueError) as error:
            print(f"ERROR: {error}", file=sys.stderr)
            return 2
    if skipped:
        notes.append(
            f"{skipped} form(s) not inside a project's Sources folder with a "
            "menus.json -- menu bar check skipped for them; pass --project DIR"
        )

    for f in all_findings:
        print("FINDING:", f)
    for n in notes:
        print("NOTE:", n)
    print(f"{len(paths)} form(s) audited, {len(all_findings)} finding(s)")
    return 1 if all_findings else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
