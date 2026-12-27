//! homecamd-agent: the home's store on the local network (home): cameras and viewers on the
//! LAN, approval, health, the disk floor, and the link to the server.

use std::path::PathBuf;

use homecamd::common::auth;
use homecamd::common::cli::{die, end_with_parent, need_env, open_store, opt_env, read_password, runtime};
use homecamd::home;

const USAGE: &str = "usage:
  homecamd-agent password
      set the owner password on an agent without a server (reads it from stdin; STORE_DIR)
  homecamd-agent name <name>
      name the home, as its pages show it, on an agent without a server (STORE_DIR)
  homecamd-agent find
      the homes announced on this network: one line each, id, address and name, tab-separated
  homecamd-agent rejoin
      ask the home's owner again, on a computer that was turned away or taken out (STORE_DIR)
  homecamd-agent
      the site's store on the LAN. Environment: STORE_DIR (the home folder), INDEX_FILE
      (optional: the index elsewhere, needed when STORE_DIR is a network share), SITE,
      SERVER_URL (https://host) and
      AGENT_TOKEN (from `homecamd-server add-site`; without them, LAN only), SERVER_CA (optional
      extra CA, PEM), AGENT_HTTP (e.g. 0.0.0.0:8766: the viewer on the LAN over HTTP),
      AGENT_HTTPS (e.g. 0.0.0.0:8767: the whole app, cameras too, self-signed) with WEB_DIR;
      NAMES_SERVER (e.g. https://api.oldphonehomecam.com: a home name with a real certificate for that
      page, so browsers don't warn; ACME_DIRECTORY and ACME_ROOT for a test CA); PUBLIC_URL
      (optional, https://host behind a reverse proxy with a real certificate: cameras that
      joined through the server try it first, e.g. a home on a server rather than at home; the
      proxy must set X-Forwarded-For, which then says who connects).
      JOIN=1 joins the home SITE of this network as another of its computers, once its owner lets
      it in (or JOIN=<ip>:<port>, its HTTPS page); COMPUTER_NAME is this computer's name there
      (default: its host name).
      Day recaps are `homecamd-recaps`, next to it.";

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("password") => {
            // a home without a server: its owner password lives on the agent (a server, once
            // linked, replaces it with the server's)
            let pw = read_password();
            let mut st = open_store(&PathBuf::from(need_env("STORE_DIR", USAGE)));
            st.set("owner", &auth::hash_password(&pw)).unwrap_or_else(|e| die(&e.to_string()));
            eprintln!("homecamd-agent: owner password set on this agent (restart it to apply to open sessions)");
        }
        Some("name") => {
            // a server, once linked, names the home instead
            let name = std::env::args().skip(2).collect::<Vec<_>>().join(" ");
            let name = name.trim();
            if name.is_empty() || name.chars().count() > 60 {
                die("give the home a name of 1 to 60 characters");
            }
            let mut st = open_store(&PathBuf::from(need_env("STORE_DIR", USAGE)));
            st.set("site_name", name).unwrap_or_else(|e| die(&e.to_string()));
            eprintln!("homecamd-agent: this home is now named {name:?}");
        }
        Some("rejoin") => {
            let mut st = open_store(&PathBuf::from(need_env("STORE_DIR", USAGE)));
            st.delete_key("out").unwrap_or_else(|e| die(&e.to_string()));
            eprintln!("homecamd-agent: asks to join again once restarted");
        }
        Some("find") => {
            for h in home::find(std::time::Duration::from_secs(4)).unwrap_or_else(|e| die(&e)) {
                println!("{}\t{}\t{}", h.site, h.at, h.name);
            }
        }
        None => {
            end_with_parent(|| std::process::exit(0));
            let addr = |k: &str| opt_env(k).map(|v| v.parse().unwrap_or_else(|e| die(&format!("{k}: {e}"))));
            let cfg = home::Config {
                store: PathBuf::from(need_env("STORE_DIR", USAGE)),
                index: opt_env("INDEX_FILE").map(PathBuf::from),
                site: need_env("SITE", USAGE),
                server: opt_env("SERVER_URL").map(|u| (u, need_env("AGENT_TOKEN", USAGE))),
                ca: opt_env("SERVER_CA").map(PathBuf::from),
                http: addr("AGENT_HTTP"),
                https: addr("AGENT_HTTPS"),
                web: opt_env("WEB_DIR").map(PathBuf::from),
                names: opt_env("NAMES_SERVER"),
                public: opt_env("PUBLIC_URL"),
                acme: (opt_env("ACME_DIRECTORY").unwrap_or_else(|| instant_acme::LetsEncrypt::Production.url().to_string()), opt_env("ACME_ROOT").map(PathBuf::from)),
                join: match opt_env("JOIN").as_deref() {
                    None => home::Join::Own,
                    Some("1") => home::Join::Found,
                    Some(at) => home::Join::At(at.parse().unwrap_or_else(|e| die(&format!("JOIN: {e}")))),
                },
                times: home::Times::default(),
            };
            if let Err(e) = runtime().block_on(home::run(cfg)) {
                die(&e.to_string());
            }
        }
        _ => die(USAGE),
    }
}
