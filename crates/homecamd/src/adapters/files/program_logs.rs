//! What the programs say, in files.

use std::fs::{File, OpenOptions};
use std::path::Path;

/// a log starts over past this, keeping the last one
pub(crate) const LOG_MOST: u64 = 5 << 20;

pub(crate) fn log(dir: &Path, name: &str) -> std::io::Result<File> {
    let file = dir.join(format!("{name}.log"));
    if std::fs::metadata(&file).is_ok_and(|m| m.len() > LOG_MOST) {
        let _ = std::fs::rename(&file, dir.join(format!("{name}.old.log")));
    }
    OpenOptions::new().create(true).append(true).open(file)
}
