# Links this home computer to a cloud account by showing a short code (./install.sh link).
# shellcheck shell=bash disable=SC2034,SC2154 # install.sh and its other parts set and read these too

link_home() {
  [[ -f $ENV_FILE ]] || {
    echo "Set up the home first: $0"; exit 1
  }
  local args=(--write "$CONF/cloud.env")
  if [[ -n ${CLOUD_URL:-} ]]; then
    args+=(--server "$CLOUD_URL")
  fi
  "$ROOT/bin/homecamd" computer link "${args[@]}"
  ((service)) && systemctl --user try-restart homecam-computer.service 2>/dev/null || true
}
