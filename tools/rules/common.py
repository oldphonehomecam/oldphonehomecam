"""What the rules share: the repo's files, and how a rule says what breaks it."""

import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(os.environ.get("ROOT", ".")).resolve()
HERE = Path(__file__).resolve().parent


def files(*suffixes: str) -> list[Path]:
    """Return the repo's files with these endings (all without any), deleted ones left out."""
    out = subprocess.run(
        ["git", "ls-files", "-co", "--exclude-standard"], cwd=ROOT, capture_output=True, text=True, check=True
    )
    paths = (ROOT / line for line in out.stdout.splitlines())
    return sorted(p for p in paths if p.is_file() and (not suffixes or p.name.endswith(suffixes)))


def rel(path: Path) -> str:
    """Return the path as people write it: from the repo's root."""
    return path.relative_to(ROOT).as_posix()


def judge(rule: str, found: dict[str, int], what: str, details: dict[str, list[str]] | None = None) -> None:
    """Exit with an error when a file breaks the rule, saying where."""
    for name, count in sorted(found.items()):
        print(f"{rule}: {name}: {count} {what}")
        for line in (details or {}).get(name, [])[:20]:
            print(f"    {line}")
    if found:
        sys.exit(1)
