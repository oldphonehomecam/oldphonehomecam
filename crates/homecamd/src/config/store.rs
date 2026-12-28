//! Which home, and where it is kept, as each of its programs is told.

use std::path::PathBuf;

use shared::command_line::{need_env, opt_env};

/// The home folder. `usage`: what to say without one.
pub(crate) fn store_dir(usage: &str) -> PathBuf {
    PathBuf::from(need_env("STORE_DIR", usage))
}

pub(crate) fn home_id(usage: &str) -> String {
    need_env("HOME_ID", usage)
}

/// The index, when it's not in the home folder (a folder on a network share: the index stays on this
/// computer's disk).
pub(crate) fn index_file() -> Option<PathBuf> {
    opt_env("INDEX_FILE").map(PathBuf::from)
}
