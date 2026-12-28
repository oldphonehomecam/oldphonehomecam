//! A folder to work in, gone afterwards.

use std::fs;
use std::path::Path;

use shared::Error;

/// Run `f` in an empty folder `dir`, removed afterwards.
pub(crate) fn in_work<T>(dir: &Path, f: impl FnOnce(&Path) -> Result<T, Error>) -> Result<T, Error> {
    let _ = fs::remove_dir_all(dir);
    fs::create_dir_all(dir)?;
    let r = f(dir);
    let _ = fs::remove_dir_all(dir);
    r
}
