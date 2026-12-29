//! The home computer's settings, read from its environment when it starts.

use std::path::PathBuf;

use shared::command_line::{die, need_env, opt_env};

use crate::config::computer::settings::{Config, Join, Times};
use crate::config::computer::usage::COMPUTER_USAGE;
use crate::config::store::{home_id, index_file, store_dir};

impl Config {
    pub(crate) fn from_env() -> Self {
        let addr = |k: &str| opt_env(k).map(|v| v.parse().unwrap_or_else(|e| die(&format!("{k}: {e}"))));
        Self {
            store: store_dir(COMPUTER_USAGE),
            index: index_file(),
            home_id: home_id(COMPUTER_USAGE),
            cloud: opt_env("CLOUD_URL").map(|u| (u, need_env("COMPUTER_TOKEN", COMPUTER_USAGE))),
            cloud_signing_key: opt_env("CLOUD_SIGNING_KEY"),
            ca: opt_env("SERVER_CA").map(PathBuf::from),
            http: addr("HTTP_ADDR"),
            https: addr("HTTPS_ADDR"),
            web: opt_env("WEB_DIR").map(PathBuf::from),
            names: opt_env("NAMES_SERVER"),
            public: opt_env("PUBLIC_URL"),
            acme: (
                opt_env("ACME_DIRECTORY").unwrap_or_else(|| instant_acme::LetsEncrypt::Production.url().to_string()),
                opt_env("ACME_ROOT").map(PathBuf::from),
            ),
            join: match opt_env("JOIN").as_deref() {
                None => Join::Own,
                Some("1") => Join::Found,
                Some(at) => Join::At(at.parse().unwrap_or_else(|e| die(&format!("JOIN: {e}")))),
            },
            times: Times::default(),
        }
    }
}

/// How the home's other computers call this one: `COMPUTER_NAME`, else what it's called on the network.
pub(crate) fn computer_name() -> String {
    std::env::var("COMPUTER_NAME")
        .ok()
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty())
        .or_else(platform::host_name)
        .unwrap_or_else(|| "Computer".into())
}
