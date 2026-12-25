#!/usr/bin/env python3
"""Report explicit skill links; a link is not necessarily a dependency."""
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
    return {
        "interpretation": "Explicit path references in Markdown; cycles are not necessarily dependency cycles.",
        "links": graph,
        "missing": {name: sorted(set(targets) - set(graph))
                    for name, targets in graph.items() if set(targets) - set(graph)},
        "mutually_reachable_groups": cycles(graph),
    }


if __name__ == "__main__":
    print(json.dumps(report(inventory()), indent=2, ensure_ascii=False))
