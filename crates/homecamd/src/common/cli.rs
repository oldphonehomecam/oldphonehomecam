//! What every program's command line needs.

use std::path::{Path, PathBuf};

use storage::db::Store;

/// This program's name, for messages.
pub fn prog() -> String {
    std::env::args().next().map(PathBuf::from).and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned())).unwrap_or_else(|| "homecamd".into())
}

pub fn die(msg: &str) -> ! {
    eprintln!("{}: {msg}", prog());
    std::process::exit(2)
}

/// An environment setting that must be there; `usage` says what it is.
pub fn need_env(k: &str, usage: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| die(&format!("{k} is not set\n\n{usage}")))
}

/// Under a program that says so (`END_WITH_PARENT`) and holds this one's input open: end with it, by
/// doing `end`.
pub fn end_with_parent(end: impl FnOnce() + Send + 'static) {
    if opt_env("END_WITH_PARENT").is_some() {
        platform::end_with_parent(end);
    }
}

/// An environment setting, unless empty.
pub fn opt_env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.is_empty())
}

/// The store in `dir`, with its index at `INDEX_FILE` when that is set (a home folder on a network
/// share: the index stays on this machine's disk).
pub fn open_store(dir: &Path) -> Store {
    Store::open_with(dir, opt_env("INDEX_FILE").as_deref().map(Path::new)).unwrap_or_else(|e| die(&e.to_string()))
}

/// A new password from stdin, at least 10 characters.
pub fn read_password() -> String {
    let mut pw = String::new();
    std::io::stdin().read_line(&mut pw).unwrap_or_else(|e| die(&e.to_string()));
    let pw = pw.trim_end_matches(['\n', '\r']).to_string();
    if pw.len() < 10 {
        die("use at least 10 characters");
    }
    pw
}

pub fn runtime() -> tokio::runtime::Runtime {
    let threads = opt_env("HOMECAM_THREADS").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1);
    if threads <= 1 {
        tokio::runtime::Builder::new_current_thread().enable_all().build().expect("tokio runtime")
    } else {
        tokio::runtime::Builder::new_multi_thread().worker_threads(threads).enable_all().build().expect("tokio runtime")
    }
}
