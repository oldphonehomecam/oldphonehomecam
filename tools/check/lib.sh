# What the checks share.
# shellcheck shell=bash disable=SC2119,SC2120 # `files` alone means all of them
set -euo pipefail

# files <pattern>...: the repo's files that match (new ones too), without the deleted ones
files() {
  git ls-files -co --exclude-standard -- "$@" | while IFS= read -r f; do
    [[ ! -f $f ]] || printf '%s\n' "$f"
  done
}

# scripts: the bash scripts, also the ones without an extension
scripts() {
  files | while IFS= read -r f; do
    [[ $f == */gradlew ]] || ! head -n1 "$f" 2>/dev/null | tr -d '\0' | grep -E '^#!.*sh$|shellcheck shell=' >/dev/null || printf '%s\n' "$f"
  done
}

# on <command>... < list: the command on the listed files, or nothing when there are none
on() {
  local list
  mapfile -t list
  ((! ${#list[@]})) || "$@" "${list[@]}"
}
