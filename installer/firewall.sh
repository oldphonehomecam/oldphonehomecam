# The firewall: where ufw is on (Omarchy turns it on), other devices can't reach the home's page until its
# ports are open to this network.
# shellcheck shell=bash disable=SC2034,SC2154 # install.sh and its other parts set and read these too

# This network, as ufw writes one.
lan_net() {
  local dev
  dev=$(ip -4 route show default 2>/dev/null | awk '{print $5; exit}') || true
  [[ -n $dev ]] || return 0
  ip -4 route show scope link proto kernel dev "$dev" 2>/dev/null | awk '{print $1; exit}' || true
}

open_firewall() {
  if have ufw && systemctl is-active -q ufw 2>/dev/null; then
    net=$(lan_net)
    if ((update)); then
      set -a
      [[ -f $ENV_FILE ]] && source "$ENV_FILE"
      set +a
      http="${HTTP_ADDR:-0.0.0.0:8766}" https="${HTTPS_ADDR:-0.0.0.0:8767}"
    fi
    rule="sudo ufw allow from ${net:-<this network>} to any port ${http##*:},${https##*:} proto tcp comment homecam"
    if ((! update)) && [[ -n $net ]]; then
      step "The firewall"
      echo "This computer's firewall (ufw) keeps phones and other computers away from the home's page."
      if ((auto)); then
        echo "To open it to this network only ($net), the person runs (it asks for their password):"
        echo "  $rule && sudo ufw allow from $net to any port 5353 proto udp comment homecam-discovery"
      elif [[ $(ask "Open ports ${http##*:} and ${https##*:} to this network only ($net)? It asks for your password (y/n)" "y") == [yY]* ]]; then
        if $rule && sudo ufw allow from "$net" to any port 5353 proto udp comment homecam-discovery; then echo "Opened."; fi
      else
        echo "Phones won't reach this home until you run: $rule"
      fi
    else
      echo "Note: the firewall (ufw) is on. If phones can't reach this home: $rule"
    fi
  fi
}
