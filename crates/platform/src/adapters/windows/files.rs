//! The disk, and files for this user only, on Windows 10 and later.

use std::fs::File;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

/// (free, total) bytes of the disk holding `path`.
pub fn disk_space(path: &Path) -> io::Result<(u64, u64)> {
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let (mut free, mut total) = (0u64, 0u64);
    // SAFETY: a NUL-terminated path, and two live locals to write into
    if unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &raw mut free, &raw mut total, std::ptr::null_mut()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((free, total))
}

/// A file to write from its start. Who may read it is its folder's say: the home's folder is made for
/// the home's account and the computer's administrators only (the installer).
pub fn private_file(path: &Path) -> io::Result<File> {
    File::create(path)
}

/// A folder, with those above it: it takes its folder's permissions ([`private_file`]).
pub fn private_dir(path: &Path) -> io::Result<()> {
    std::fs::create_dir_all(path)
}
