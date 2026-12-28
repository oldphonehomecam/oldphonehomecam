#!/usr/bin/env bash
# The layout of every file: line ends, indents, and each language's own formatter.
source "$(dirname "$0")/lib.sh"
editorconfig-checker -config "$CONFIG/editorconfig-checker.json"
files '*.toml' | on taplo fmt --check --config "$CONFIG/taplo.toml" 2> >(grep -v INFO >&2)
scripts | on shfmt -d -i 2 -ci
cargo fmt --all --check
[[ ! -d web ]] || (cd web && cargo fmt --check)
files '*.py' | on ruff format --check --config "$CONFIG/ruff.toml"
files '*.css' '*.js' '*.mjs' '*.json' '*.webmanifest' | on biome format --config-path "$CONFIG/biome"
