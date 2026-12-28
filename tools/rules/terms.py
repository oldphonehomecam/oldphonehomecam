"""One word for one thing: refuses the words docs/dictionary.toml replaces, in names, text and docs."""

import re
import tomllib

from common import HERE, files, judge, rel

RULE = tomllib.loads((HERE.parent.parent / "docs/dictionary.toml").read_text())
# a name's words: siteId, SITE_ID and site-id all hold "site"
WORDS = re.compile(r"[A-Z]+(?![a-z])|[A-Z]?[a-z]+")
SKIP = [re.compile(path) for path in RULE["skip"]]
FINE = [re.compile(phrase) for phrase in RULE["fine"]]
ENDINGS = (
    ".rs",
    ".kt",
    ".kts",
    ".css",
    ".sql",
    ".sh",
    ".py",
    ".toml",
    ".xml",
    ".html",
    ".md",
    ".mjs",
    ".js",
    ".service",
    ".timer",
    ".env",
    ".nsi",
    "Dockerfile",
    ".webmanifest",
    ".yml",
)
BANNED = {word: term["use"] for term in RULE["term"] for word in term["not"]}


def own_words(line: str) -> list[str]:
    """Return the line's words without the phrases that are fine."""
    for phrase in FINE:
        line = phrase.sub(" ", line)
    return WORDS.findall(line)


def main() -> None:
    """Judge every file."""
    found, details = {}, {}
    for path in files():
        name = rel(path)
        if any(s.search(name) for s in SKIP) or not (name.endswith(ENDINGS) or not path.suffix):
            continue
        try:
            text = path.read_text()
        except UnicodeDecodeError:
            continue
        lines = []
        for number, line in enumerate(text.splitlines(), 1):
            hits = [w for w in own_words(line) if w.lower() in BANNED]
            lines += [f"{number}: “{w}”: say “{BANNED[w.lower()]}”" for w in hits]
        if lines:
            found[name], details[name] = len(lines), lines
    judge("terms", found, "words the dictionary replaces", details)


if __name__ == "__main__":
    main()
