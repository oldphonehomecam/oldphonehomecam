# Home names.
# shellcheck shell=bash disable=SC2034,SC2154 # install.sh and its other parts set and read these too

add_names() {
  names=https://api.oldphonehomecam.com
  if ((update)) && [[ -f $ENV_FILE ]] && ! grep -q '^NAMES_SERVER=' "$ENV_FILE"; then
    printf '%s\n' "# a name and a real certificate for the HTTPS page, so browsers don't warn (empty: none)" "NAMES_SERVER=$names" >>"$ENV_FILE"
    echo "Browser cameras: the home's page now gets a real certificate (NAMES_SERVER in $ENV_FILE)."
  fi
}
