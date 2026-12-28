"""One set of Rust lints: cargo can't share them between workspaces, so the copies must be equal."""

import sys
import tomllib
from pathlib import Path

from common import HERE, files, rel

SOURCE = HERE.parent.parent / "Cargo.toml"
EXTRA = tomllib.loads((HERE / "lints.toml").read_text())


def lints(path: Path) -> dict | None:
    """Return a manifest's own lints without its allowed extras, if it has any."""
    manifest = tomllib.loads(path.read_text())
    own = manifest.get("workspace", {}).get("lints") or manifest.get("lints", {})
    if not own or own.get("workspace"):
        return None
    extra = EXTRA.get(rel(path), {})
    own["clippy"] = {name: level for name, level in own["clippy"].items() if extra.get(name) != level}
    return own


def main() -> None:
    """Compare each manifest with the main one."""
    wanted = tomllib.loads(SOURCE.read_text())["workspace"]["lints"]
    wrong = [rel(path) for path in files("Cargo.toml") if path != SOURCE and lints(path) not in (None, wanted)]
    unlinted = [
        rel(p)
        for p in files("Cargo.toml")
        if "package" in tomllib.loads(p.read_text()) and "lints" not in tomllib.loads(p.read_text())
    ]
    for name in wrong:
        print(f"lints: {name}: its lints differ from {SOURCE}")
    for name in unlinted:
        print(f"lints: {name}: no [lints] (workspace = true)")
    if wrong or unlinted:
        sys.exit(1)


if __name__ == "__main__":
    main()
