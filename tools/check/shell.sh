#!/usr/bin/env bash
# Scripts, Python, containers, units.
source "$(dirname "$0")/lib.sh"
scripts | on shellcheck -x -P "$TOOLS/check"
files '*.py' | on ruff check --config "$CONFIG/ruff.toml"
files '*Dockerfile*' | on hadolint --config "$CONFIG/hadolint.yaml"
# a unit's programs are in the home's folder, not here: only the unit's own mistakes count
units=$(files '*.service' '*.timer')
if [[ -n $units ]] && command -v systemd-analyze >/dev/null; then
  # shellcheck disable=SC2086 # one word per unit
  wrong=$(systemd-analyze --user verify $units 2>&1 | grep -v 'not executable' || true)
  [[ -z $wrong ]] || {
    echo "$wrong"
    exit 1
  }
fi
