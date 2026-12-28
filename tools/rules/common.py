"""What the rules share: the repo's files, and lists of today's offenders that may only shrink."""

import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(os.environ.get("ROOT", ".")).resolve()
HERE = Path(__file__).resolve().parent
# each repo keeps its own lists, next to its own check.sh
LISTS = ROOT / "tools/allow"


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


def allowed(rule: str) -> dict[str, int]:
    """Return what this rule still lets through: file to count."""
    path = LISTS / f"{rule}.txt"
    if not path.exists():
        return {}
    lines = (line.rsplit(" ", 1) for line in path.read_text().splitlines() if line and not line.startswith("#"))
    return {name: int(count) for name, count in lines}


def judge(rule: str, found: dict[str, int], what: str, details: dict[str, list[str]] | None = None) -> None:
    """Exit with an error when a file is worse than its list says; `--shrink` writes better counts."""
    before = allowed(rule)
    worse = {name: count for name, count in found.items() if count > before.get(name, 0)}
    better = [name for name, count in before.items() if found.get(name, 0) < count]
    if "--shrink" in sys.argv:
        keep = {
            name: min(count, before.get(name, count))
            for name, count in found.items()
            if name in before or "--start" in sys.argv
        }
        path = LISTS / f"{rule}.txt"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("".join(f"{name} {count}\n" for name, count in sorted(keep.items()))) if keep else path.unlink(
            missing_ok=True
        )
        return
    for name, count in sorted(worse.items()):
        print(f"{rule}: {name}: {count} {what}, allowed {before.get(name, 0)}")
        for line in (details or {}).get(name, [])[:20]:
            print(f"    {line}")
    if better:
        print(f"{rule}: better than the list says, run tools/rules/{rule}.py --shrink: {', '.join(sorted(better)[:5])}")
    if worse or better:
        sys.exit(1)
