//! The home's settings file where there is no systemd.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The settings file: `KEY=value` lines, as `install.sh` writes them too.
pub fn settings(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| {
            (
                k.trim().to_string(),
                v.strip_prefix('"')
                    .and_then(|v| v.strip_suffix('"'))
                    .unwrap_or(v)
                    .to_string(),
            )
        })
        .collect()
}

/// A new home's settings, with its video in `store`.
pub fn new_settings(store: &Path) -> String {
    format!(
        "# This home's settings, written by the installer. Restart the service \"Old Phone Home Cam\" to use a change.\r\n\
         HOME_ID=home-{}\r\n\
         # where the video is kept\r\n\
         STORE_DIR=\"{}\"\r\n\
         # the home's page on the Wi-Fi: plain HTTP to watch, HTTPS for cameras too\r\n\
         HTTP_ADDR=0.0.0.0:8766\r\n\
         HTTPS_ADDR=0.0.0.0:8767\r\n\
         # a name and a real certificate for that HTTPS page, so browsers don't warn (empty: none)\r\n\
         NAMES_SERVER=https://api.oldphonehomecam.com\r\n\
         # \"no\" lets this computer go to sleep by itself, and the home with it\r\n\
         KEEP_AWAKE=yes\r\n",
        &shared::token::token()[..8],
        store.display()
    )
}

/// Where the home's settings and logs are on Windows: the same folder for every user of the computer.
pub fn folder() -> PathBuf {
    PathBuf::from(std::env::var_os("ProgramData").unwrap_or_else(|| r"C:\ProgramData".into()))
        .join("Old Phone Home Cam")
}
