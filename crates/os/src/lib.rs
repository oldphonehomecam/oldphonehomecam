//! What Linux (and Android) and Windows each do their own way: disk space, this computer's name,
//! files for its user only, low priority, the network's size, local time. Everything else in the
//! workspace is the same code everywhere.

use std::io::Write;
use std::path::Path;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix as here;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as here;

pub use here::{disk_space, host_name, keep_awake, local_offset, lowest_priority, netmask, private_dir, private_file};

/// Write a whole file, for this user's eyes only, that is still there after a power cut.
pub fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut f = private_file(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}

/// When this program is started by another one that holds its input open: end with it, however it
/// ends. `end` runs once that input closes.
pub fn end_with_parent(end: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
        end();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_computer_answers() {
        let dir = std::env::temp_dir();
        let (free, total) = disk_space(&dir).unwrap();
        assert!(free > 0 && total >= free);
        assert!(host_name().is_some_and(|n| !n.is_empty() && n == n.trim()));
        assert!(local_offset(0).abs() <= 14 * 3600);
        assert_eq!(netmask([203, 0, 113, 7].into()), None, "not an address of this computer");
        assert!(netmask([127, 0, 0, 1].into()).is_some());
    }

    #[test]
    fn a_private_file_is_written_whole_and_over_an_old_one() {
        let dir = std::env::temp_dir().join(format!("os-private-{}", std::process::id()));
        private_dir(&dir).unwrap();
        let f = dir.join("x");
        write_private(&f, b"a longer first text").unwrap();
        write_private(&f, b"short").unwrap();
        assert_eq!(std::fs::read(&f).unwrap(), b"short");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
            assert_eq!((mode(&dir), mode(&f)), (0o700, 0o600));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
