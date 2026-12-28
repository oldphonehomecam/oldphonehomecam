//! The home's other programs, next to this one, and how one ends: with the one that started it, or by it.

use std::path::PathBuf;
use std::process::Child;
use std::sync::OnceLock;

use shared::command_line::{die, opt_env};

fn next_to_this_one(name: &str) -> Option<PathBuf> {
    let p = std::env::current_exe()
        .ok()?
        .with_file_name(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    p.exists().then_some(p)
}

/// The program that is each of the home's programs, when told which (`homecamd camera`), if it's there.
pub(crate) fn homecamd() -> Option<PathBuf> {
    next_to_this_one("homecamd")
}

/// The program that recognises what moved, if it's there (checked once).
pub(crate) fn recognition() -> Option<PathBuf> {
    static PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
    PATH.get_or_init(|| next_to_this_one("homecamd-recognition")).clone()
}

/// Where this program is, and what was installed with it.
pub(crate) fn folder_of_programs() -> PathBuf {
    let me = std::env::current_exe().unwrap_or_else(|e| die(&e.to_string()));
    me.parent().map_or_default(PathBuf::from)
}

/// Under a program that says so (`END_WITH_PARENT`) and holds this one's input open: end with it, by
/// doing `end`.
pub(crate) fn end_with_parent(end: impl FnOnce() + Send + 'static) {
    if opt_env("END_WITH_PARENT").is_some() {
        platform::end_with_parent(end);
    }
}

/// Ends a program this one started.
pub(crate) fn end(p: &mut Child) {
    let _ = p.kill();
    let _ = p.wait();
}
