#!/usr/bin/env python3
"""Static audit of 4D form JSON files for the recurring silent layout and
property mistakes that schema validation cannot see (the schema accepts
everything). Complements form_layout_calc.py, which owns object overlap.

Checks, each tied to an observed live failure:

1. single-line inputs without an explicit "multiline" -- the "automatic"
   default lets a short field accept Return and wrap (input.md).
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
   process keeps it installed (menus.md).

Usage:
    python3 form_audit.py <form.4DForm> [more.4DForm ...] [--project DIR]

Exit code 1 when any finding is reported, 0 otherwise. stdlib only.
"""

import json
import sys
from pathlib import Path

SCROLLBAR_RESERVE = 15  # vertical scroll bar width, listbox.md


def load(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def objects_on_all_pages(form):
    pages = form.get("pages") or []
    for i, page in enumerate(pages):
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
                    f"({budget}) -- permanent horizontal scroll bar"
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

    if bar_names is not None and not form.get("menuBar"):
        findings.append(
            f"{Path(path).parent.name}: form has no associated menu bar "
            f"(\"menuBar\"; project defines: {', '.join(bar_names)}) -- the "
            "bar is then only what SET MENU BAR installed in the start "
            "process (menus.md)"
        )
    return findings


def main(argv):
    argv = list(argv[1:])
    project = None
    if "--project" in argv:
        i = argv.index("--project")
        project = Path(argv[i + 1])
        del argv[i : i + 2]
    args = argv
    bar_names = None
    if project is not None:
        menus = project / "Project/Sources/menus.json"
        if not menus.exists():
            menus = project / "Sources/menus.json"
        if menus.exists():
            data = load(menus)
            bar_names = [b.get("name") for b in data.get("bars", []) if b.get("name")]

    all_findings = []
    for path in args:
        all_findings += audit_form(path, bar_names)

    for f in all_findings:
        print("FINDING:", f)
    print(f"{len(args)} form(s) audited, {len(all_findings)} finding(s)")
    return 1 if all_findings else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
