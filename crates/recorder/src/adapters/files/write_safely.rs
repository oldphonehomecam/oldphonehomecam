//! Small files that are whole or not there.

use std::path::Path;

/// Write all of a small file or nothing, whatever happens to the power meanwhile.
pub fn write_safely(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let part = file.with_extension("part");
    let mut f = std::fs::File::create(&part)?;
    std::io::Write::write_all(&mut f, bytes)?;
    f.sync_all()?;
    std::fs::rename(part, file)
}
