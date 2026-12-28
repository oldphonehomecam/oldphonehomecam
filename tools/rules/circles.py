"""Folders of one layer never use each other in a circle: one of them would hold what both need."""

import re
from collections import defaultdict
from pathlib import Path

from common import ROOT, files, judge, rel
from layers import NAMES, START, code

# <program>/src/<layer>/<folder>/..., or the Android app's app/homecam/<layer>/<folder>/...
PLACE = re.compile(rf"^(.*?(?:src|app/homecam))/({NAMES})/(\w+)/")
RUST = re.compile(rf"\bcrate::({NAMES})::(\w+|\{{)")
KOTLIN = re.compile(rf"^import app\.homecam\.({NAMES})\.(\w+)\.", re.MULTILINE)

Uses = dict[str, dict[str, list[str]]]


def group_end(text: str, start: int) -> int:
    """Return where the `{...}` group opened just before `start` closes."""
    depth = 0
    for i, ch in enumerate(text[start:], start):
        depth += {"{": 1, "}": -1}.get(ch, 0)
        if depth < 0:
            return i
    return len(text)


def used(path: Path) -> list[tuple[str, str]]:
    """Return the (layer, folder) pairs a file names, the folders of `crate::layer::{a, b::c}` too."""
    text = code(path)
    if path.suffix == ".kt":
        return KOTLIN.findall(text)
    found = []
    for m in RUST.finditer(text):
        if m[2] != "{":
            found.append((m[1], m[2]))
            continue
        top = re.sub(r"\{[^{}]*\}", "", text[m.end() : group_end(text, m.end())])
        found += [(m[1], name) for name in re.findall(r"(?:^|,)\s*(\w+)", top)]
    return found


def uses() -> dict[tuple[str, str], Uses]:
    """Return, for each program's layer: folder -> the folders of that layer it uses -> by which files."""
    graphs: dict[tuple[str, str], Uses] = defaultdict(lambda: defaultdict(lambda: defaultdict(list)))
    for path in files(".rs", ".kt"):
        name = rel(path)
        place = PLACE.search(name)
        if not place or START.search(name):
            continue
        program, layer, folder = place.groups()
        for used_layer, other in used(path):
            if used_layer == layer and other != folder and (ROOT / program / layer / other).is_dir():
                graphs[program, layer][folder][other].append(name)
    return graphs


def circles(graph: Uses) -> list[set[str]]:
    """Return the groups of folders that reach each other (Tarjan's strongly connected components)."""
    index: dict[str, int] = {}
    low: dict[str, int] = {}
    stack: list[str] = []
    found: list[set[str]] = []

    def visit(v: str) -> None:
        index[v] = low[v] = len(index)
        stack.append(v)
        for w in graph.get(v, {}):
            if w not in index:
                visit(w)
                low[v] = min(low[v], low[w])
            elif w in stack:
                low[v] = min(low[v], index[w])
        if low[v] == index[v]:
            group = set()
            while not group or v not in group:
                group.add(stack.pop())
            if len(group) > 1:
                found.append(group)

    for v in graph:
        if v not in index:
            visit(v)
    return found


def main() -> None:
    """Judge every program's layers: each file that closes a circle is named."""
    wrong: dict[str, list[str]] = defaultdict(list)
    for (_, layer), graph in uses().items():
        for group in circles(graph):
            for folder in sorted(group):
                for other in sorted(set(graph[folder]) & group):
                    for name in graph[folder][other]:
                        wrong[name].append(f"{layer}/{folder} uses {other}, in a circle of {', '.join(sorted(group))}")
    judge("circles", {name: len(lines) for name, lines in wrong.items()}, "uses in a circle", wrong)


if __name__ == "__main__":
    main()
