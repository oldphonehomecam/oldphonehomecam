//! A whole file at once, for this user only.

use std::io::Write;
use std::path::Path;

use crate::adapters::here::private_file;

/// Write a whole file, for this user's eyes only, that is still there after a power cut.
pub fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut f = private_file(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}
