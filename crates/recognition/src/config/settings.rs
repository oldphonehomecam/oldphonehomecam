//! What the home computer tells this program, in its environment.

use std::path::PathBuf;

fn opt_env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.is_empty())
}

fn need_env(k: &str) -> Result<String, String> {
    std::env::var(k).map_err(|_| format!("{k} is not set"))
}

/// The home whose recordings are looked at.
pub struct Settings {
    pub root: PathBuf,
    pub home_id: String,
    /// where the store's index is, when not in its folder
    pub index: Option<PathBuf>,
    pub model_url: Option<String>,
}

impl Settings {
    pub fn read() -> Result<Self, String> {
        let (root, home_id) = (PathBuf::from(need_env("STORE_DIR")?), need_env("HOME_ID")?);
        Ok(Self {
            root,
            home_id,
            index: opt_env("INDEX_FILE").map(PathBuf::from),
            model_url: model_url(),
        })
    }
}

/// Where to get the model, when not where it's published.
pub fn model_url() -> Option<String> {
    opt_env("SEE_MODEL_URL")
}

/// This program is to end with the one that started it.
pub fn ends_with_parent() -> bool {
    opt_env("END_WITH_PARENT").is_some()
}
