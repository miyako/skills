#!/usr/bin/env python3
"""Find duplicate UUID definitions in a 4D catalog without loading its DTD."""
import argparse
import sys
from pathlib import Path
from xml.parsers import expat


DEFINITIONS = {"base", "table", "field", "index", "relation"}


def find_duplicates(path):
    parser = expat.ParserCreate()
    parser.SetParamEntityParsing(expat.XML_PARAM_ENTITY_PARSING_NEVER)
    definitions = {}

    def reject_internal_subset(_name, _system_id, _public_id, has_internal_subset):
        if has_internal_subset:
            raise ValueError("internal DTD subsets are not supported")

    def start(name, attributes):
        if name in DEFINITIONS and "uuid" in attributes:
            uuid = attributes["uuid"]
            definitions.setdefault(uuid.casefold(), []).append(
                (uuid, name, parser.CurrentLineNumber, parser.CurrentColumnNumber + 1))

    parser.StartDoctypeDeclHandler = reject_internal_subset
    parser.StartElementHandler = start
    parser.ExternalEntityRefHandler = lambda *_args: 0
    with path.open("rb") as source:
        parser.ParseFile(source)
    return {key: values for key, values in definitions.items() if len(values) > 1}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("catalog", type=Path)
    args = parser.parse_args()
    try:
        duplicates = find_duplicates(args.catalog)
    except (OSError, ValueError, expat.ExpatError) as error:
        print(f"Cannot check catalog UUIDs: {error}", file=sys.stderr)
        return 2
    if not duplicates:
        print("No duplicate UUID definitions found.")
        return 0
    for entries in sorted(duplicates.values(), key=lambda values: values[0][0].casefold()):
        print(f"Duplicate UUID {entries[0][0]}:")
        for _uuid, name, line, column in entries:
            print(f"  {args.catalog}:{line}:{column}: <{name}>")
    return 1


if __name__ == "__main__":
    sys.exit(main())
