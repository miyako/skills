#!/usr/bin/env python3
"""Report explicit skill links; a link is not necessarily a dependency."""
import argparse
import json

from skill_inventory import inventory


def cycles(graph):
    """Return mutually reachable groups, including explicit self-links."""
    def reachable(start):
        seen, pending = set(), list(graph[start])
        while pending:
            node = pending.pop()
            if node in seen or node not in graph:
                continue
            seen.add(node)
            pending.extend(graph[node])
        return seen

    reach = {node: reachable(node) for node in graph}
    remaining = set(graph)
    groups = []
    while remaining:
        node = min(remaining)
        group = sorted(other for other in remaining
                       if other == node or (other in reach[node] and node in reach[other]))
        remaining.difference_update(group)
        if len(group) > 1 or node in graph[node]:
            groups.append(group)
    return groups


def report(data):
    graph = {s["name"]: s["skills_linked_to"] for s in data["skills"]}
    missing = {}
    for skill in data["skills"]:
        targets = set(skill["missing_explicit_skill_links"])
        targets.update(set(skill["skills_linked_to"]) - set(graph))
        if targets:
            missing[skill["name"]] = sorted(targets)
    return {
        "interpretation": "Explicit path references in Markdown; missing targets cover explicit SKILL.md paths only, and cycles are not necessarily dependency cycles.",
        "links": graph,
        "missing": missing,
        "mutually_reachable_groups": cycles(graph),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true",
                        help="exit nonzero if an explicit SKILL.md target is missing")
    args = parser.parse_args()
    result = report(inventory())
    print(json.dumps(result, indent=2, ensure_ascii=False))
    return int(args.check and bool(result["missing"]))


if __name__ == "__main__":
    raise SystemExit(main())
