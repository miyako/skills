#!/usr/bin/env python3
"""Plan or apply reviewed conversions of grouped one-column list boxes."""

# Conversion approach adapted from miyako/fixerupper; see ../THIRD_PARTY_LICENSE.
import argparse
import copy
import hashlib
import json
import math
import os
from pathlib import Path
import sys
import tempfile


BEHAVIOR_KEYS = {
    "method", "events", "dataSource", "selectionSource", "selectedItemsSource",
    "currentItemSource", "currentItemPositionSource", "rowStyleSource",
}
BASE_KEYS = {"type", "top", "left", "width", "height", "columns", "scrollbarVertical"}


def valid_number(value):
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)


def nested_names(value):
    if isinstance(value, dict):
        if isinstance(value.get("name"), str):
            yield value["name"]
        for child in value.values():
            yield from nested_names(child)
    elif isinstance(value, list):
        for child in value:
            yield from nested_names(child)


def candidate_for_group(form, group, members):
    pages = form.get("pages")
    editor = form.get("editor")
    groups = editor.get("groups") if isinstance(editor, dict) else None
    if not isinstance(pages, list) or not isinstance(groups, dict):
        return None, "invalid pages or editor groups"
    if not isinstance(group, str) or not group or not isinstance(members, list):
        return None, "invalid group name or members"
    if len(members) < 2 or not all(isinstance(x, str) and x for x in members):
        return None, "group must contain at least two named objects"
    if len(set(members)) != len(members):
        return None, "duplicate group members"
    for other, other_members in groups.items():
        if other != group and isinstance(other_members, list) and (set(members) & set(x for x in other_members if isinstance(x, str)) or group in other_members):
            return None, "objects or replacement name belong to another group"

    objects_by_page = []
    for index, page in enumerate(pages):
        if page is None:
            continue
        if not isinstance(page, dict):
            return None, "invalid page"
        objects = page.get("objects", {})
        if not isinstance(objects, dict):
            return None, "invalid page objects"
        if group in objects:
            return None, "replacement group name already exists as an object"
        if any(group in set(nested_names(obj)) for obj in objects.values()):
            return None, "replacement group name already exists in an object"
        objects_by_page.append((index, page, objects))
    occurrences = {
        name: [(index, page, objects[name]) for index, page, objects in objects_by_page if name in objects]
        for name in members
    }
    if any(len(found) != 1 for found in occurrences.values()):
        return None, "missing or multiply defined group member"
    page_indexes = {found[0][0] for found in occurrences.values()}
    if len(page_indexes) != 1:
        return None, "group members span multiple pages"
    page_index = next(iter(page_indexes))
    page = occurrences[members[0]][0][1]
    columns, discarded = [], {}
    bounds = []
    for name in members:
        obj = occurrences[name][0][2]
        if not isinstance(obj, dict) or obj.get("type") != "listbox":
            return None, f"{name}: not a list box"
        cols = obj.get("columns")
        if not isinstance(cols, list) or len(cols) != 1 or not isinstance(cols[0], dict):
            return None, f"{name}: not a single-column list box"
        if any(key in obj for key in BEHAVIOR_KEYS):
            return None, f"{name}: object-level behavior or data binding requires manual migration"
        if obj.get("selectionMode", "single") != "single":
            return None, f"{name}: selection mode requires manual migration"
        geometry = [obj.get(key) for key in ("top", "left", "width", "height")]
        if not all(valid_number(x) for x in geometry) or geometry[2] <= 0 or geometry[3] <= 0:
            return None, f"{name}: invalid geometry"
        top, left, width, height = geometry
        if any(left < other_left + other_width and other_left < left + width
               and top < other_top + other_height and other_top < top + height
               for other_top, other_left, other_width, other_height in bounds):
            return None, f"{name}: overlapping group objects require manual migration"
        vertical = obj.get("scrollbarVertical")
        if vertical is None:
            vertical_flag = False
        elif isinstance(vertical, bool):
            vertical_flag = vertical
        elif valid_number(vertical):
            vertical_flag = vertical != 0
        elif vertical in ("hidden", "visible", "automatic"):
            vertical_flag = False
        else:
            return None, f"{name}: unrecognized scrollbar setting"
        column = copy.deepcopy(cols[0])
        column["truncateMode"] = "none"
        column["width"] = 0 if vertical_flag else obj["width"]
        columns.append(column)
        bounds.append(geometry)
        extras = sorted(set(obj) - BASE_KEYS)
        if extras:
            discarded[name] = extras
    names = [name for column in columns for name in nested_names(column)]
    if any(not isinstance(column.get("name"), str) or not column["name"] for column in columns):
        return None, "a column has no name"
    if len(names) != len(set(names)):
        return None, "duplicate column, header or footer names"
    order = page.get("entryOrder")
    if order is not None:
        if not isinstance(order, list) or not all(isinstance(x, str) for x in order):
            return None, "invalid entry order"
        indexes = [index for index, name in enumerate(order) if name in members]
        if indexes and (len(indexes) != len(members) or {order[i] for i in indexes} != set(members) or indexes != list(range(indexes[0], indexes[0] + len(indexes)))):
            return None, "partial, duplicate or noncontiguous entry order"
    top = min(x[0] for x in bounds)
    left = min(x[1] for x in bounds)
    right = max(x[1] + x[2] for x in bounds)
    bottom = max(x[0] + x[3] for x in bounds)
    replacement = {
        "type": "listbox", "top": top, "left": left, "width": right - left,
        "height": bottom - top, "selectionMode": "single", "showHeaders": False,
        "resizingMode": "legacy", "horizontalLineStroke": "transparent",
        "scrollbarHorizontal": "hidden", "columns": columns,
    }
    return {"page": page_index, "members": members, "replacement": replacement, "discardedProperties": discarded}, None


def scan(root, log):
    candidates, skipped, forms = [], [], []
    for subtree in ("Forms", "TableForms"):
        directory = root / subtree
        if not directory.exists():
            continue
        for path in sorted(directory.rglob("*.4DForm")):
            relative = path.relative_to(root)
            if path.is_symlink() or any(parent.is_symlink() for parent in path.parents if parent != root and root in parent.parents):
                skipped.append({"file": relative.as_posix(), "reason": "symbolic link"})
                continue
            raw = path.read_bytes()
            form = json.loads(raw.decode("utf-8-sig"))
            if not isinstance(form, dict):
                raise ValueError(f"{relative}: form must be a JSON object")
            forms.append({"file": relative.as_posix(), "form": path.parent.name})
            editor = form.get("editor")
            if editor is None:
                continue
            if not isinstance(editor, dict):
                skipped.append({"file": relative.as_posix(), "reason": "invalid editor"})
                continue
            groups = editor.get("groups")
            if groups is None:
                continue
            if not isinstance(groups, dict):
                skipped.append({"file": relative.as_posix(), "reason": "invalid editor groups"})
                continue
            for group, members in groups.items():
                result, reason = candidate_for_group(form, group, members)
                if reason:
                    skipped.append({"file": relative.as_posix(), "group": group, "reason": reason})
                else:
                    candidates.append({
                        "file": relative.as_posix(), "group": group,
                        "fileSha256": hashlib.sha256(raw).hexdigest(),
                        **result, "approved": False,
                    })
    diagnostics = []
    if log is not None:
        data = json.loads(log.read_text(encoding="utf-8-sig"))
        if not isinstance(data, dict) or not isinstance(data.get("messages"), list):
            raise ValueError("conversion log must contain a messages array")
        for message in data["messages"]:
            if not isinstance(message, dict) or "scrollable area" not in str(message.get("message", "")).casefold():
                continue
            matches = [
                {"file": item["file"], "group": item["group"]}
                for item in candidates
                if Path(item["file"]).parent.name == message.get("form") and message.get("object") in item["members"]
            ]
            diagnostics.append({"diagnostic": message, "candidates": matches, "status": "candidate" if len(matches) == 1 else ("no supported group" if not matches else "ambiguous")})
    return {
        "version": 1, "root": str(root), "log": str(log) if log else None,
        "reviewWarning": "Merging replaces list-box objects and can change behavior; verify bindings, references, styling and multi-window interaction.",
        "formsScanned": forms, "candidates": candidates, "skipped": skipped, "diagnostics": diagnostics,
    }


def apply(root, reviewed):
    if not isinstance(reviewed, dict) or reviewed.get("version") != 1 or reviewed.get("root") != str(root):
        raise ValueError("plan version or root does not match")
    if not isinstance(reviewed.get("candidates"), list):
        raise ValueError("plan must contain a candidate list")
    current = scan(root, None)
    expected = {(item["file"], item["group"]): item for item in current["candidates"]}
    selected = {}
    for item in reviewed["candidates"]:
        if not isinstance(item, dict) or not isinstance(item.get("approved"), bool):
            raise ValueError("every candidate must have a boolean approved field")
        if not item["approved"]:
            continue
        key = (item.get("file"), item.get("group"))
        actual = expected.get(key)
        if actual is None or any(item.get(k) != v for k, v in actual.items() if k != "approved"):
            raise ValueError(f"approved candidate is stale or modified: {key}")
        if key in selected:
            raise ValueError(f"duplicate approved candidate: {key}")
        selected[key] = actual
    by_file = {}
    for item in selected.values():
        by_file.setdefault(item["file"], []).append(item)
    changes = {}
    for relative, entries in by_file.items():
        path = root / relative
        raw = path.read_bytes()
        if hashlib.sha256(raw).hexdigest() != entries[0]["fileSha256"]:
            raise ValueError(f"file changed since planning: {relative}")
        form = json.loads(raw.decode("utf-8-sig"))
        for entry in entries:
            page = form["pages"][entry["page"]]
            for name in entry["members"]:
                del page["objects"][name]
            page["objects"][entry["group"]] = entry["replacement"]
            if isinstance(page.get("entryOrder"), list):
                order = page["entryOrder"]
                indexes = [i for i, name in enumerate(order) if name in entry["members"]]
                if indexes:
                    order[indexes[0]:indexes[-1] + 1] = [entry["group"]]
            del form["editor"]["groups"][entry["group"]]
        newline = "\r\n" if b"\r\n" in raw else "\n"
        text = (json.dumps(form, indent="\t", ensure_ascii=False) + "\n").replace("\n", newline)
        changes[path] = (b"\xef\xbb\xbf" if raw.startswith(b"\xef\xbb\xbf") else b"") + text.encode("utf-8")
    staged = []
    try:
        for path, content in changes.items():
            fd, name = tempfile.mkstemp(prefix=".scrollable-area-", dir=path.parent)
            staged.append((path, Path(name)))
            with os.fdopen(fd, "wb") as stream:
                stream.write(content)
            os.chmod(name, path.stat().st_mode & 0o777)
        for path, temporary in staged:
            os.replace(temporary, path)
    finally:
        for _, temporary in staged:
            if temporary.exists():
                temporary.unlink()
    return {"applied": len(selected), "files": len(changes), "unapproved": len(reviewed["candidates"]) - len(selected)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", required=True, type=Path, help="copied project Sources directory")
    parser.add_argument("--log", type=Path, help="optional original conversion JSON log")
    parser.add_argument("--apply-reviewed", type=Path)
    parser.add_argument("--confirm-isolated-copy", action="store_true")
    args = parser.parse_args()
    if args.root.is_symlink():
        parser.error("--root must not be a symbolic link")
    root = args.root.resolve()
    if not root.is_dir():
        parser.error("--root must be an existing directory")
    if args.apply_reviewed and not args.confirm_isolated_copy:
        parser.error("applying requires --confirm-isolated-copy")
    if args.apply_reviewed and args.log:
        parser.error("--log is for planning, not applying")
    try:
        result = apply(root, json.loads(args.apply_reviewed.read_text(encoding="utf-8"))) if args.apply_reviewed else scan(root, args.log.resolve() if args.log else None)
    except (OSError, UnicodeError, ValueError, KeyError, TypeError, json.JSONDecodeError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1
    print(json.dumps(result, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
