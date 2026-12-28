"""A text's gaps ({name}) are filled by name while the page runs: each `fill` must know them all."""

import re
import sys

from common import ROOT, files, rel

TEXT = re.compile(r'^\s+(\w+): "((?:\\.|[^"\\])*)"', re.MULTILINE)
CALL = re.compile(r"\bfill\(\s*&?w\(\)\s*\.(\w+)\s*\.(\w+),\s*&\[")
KEY = re.compile(r'\(\s*"(\w+)"\s*,')


def filled(source: str, start: int) -> set[str]:
    """Return the names in the list that opens right before `start`."""
    depth, at = 1, start
    while depth:
        depth += {"[": 1, "]": -1}.get(source[at], 0)
        at += 1
    return set(KEY.findall(source[start:at]))


def main() -> None:
    """Compare every call with the English text; the compiler sees that all languages have it."""
    gaps: dict[tuple[str, str], set[str]] = {}
    for path in files("en.rs"):
        gaps |= {
            (path.parent.name, name): set(re.findall(r"\{(\w+)\}", text))
            for name, text in TEXT.findall(path.read_text())
        }
    wrong = []
    for path in files(".rs"):
        source = path.read_text()
        for call in CALL.finditer(source):
            names = filled(source, call.end())
            if names != gaps.get(call.groups(), names):
                has = sorted(gaps[call.groups()])
                wrong.append(f"texts: {rel(path)}: {call[1]}.{call[2]} has {has}, filled {sorted(names)}")
    print(*wrong, sep="\n", end="\n" if wrong else "")
    if wrong:
        sys.exit(1)


if __name__ == "__main__" and (ROOT / "web/src").is_dir():
    main()
