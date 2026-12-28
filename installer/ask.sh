# Asking the person, and small words the other parts use.
# shellcheck shell=bash disable=SC2034,SC2154 # install.sh and its other parts set and read these too

step() { printf '\n== %s\n' "$*"; }
ask() { # ask <question> <default>: the answer, or the default
  local a
  read -rp "$1 [$2]: " a || true
  printf '%s' "${a:-$2}"
}
have() { command -v "$1" >/dev/null; }
ask_password() { # into $pw: typed twice, hidden
  echo "The owner password approves new cameras and changes settings. Keep it somewhere safe."
  while :; do
    read -rsp "Choose the owner password (10 characters or more): " pw || exit 1
    echo
    if ((${#pw} < 10)); then
      echo "Too short."; continue
    fi
    read -rsp "Type it again: " pw2 || exit 1
    echo
    [[ $pw == "$pw2" ]] && break
    echo "They differ; again."
  done
  unset pw2
}
