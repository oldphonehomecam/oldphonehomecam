"""Who may use whom: a lower layer never knows a higher one, and what decides touches nothing outside."""

import re
import tomllib
from pathlib import Path

from common import HERE, files, judge, rel

RULE = tomllib.loads((HERE / "layers.toml").read_text())
LAYERS = RULE["layers"]
NAMES = "|".join(LAYERS)
PLACE = re.compile(rf"(?:^|/)(?:src|homecam)/({NAMES})(?:/|\.rs$)")
RUST = re.compile(rf"\bcrate::(?:\{{[^}}]*?\b)?({NAMES})\b")
KOTLIN = re.compile(rf"^import app\.homecam\.({NAMES})\b", re.MULTILINE)
PURE = [re.compile(word, re.MULTILINE) for word in RULE["pure"]["words"]]
BROWSER_FILES = re.compile(RULE["browser"]["files"])
BROWSER = [re.compile(word) for word in RULE["browser"]["words"]]
# what only starts things, the tests, and the Android app's door to the Rust core: the core's functions
# carry its full name (Java_app_homecam_Native_...), so it can't move into a layer's package
START = re.compile(r"(^|/)(main|lib|build)\.rs$|/bin/|/tests?/|_tests?\.rs$|/examples/|/app/homecam/Native\.kt$")


def code(path: Path) -> str:
    """Return the file without its line comments."""
    return re.sub(r"^\s*//.*$", "", path.read_text(), flags=re.MULTILINE)


def of_file(path: Path) -> list[str]:
    """Return what is wrong in one source file."""
    name = rel(path)
    place = PLACE.search(name)
    if START.search(name):
        return []
    if not place:
        return ["is in no layer's folder"]
    layer, text = place[1], code(path)
    used = {m[1] for m in (KOTLIN if path.suffix == ".kt" else RUST).finditer(text)}
    wrong = [f"{layer} uses {other}" for other in sorted(used - {layer, *LAYERS[layer]})]
    if layer in RULE["pure"]["layers"]:
        wrong += [f"{layer} touches the outside: {m[0]}" for word in PURE for m in word.finditer(text)]
    if BROWSER_FILES.search(name):
        wrong += [f"{layer} uses the browser: {m[0]}" for word in BROWSER for m in word.finditer(text)]
    return wrong


def of_crate(path: Path) -> list[str]:
    """Return the crates this one may not use."""
    manifest = tomllib.loads(path.read_text())
    may = RULE["crates"].get(manifest.get("package", {}).get("name"))
    if may is None:
        return []
    return [
        f"the crate uses {name}"
        for name in manifest.get("dependencies", {})
        if name in RULE["crates"] and name not in may
    ]


def main() -> None:
    """Judge every source file and crate."""
    wrong = {rel(p): of_file(p) for p in files(".rs", ".kt")} | {rel(p): of_crate(p) for p in files("Cargo.toml")}
    wrong = {name: lines for name, lines in wrong.items() if lines}
    judge("layers", {name: len(lines) for name, lines in wrong.items()}, "wrong uses", wrong)


if __name__ == "__main__":
    main()
