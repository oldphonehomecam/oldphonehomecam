//! What every program's command line needs: its name, its settings from the environment, how it ends when
//! they are wrong.

use std::path::PathBuf;

/// This program's name, for messages.
pub fn prog() -> String {
    std::env::args()
        .next()
        .map(PathBuf::from)
        .and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "homecamd".into())
}

pub fn die(msg: &str) -> ! {
    eprintln!("{}: {msg}", prog());
    std::process::exit(2)
}

/// An environment setting that must be there; `usage` says what it is.
pub fn need_env(k: &str, usage: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| die(&format!("{k} is not set\n\n{usage}")))
}

/// An environment setting, unless empty.
pub fn opt_env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.is_empty())
}

pub fn runtime() -> tokio::runtime::Runtime {
    let threads = opt_env("HOMECAM_THREADS")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(1);
    if threads <= 1 {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("tokio runtime")
    } else {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(threads)
            .enable_all()
            .build()
            .expect("tokio runtime")
    }
}
