//! The home's store, as its programs open it.

use std::path::Path;

use shared::command_line::die;
use storage::Store;

use crate::config::store::index_file;

/// The store in `dir`, with its index at `INDEX_FILE` when that is set (a home folder on a network
/// share: the index stays on this machine's disk).
pub fn open_store(dir: &Path) -> Store {
    Store::open_with(dir, index_file().as_deref()).unwrap_or_else(|e| die(&e.to_string()))
}
