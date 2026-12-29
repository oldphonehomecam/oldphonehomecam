"""At most 100 lines of code a file. Blank lines and comments don't count."""

import datetime as dt
import re
import sys
import tomllib
from pathlib import Path

from common import HERE, files, judge, rel

SLASHES = (re.compile(r"^\s*//"), re.compile(r"/\*.*?\*/", re.DOTALL))
HASHES = (re.compile(r"^\s*#(?!!\[|\[)"), None)
MARKUP = (None, re.compile(r"<!--.*?-->", re.DOTALL))
DASHES = (re.compile(r"^\s*--"), None)
SEMICOLONS = (re.compile(r"^\s*[;#]"), None)
KINDS = {
    **dict.fromkeys((".rs", ".kt", ".kts", ".js", ".mjs", ".css", ".jsonc"), SLASHES),
    **dict.fromkeys(
        (".py", ".sh", ".toml", ".yml", ".yaml", ".service", ".timer", ".env", ".cfg", ".Dockerfile"), HASHES
    ),
    **dict.fromkeys((".xml", ".html", ".svg"), MARKUP),
    **dict.fromkeys((".json", ".webmanifest"), (None, None)),
    ".sql": DASHES,
    ".nsi": SEMICOLONS,
}


def kind(path: Path) -> tuple | None:
    """Return how this file writes comments; None when the rule isn't for it."""
    if path.suffix in KINDS:
        return KINDS[path.suffix]
    if path.name.endswith("Dockerfile"):
        return HASHES
    if not path.suffix and path.read_bytes()[:2] == b"#!":
        return HASHES
    return None


def code_lines(path: Path, line_comment: re.Pattern | None, block_comment: re.Pattern | None) -> int:
    """Count the lines that hold code."""
    text = path.read_text()
    if block_comment:
        text = block_comment.sub("", text)
    return sum(1 for line in text.splitlines() if line.strip() and not (line_comment and line_comment.match(line)))


def approved(exempt: list[dict]) -> list[dict]:
    """Return the longer files, each of which needs its reason and the day the owner approved it."""
    for e in exempt:
        if not e.get("why") or not isinstance(e.get("approved"), dt.date):
            sys.exit(f"size: {e['path']}: say its reason (why) and the day the owner approved it (approved)")
    return exempt


def main() -> None:
    """Judge every file."""
    rule = tomllib.loads((HERE / "size.toml").read_text())
    exempt = [re.compile(e["path"]) for e in rule["written"] + approved(rule.get("exempt", []))]
    found = {}
    for path in files():
        name, how = rel(path), kind(path)
        if how and not any(e.search(name) for e in exempt):
            count = code_lines(path, *how)
            if count > rule["most"]:
                found[name] = count
    judge("size", found, f"lines of code, at most {rule['most']}")


if __name__ == "__main__":
    main()
