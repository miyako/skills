#!/usr/bin/env python3
"""Convert "fake buttons" in .4DForm files into real, themeable buttons.

A fake button is an invisible button ("display": false) drawn on top of a
rectangle (the coloured background) and a text object (the label). It cannot
follow the form theme (Liquid Glass, Fluent UI), dark mode or keyboard focus,
and its label is a separate object to localise.

On each page the script pairs every invisible button with
  * the rectangles whose bounds match the button's (within --tolerance px), and
  * the text objects whose top-left corner lies inside the button.
It then deletes those rectangles and labels, moves the label's text to the
button ("text"), removes the button's display/height/bottom/borderStyle/
fontSize/fontWeight, adds the CSS class (default "default"; the height comes
from the theme rules in 4dcss) and recentres "top" for --height.

The default is a dry run. Supply --output to create a new file without
modifying the source. Ambiguous or shared matches are left alone. Review
each proposed removal and the resulting diff before using the output.
"""
import argparse
import json

BOM = "\ufeff"
DROP = ("display", "height", "bottom", "borderStyle", "fontSize", "fontWeight")


def dump(obj):
    return json.dumps(obj, indent="\t", ensure_ascii=False)


def inside(o, b, tol):
    return (b["left"] - tol <= o.get("left", -1) <= b["left"] + b.get("width", 0)
            and b["top"] - tol <= o.get("top", -1) <= b["top"] + b.get("height", 0))


def same_bounds(o, b, tol):
    return all(abs(o.get(k, -10**6) - b.get(k, 0)) <= tol for k in ("left", "top", "width", "height"))


def convert_page(objects, args, report):
    changed = 0
    candidates = []
    for name, button in objects.items():
        if button.get("type") != "button" or button.get("display") is not False:
            continue
        labels = [n for n, o in objects.items() if o.get("type") == "text" and inside(o, button, args.tolerance)]
        backs = [n for n, o in objects.items() if o.get("type") == "rectangle" and same_bounds(o, button, args.tolerance)]
        candidates.append((name, labels, backs))
    for name, labels, backs in candidates:
        if len(labels) != 1 or len(backs) != 1:
            report.append(f"   {name}: {len(labels)} label(s) {labels}, {len(backs)} background(s) {backs}, left alone")
            continue
        label, background = labels[0], backs[0]
        if any(other_name != name and (label in other_labels or background in other_backs)
               for other_name, other_labels, other_backs in candidates):
            report.append(f"   {name}: shared label or background, left alone")
            continue
        button = objects[name]
        text = objects[label].get("text", "")
        report.append(f"   {name}: label {label} {text!r}, background {background}")
        changed += 1
        old_height = button.get("height", args.height)
        for key in DROP:
            button.pop(key, None)
        button["text"] = text
        button["top"] = button["top"] + (old_height - args.height) // 2
        classes = button.get("class", "").split()
        if args.css_class not in classes:
            button["class"] = " ".join(classes + [args.css_class])
        for n in (label, background):
            del objects[n]
    return changed


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("form", help="source .4DForm file")
    parser.add_argument("--class", dest="css_class", default="default", help="CSS class to add (default: default)")
    parser.add_argument("--height", type=int, default=27, help="theme height used to recentre top (default: 27, Liquid Glass)")
    parser.add_argument("--tolerance", type=int, default=2, help="pixels of slack when matching bounds (default: 2)")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--dry-run", action="store_true", help="report only (the default)")
    mode.add_argument("--output", help="create a new file with the proposed changes")
    args = parser.parse_args()

    with open(args.form, encoding="utf-8", newline="") as f:
        raw = f.read()
    bom = BOM if raw.startswith(BOM) else ""
    eol = "\n" if raw.endswith("\n") else ""
    obj = json.loads(raw[len(bom):])
    if bom + dump(obj) + eol != raw:
        parser.exit(1, f"SKIP {args.form}: not byte-exact on round-trip\n")
    report, changed = [], 0
    for page in obj.get("pages") or []:
        if page and page.get("objects"):
            changed += convert_page(page["objects"], args, report)
    print(f"{args.form}: {changed} proposed" + ("" if args.output else " (dry run)"))
    for line in report:
        print(line)
    if args.output:
        with open(args.output, "x", encoding="utf-8", newline="") as f:
            f.write(bom + dump(obj) + eol)


if __name__ == "__main__":
    main()
