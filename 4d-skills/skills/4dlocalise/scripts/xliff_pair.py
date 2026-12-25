#!/usr/bin/env python3
"""Generate paired XLIFF 1.2 files ({name}{LANG}.xlf) for every language from one JSON table.

strings.json:
  {
    "_languages": ["en", "ja"],
    "menu":     [["MenuItem_Quit", "Quit", "終了"], ...],
    "messages": [["Alert_Deleted", "{1} deleted", "{1} を削除しました"], ...]
  }

The first language is the source language (English, per 4dlocalise). Each key
other than "_languages" is a file name; each row is [id, text per language...].
ID-based trans-units are written directly under <body> (never inside form groups).
Fails on duplicate IDs, wrong column counts and redefinition of 4D's built-in
Common* IDs. A line break in a string is written as &#13; (CR, the 4D line
break); a literal CR would be normalised to LF by the XML parser.
"""
import argparse
import json
from pathlib import Path
import sys
from xml.sax.saxutils import escape, quoteattr


def component(value, description):
    if (not isinstance(value, str) or not value or value in {".", ".."}
            or value[-1] in " ." or any(ord(char) < 32 or char in '<>:"/\\|?*' for char in value)):
        sys.exit(f"invalid {description}: {value!r}")
    return value


def xml_text(text):
    return escape(text).replace("\r\n", "&#13;").replace("\n", "&#13;").replace("\r", "&#13;")


def check(table, langs):
    ids = {}
    for name, rows in table.items():
        component(name, "output name")
        if not isinstance(rows, list):
            sys.exit(f"{name}: expected a list of rows")
        for row in rows:
            if not isinstance(row, list) or len(row) != 1 + len(langs):
                sys.exit(f"{name}: {row!r} needs {1 + len(langs)} columns (id + {', '.join(langs)})")
            if not all(isinstance(value, str) for value in row):
                sys.exit(f"{name}: row values must be strings")
            if row[0] in ids:
                sys.exit(f"duplicate id {row[0]} in {name} and {ids[row[0]]}")
            if row[0].startswith("Common"):
                sys.exit(f"{row[0]}: never redefine 4D's built-in Common* IDs")
            ids[row[0]] = name
    return ids


def render(name, rows, langs, index):
    lang = langs[index]
    out = ['<?xml version="1.0" encoding="UTF-8"?>',
           '<xliff xmlns="urn:oasis:names:tc:xliff:document:1.2" version="1.2">',
           f'\t<file datatype="plaintext" original={quoteattr(name)} '
           f'source-language={quoteattr(langs[0])} target-language={quoteattr(lang)}>',
           '\t\t<body>']
    for row in rows:
        out += [f'\t\t\t<trans-unit id={quoteattr(row[0])} resname={quoteattr(row[0])}>',
                f'\t\t\t\t<source>{xml_text(row[1])}</source>',
                f'\t\t\t\t<target>{xml_text(row[1 + index])}</target>',
                '\t\t\t</trans-unit>']
    out += ['\t\t</body>', '\t</file>', '</xliff>', '']
    return "\n".join(out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("strings", help="JSON table (see above)")
    parser.add_argument("resources", help="Resources/ folder; <lang>.lproj/ subfolders are created")
    args = parser.parse_args()

    with open(args.strings, encoding="utf-8") as f:
        table = json.load(f)
    if not isinstance(table, dict):
        sys.exit("strings table must be a JSON object")
    langs = table.pop("_languages", ["en", "ja"])
    if not isinstance(langs, list) or not langs:
        sys.exit("_languages must be a non-empty list")
    for lang in langs:
        component(lang, "language")
    ids = check(table, langs)
    root = Path(args.resources).resolve()
    outputs = {}
    seen = set()
    for index, lang in enumerate(langs):
        code = lang.replace("-", "_")
        folder = root / f"{code}.lproj"
        if folder.is_symlink() or (folder.exists() and not folder.is_dir()):
            sys.exit(f"not a safe output directory: {folder}")
        for name, rows in table.items():
            path = folder / f"{name}{code.upper()}.xlf"
            portable_key = str(path).casefold()
            if portable_key in seen:
                sys.exit(f"duplicate output path: {path}")
            seen.add(portable_key)
            content = render(name, rows, langs, index)
            if path.is_symlink():
                sys.exit(f"refusing output symlink: {path}")
            if path.exists():
                if not path.is_file() or path.read_bytes() != content.encode("utf-8"):
                    sys.exit(f"refusing to overwrite differing output: {path}")
            else:
                outputs[path] = content
    created = []
    try:
        for path, content in outputs.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            if path.parent.is_symlink() or path.parent.resolve().parent != root:
                raise OSError(f"unsafe output directory: {path.parent}")
            with path.open("x", encoding="utf-8", newline="\n") as f:
                created.append(path)
                f.write(content)
    except OSError as exc:
        sys.exit(f"failed to create XLIFF output: {exc}; created files: "
                 + (", ".join(map(str, created)) or "none"))
    print(f"{len(ids)} ids x {len(langs)} languages -> {args.resources}")


if __name__ == "__main__":
    main()
