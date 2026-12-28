//! How the home computer's program is used.

pub(crate) const COMPUTER_USAGE: &str = "usage:
  homecamd computer password
      set the owner password on a computer without a server (reads it from stdin; STORE_DIR)
  homecamd computer name <name>
      name the home, as its pages show it, on a computer without a server (STORE_DIR)
  homecamd computer find
      the homes announced on this network: one line each, id, address and name, tab-separated
  homecamd computer rejoin
      ask the home's owner again, on a computer that was turned away or taken out (STORE_DIR)
  homecamd computer
      the home_id's store on the LAN. Environment: STORE_DIR (the home folder), INDEX_FILE
      (optional: the index elsewhere, needed when STORE_DIR is a network share), HOME_ID,
      CLOUD_URL (https://host) and
      COMPUTER_TOKEN (from `homecamd-server add-home`; without them, LAN only), SERVER_CA (optional
      extra CA, PEM), HTTP_ADDR (e.g. 0.0.0.0:8766: the viewer on the LAN over HTTP),
      HTTPS_ADDR (e.g. 0.0.0.0:8767: the whole app, cameras too, self-signed) with WEB_DIR;
      NAMES_SERVER (e.g. https://api.oldphonehomecam.com: a home name with a real certificate for that
      page, so browsers don't warn; ACME_DIRECTORY and ACME_ROOT for a test CA); PUBLIC_URL
      (optional, https://host behind a reverse proxy with a real certificate: cameras that
      joined through the server try it first, e.g. a home on a server rather than at home; the
      proxy must set X-Forwarded-For, which then says who connects).
      JOIN=1 joins the home HOME_ID of this network as another of its computers, once its owner lets
      it in (or JOIN=<ip>:<port>, its HTTPS page); COMPUTER_NAME is this computer's name there
      (default: its host name).
      Day recaps are `homecamd recaps`, next to it.";
