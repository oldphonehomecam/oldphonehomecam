#!/usr/bin/env bash
# Docs: Markdown, links between files, spelling everywhere.
source "$(dirname "$0")/lib.sh"
files '*.md' | on markdownlint-cli2 --config "$CONFIG/.markdownlint-cli2.jsonc" >/dev/null
files '*.md' | on lychee --offline --no-progress --quiet --include-fragments=anchor-only
files | on typos --config "$CONFIG/typos.toml" --force-exclude
