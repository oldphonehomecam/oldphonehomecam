//! Linux and Android.

use std::fs::{DirBuilder, File, OpenOptions};
use std::io;
use std::net::IpAddr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

/// (free, total) bytes of the disk holding `path`.
pub fn disk_space(path: &Path) -> io::Result<(u64, u64)> {
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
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

/// This computer's name on its network.
pub fn host_name() -> Option<String> {
    let n = std::fs::read_to_string("/etc/hostname").or_else(|_| std::fs::read_to_string("/proc/sys/kernel/hostname")).ok()?;
    Some(n.trim().to_string()).filter(|n| !n.is_empty())
}

/// A file to write from its start, for this user's eyes only (an old one too).
pub fn private_file(path: &Path) -> io::Result<File> {
    let f = OpenOptions::new().create(true).write(true).truncate(true).mode(0o600).open(path)?;
    f.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    Ok(f)
}

/// A folder for this user only, with those above it.
pub fn private_dir(path: &Path) -> io::Result<()> {
    DirBuilder::new().recursive(true).mode(0o700).create(path)
}

/// This program, and what it starts, work only when nothing else wants the processor.
pub fn lowest_priority() {
    // SAFETY: a plain system call on this process
    unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 19) };
}

/// The computer doesn't go to sleep by itself while this thread lives. (Here that's the person's
/// setting.)
pub const fn keep_awake() {}

/// Seconds the local clock is ahead of UTC at a Unix time.
pub fn local_offset(unix: i64) -> i64 {
    // SAFETY: tm is plain old data (all zeros is a valid value)
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let t = unix as libc::time_t;
    // SAFETY: both pointers are to live locals of the right types
    if unsafe { libc::localtime_r(&raw const t, &raw mut tm) }.is_null() {
        return 0;
    }
    #[allow(clippy::useless_conversion, reason = "c_long is 32-bit on some phones")]
    i64::from(tm.tm_gmtoff)
}

/// The network's mask at `ip`, an address of this computer.
pub fn netmask(ip: IpAddr) -> Option<IpAddr> {
    // SAFETY: getifaddrs' list is walked only until its null end and freed once, after the walk
    unsafe {
        let mut ifap: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&raw mut ifap) != 0 {
            return None;
        }
        let mut found = None;
        let mut cur = ifap;
        while !cur.is_null() {
            let ifa = &*cur;
            if let (Some(a), Some(m)) = (sockaddr_ip(ifa.ifa_addr), sockaddr_ip(ifa.ifa_netmask)) {
                if a == ip {
                    found = Some(m);
                    break;
                }
            }
            cur = ifa.ifa_next;
        }
        libc::freeifaddrs(ifap);
        found
    }
}

unsafe fn sockaddr_ip(sa: *const libc::sockaddr) -> Option<IpAddr> {
    if sa.is_null() {
        return None;
    }
    // SAFETY: the family says which sockaddr type the pointer refers to
    unsafe {
        match i32::from((*sa).sa_family) {
            libc::AF_INET => {
                let s = &*sa.cast::<libc::sockaddr_in>();
                Some(IpAddr::from(u32::from_be(s.sin_addr.s_addr).to_be_bytes()))
            }
            libc::AF_INET6 => {
                let s = &*sa.cast::<libc::sockaddr_in6>();
                Some(IpAddr::from(s.sin6_addr.s6_addr))
            }
            _ => None,
        }
    }
}
