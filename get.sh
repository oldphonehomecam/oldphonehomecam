#!/bin/sh
# Universal fast installer for Old Phone Home Cam (Linux x86_64 & arm64, any distro, zero sudo):
#   curl -fsSL https://raw.githubusercontent.com/oldphonehomecam/oldphonehomecam/main/get.sh | sh
# Options (passed via `sh -s -- ...`):
#   --dir DIR         where to unpack (default ~/.local/share/oldphonehomecam)
#   --version TAG     release tag (default: latest)
#   --with-see        also install homecamd-recognition (optional AI object recognition)
#   Any other flags (--name, --store, --webcam, --join, --no-service) are forwarded to install.sh.
set -eu

REPO="${HOMECAM_REPO:-oldphonehomecam/oldphonehomecam}"
DIR="${HOMECAM_DIR:-$HOME/.local/share/oldphonehomecam}"
VERSION="${HOMECAM_VERSION:-latest}"
WITH_SEE=0
OPT_NAME=""
OPT_STORE=""
PASS=""

add_pass() {
  escaped=$(printf '%s' "$1" | sed "s/'/'\\\\''/g")
  PASS="$PASS '$escaped'"
}

while [ $# -gt 0 ]; do
  case "$1" in
    --dir)
      DIR="$2"; shift 2
      ;;
    --version)
      VERSION="$2"; shift 2
      ;;
    --with-see)
      WITH_SEE=1; shift
      ;;
    --name)
      OPT_NAME="$2"
      add_pass "$1"
      add_pass "$2"; shift 2
      ;;
    --store)
      OPT_STORE="$2"
      add_pass "$1"
      add_pass "$2"; shift 2
      ;;
    -h | --help)
      sed -n '2,9s/^# \{0,1\}//p' "$0"
      exit 0
      ;;
    *)
      add_pass "$1"
      shift
      ;;
  esac
done

[ "$(uname -s)" = "Linux" ] || {
  echo "Old Phone Home Cam's Linux installer runs on Linux only." >&2; exit 1
}
if command -v getconf >/dev/null 2>&1 && [ "$(getconf LONG_BIT)" != "64" ]; then
  echo "This system is 32-bit; Old Phone Home Cam requires a 64-bit Linux system." >&2
  exit 1
fi

case "$(uname -m)" in
  x86_64 | amd64) ARCH="x86_64" ;;
  aarch64 | arm64) ARCH="arm64" ;;
  *)
    echo "Unsupported CPU architecture: $(uname -m) (need x86_64 or aarch64)" >&2; exit 1
    ;;
esac

fetch() {
  if command -v curl >/dev/null 2>&1; then
    curl -fsSL "$1" -o "$2"
  elif command -v wget >/dev/null 2>&1; then
    wget -qO "$2" "$1"
  else
    echo "Install curl or wget first." >&2
    exit 1
  fi
}

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    echo ""
  fi
}

verify_checksum() {
  pkg="$1"
  file="$2"
  sums="$3"
  [ -f "$sums" ] || return 0
  want="$(awk -v f="$pkg" '$2 == f {print $1; exit}' "$sums")"
  got="$(sha256_file "$file")"
  if [ -n "$want" ] && [ -n "$got" ]; then
    if [ "$want" != "$got" ]; then
      echo "Checksum mismatch for $pkg (expected $want, got $got)." >&2
      exit 1
    fi
    echo "Checksum verified ($pkg)."
  else
    echo "Note: skipped checksum verification for $pkg (no matching SHA256SUMS entry or sha256 tool)."
  fi
}

if [ -n "${HOMECAM_RELEASE_URL:-}" ]; then
  BASE="$HOMECAM_RELEASE_URL"
elif [ "$VERSION" = "latest" ]; then
  BASE="https://github.com/$REPO/releases/latest/download"
else
  BASE="https://github.com/$REPO/releases/download/$VERSION"
fi

PKG="oldphonehomecam-linux-$ARCH.tar.gz"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "== Downloading $PKG ($VERSION)"
fetch "$BASE/$PKG" "$TMP/$PKG"
fetch "$BASE/SHA256SUMS" "$TMP/SHA256SUMS" 2>/dev/null || true
verify_checksum "$PKG" "$TMP/$PKG" "$TMP/SHA256SUMS"

mkdir -p "$DIR"
tar -xzf "$TMP/$PKG" --strip-components=1 -C "$DIR"

if [ "$WITH_SEE" -eq 1 ]; then
  SEE_PKG="oldphonehomecam-see-linux-$ARCH.tar.gz"
  echo "== Downloading optional $SEE_PKG"
  fetch "$BASE/$SEE_PKG" "$TMP/$SEE_PKG"
  verify_checksum "$SEE_PKG" "$TMP/$SEE_PKG" "$TMP/SHA256SUMS"
  tar -xzf "$TMP/$SEE_PKG" --strip-components=1 -C "$DIR"
fi

# Run install.sh (use bash if present, else direct POSIX fallback for Alpine/minimal hosts)
if command -v bash >/dev/null 2>&1; then
  eval "set -- $PASS"
  exec bash "$DIR/install.sh" "$@"
fi

# Minimal POSIX fallback (e.g. Alpine without bash)
# releases up to 0.1 call the home computer "agent", and its settings SITE and AGENT_HTTP(S)
if grep -q AGENT_HTTP "$DIR/install.sh" 2>/dev/null; then
  role=agent home_key=SITE http_key=AGENT_HTTP https_key=AGENT_HTTPS
else
  role=computer home_key=HOME_ID http_key=HTTP_ADDR https_key=HTTPS_ADDR
fi
CONF="${XDG_CONFIG_HOME:-$HOME/.config}/homecam"
mkdir -p "$CONF"
chmod 700 "$CONF"
if [ ! -f "$CONF/homecam.env" ]; then
  HOME_ID="home-$(od -An -N4 -tx1 /dev/urandom | tr -d ' \n')"
  STORE="${OPT_STORE:-${STORE_DIR:-$HOME/Videos/homecam}}"
  HTTP="${HTTP_ADDR:-${AGENT_HTTP:-0.0.0.0:8766}}"
  HTTPS="${HTTPS_ADDR:-${AGENT_HTTPS:-0.0.0.0:8767}}"
  NAMES="${NAMES_SERVER-https://api.oldphonehomecam.com}"
  cat >"$CONF/homecam.env" <<EOF
STORE_DIR="$STORE"
$home_key=$HOME_ID
$http_key=$HTTP
$https_key=$HTTPS
NAMES_SERVER=$NAMES
EOF
  if [ -n "$OPT_NAME" ]; then
    STORE_DIR="$STORE" "$DIR/target/release/homecamd" "$role" name "$OPT_NAME"
  fi
fi
echo "Installed to $DIR (POSIX mode, no bash/systemd)."
echo "Start the home computer with:"
echo "  set -a; . $CONF/homecam.env; set +a; $DIR/target/release/homecamd $role"
