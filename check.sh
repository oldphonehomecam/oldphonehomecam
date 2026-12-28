#!/usr/bin/env bash
# Every check a change passes, for every type of file:
#   ./check.sh                  all of them
#   ./check.sh fast             the quick ones (the git hook runs these before each commit)
#   ./check.sh rust shell ...   only these (the files in tools/check)
# The tools come from mise.toml (`mise install`), Rust from rust-toolchain.toml. The rules are in
# tools/config and tools/rules. CHECK_ROOT: another repo to check with the same rules.
set -euo pipefail
TOOLS="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)/tools"
ROOT="${CHECK_ROOT:-$(dirname "$TOOLS")}"
export TOOLS ROOT CONFIG="$TOOLS/config"
cd "$ROOT"
command -v mise >/dev/null || {
  echo "check: mise is missing (https://mise.jdx.dev); it installs the tools in mise.toml"
  exit 1
}
eval "$(mise env -s bash)"
# rustup's own programs, before any other Rust on this machine
unset RUSTUP_TOOLCHAIN
export PATH="$HOME/.cargo/bin:$PATH"

fast=(rules format shell docs data secrets)
all=("${fast[@]}" rust web android)
case "${1:-all}" in
  all) set -- "${all[@]}" ;;
  fast) set -- "${fast[@]}" ;;
esac
failed=()
for name in "$@"; do
  echo "== $name"
  bash "$TOOLS/check/$name.sh" || failed+=("$name")
done
if ((${#failed[@]})); then
  echo "check: failed: ${failed[*]}"
  exit 1
fi
echo "check: all good"
