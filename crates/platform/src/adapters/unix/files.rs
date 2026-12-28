//! The disk, and files for this user only, on Linux and Android.

use std::fs::{DirBuilder, File, OpenOptions};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

/// (free, total) bytes of the disk holding `path`.
pub fn disk_space(path: &Path) -> io::Result<(u64, u64)> {
    let c = std::ffi::CString::new(path.as_os_str().as_bytes())
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
    // SAFETY: statvfs is plain old data (all zeros is a valid value), and statvfs() only writes
    // into it, given a NUL-terminated path
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: as above
    if unsafe { libc::statvfs(c.as_ptr(), &raw mut s) } != 0 {
        return Err(io::Error::last_os_error());
    }
    #[allow(clippy::unnecessary_cast, reason = "32-bit on some phones")]
    let (frsize, free, total) = (s.f_frsize as u64, s.f_bavail as u64, s.f_blocks as u64);
    Ok((free * frsize, total * frsize))
}

/// A file to write from its start, for this user's eyes only (an old one too).
pub fn private_file(path: &Path) -> io::Result<File> {
    let f = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    f.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    Ok(f)
}

/// A folder for this user only, with those above it.
pub fn private_dir(path: &Path) -> io::Result<()> {
    DirBuilder::new().recursive(true).mode(0o700).create(path)
}
