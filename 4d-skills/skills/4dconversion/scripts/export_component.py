#!/usr/bin/env python3
"""Run a temporary shared exporter component against an isolated 4DB copy."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import uuid


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--full-4d", required=True, type=Path)
    parser.add_argument("--working-structure", required=True, type=Path)
    parser.add_argument("--copied-data", required=True, type=Path)
    parser.add_argument("--destination", required=True, type=Path)
    parser.add_argument("--result", required=True, type=Path)
    parser.add_argument("--timeout", type=int, default=180)
    parser.add_argument("--confirm-isolated-copy", action="store_true", required=True)
    args = parser.parse_args()

    if args.destination.is_symlink() or args.result.is_symlink():
        parser.error("destination and result must not be symbolic links")
    binary = args.full_4d.resolve()
    structure = args.working_structure.resolve()
    data = args.copied_data.resolve()
    destination = args.destination.resolve()
    result = args.result.resolve()
    package = structure.parent
    components = package / "Components"
    component = components / "ConversionExport.4dbase"

    if not binary.is_file() or not os.access(binary, os.X_OK):
        parser.error("--full-4d must name an executable full 4D binary")
    if not structure.is_file() or structure.suffix.lower() != ".4db":
        parser.error("--working-structure must name a binary .4DB file")
    if package.suffix.lower() != ".4dbase":
        parser.error("the working structure must be inside a .4dbase package")
    if not data.is_file() or data.suffix.lower() != ".4dd" or not data.is_relative_to(package):
        parser.error("--copied-data must name a .4DD inside the working package")
    if args.timeout <= 0:
        parser.error("--timeout must be positive")
    if destination == result or destination.is_relative_to(result) or result.is_relative_to(destination):
        parser.error("destination and result must be separate paths")
    for path in (destination, result):
        if path.is_relative_to(package) or package.is_relative_to(path):
            parser.error("destination and result must be outside the working package")
        if path.exists() or path.is_symlink() or not path.parent.is_dir():
            parser.error(f"path must not exist and its parent must exist: {path}")
        if any(c in str(path) for c in '"\\\r\n'):
            parser.error(f"path contains unsupported characters: {path}")
    if component.exists() or component.is_symlink():
        parser.error(f"temporary component already exists; preserve or inspect it: {component}")
    if components.is_symlink():
        parser.error(f"component directory must not be a symlink: {components}")

    components.mkdir(exist_ok=True)
    component.mkdir()
    methods = component / "Project" / "Sources" / "Methods"
    methods.mkdir(parents=True)
    project = component / "Project"
    derived = project / "DerivedData"
    derived.mkdir()
    (project / "ConversionExport.4DProject").write_text('{"compatibilityVersion":2100}\n')
    (project / "4DProject").write_text('{"compatibilityVersion":2100}\n')
    (project / "Sources" / "settings.4DSettings").write_text(
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<preferences stamp="4"><com.4d><general/></com.4d></preferences>\n'
    )
    (project / "Sources" / "catalog.4DCatalog").write_text(
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<!DOCTYPE base SYSTEM "http://www.4d.com/dtd/2007/base.dtd" >\n'
        f'<base name="ConversionExport" uuid="{uuid.uuid4().hex.upper()}" collation_locale="en">'
        '<schema name="DEFAULT_SCHEMA"/></base>\n'
    )
    (project / "Sources" / "folders.json").write_text(
        json.dumps({"folders": [], "root": {"method": ["ConversionExport"]}}) + "\n"
    )
    (derived / "methodAttributes.json").write_text(
        json.dumps({"methods": {"ConversionExport": {
            "timeStamp": "2026-01-01T00:00:00Z", "attributes": {"shared": True}
        }}}, indent=2) + "\n"
    )
    (methods / "ConversionExport.4dm").write_text(
        '//%attributes = {"shared":true}\n'
        'var $options; $result : Object\n'
        'var $destination : Text\n'
        f'$destination:=Convert path POSIX to system({json.dumps(str(destination), ensure_ascii=False)})\n'
        '$options:=New object("makeProject"; True; "withLog"; "always")\n'
        '$result:=Export structure file($destination; $options)\n'
        f'File({json.dumps(str(result), ensure_ascii=False)}; fk posix path).setText(JSON Stringify($result))\n'
        'QUIT 4D\n'
    )

    command = [
        str(binary), "--headless", f"--project={structure}", f"--data={data}",
        "--skip-onstartup", "--opening-mode=interpreted", "--startup-method=ConversionExport",
    ]
    record = {"command": command, "component": str(component), "resultPath": str(result)}
    try:
        run = subprocess.run(
            command, capture_output=True, text=True, encoding="utf-8",
            errors="replace", timeout=args.timeout
        )
        record.update(exitCode=run.returncode, stdout=run.stdout, stderr=run.stderr)
    except subprocess.TimeoutExpired as exc:
        record.update(timeoutSeconds=args.timeout, stdout=exc.stdout or b"", stderr=exc.stderr or b"")
        for field in ("stdout", "stderr"):
            if isinstance(record[field], bytes):
                record[field] = record[field].decode("utf-8", errors="replace")
        print(json.dumps(record, indent=2, ensure_ascii=False))
        return 1
    if result.is_file():
        try:
            record["exportResult"] = json.loads(result.read_text(encoding="utf-8-sig"))
        except (OSError, UnicodeError, json.JSONDecodeError) as exc:
            record["resultError"] = str(exc)
    else:
        record["resultError"] = "export method did not write a result"
    record["projects"] = [str(p) for p in destination.rglob("*.4DProject")] if destination.is_dir() else []
    print(json.dumps(record, indent=2, ensure_ascii=False))
    exported = record.get("exportResult")
    return 0 if run.returncode == 0 and isinstance(exported, dict) and exported.get("success") is True and record["projects"] else 1


if __name__ == "__main__":
    sys.exit(main())
