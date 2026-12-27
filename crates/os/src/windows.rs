//! Windows 10 and later.

use std::fs::File;
use std::io;
use std::net::IpAddr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::Win32::Foundation::{ERROR_SUCCESS, FILETIME, SYSTEMTIME};
use windows_sys::Win32::NetworkManagement::IpHelper::{GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH};
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6, AF_UNSPEC, SOCKADDR_IN, SOCKADDR_IN6};
use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows_sys::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED};
use windows_sys::Win32::System::SystemInformation::{ComputerNamePhysicalDnsHostname, GetComputerNameExW};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetPriorityClass, IDLE_PRIORITY_CLASS};
use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime};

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

/// This computer's name on its network.
pub fn host_name() -> Option<String> {
    let mut buf = [0u16; 256];
    let mut len = buf.len() as u32;
    // SAFETY: a live buffer and its length
    if unsafe { GetComputerNameExW(ComputerNamePhysicalDnsHostname, buf.as_mut_ptr(), &raw mut len) } == 0 {
        return None;
    }
    Some(String::from_utf16_lossy(buf.get(..len as usize)?).trim().to_string()).filter(|n| !n.is_empty())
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

/// This program, and what it starts, work only when nothing else wants the processor.
pub fn lowest_priority() {
    // SAFETY: a plain system call on this process
    unsafe { SetPriorityClass(GetCurrentProcess(), IDLE_PRIORITY_CLASS) };
}

/// The computer doesn't go to sleep by itself while this thread lives.
pub fn keep_awake() {
    // SAFETY: a plain system call about this thread
    unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) };
}

/// Seconds the local clock is ahead of UTC at a Unix time.
pub fn local_offset(unix: i64) -> i64 {
    // 100 ns since 1601
    const TICKS: i64 = 10_000_000;
    const TO_1601: i64 = 11_644_473_600;
    let ticks = (unix + TO_1601) * TICKS;
    let split = |t: i64| FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 };
    let (utc, mut local) = (split(ticks), split(0));
    // SAFETY: SYSTEMTIME is plain old data
    let (mut st, mut lt): (SYSTEMTIME, SYSTEMTIME) = unsafe { std::mem::zeroed() };
    // SAFETY: live locals of the right types; no zone given means this computer's
    let ok = unsafe {
        FileTimeToSystemTime(&raw const utc, &raw mut st) != 0
            && SystemTimeToTzSpecificLocalTime(std::ptr::null(), &raw const st, &raw mut lt) != 0
            && SystemTimeToFileTime(&raw const lt, &raw mut local) != 0
    };
    if !ok {
        return 0;
    }
    ((i64::from(local.dwHighDateTime) << 32 | i64::from(local.dwLowDateTime)) - ticks) / TICKS
}

/// The network's mask at `ip`, an address of this computer.
#[allow(clippy::cast_ptr_alignment, reason = "Windows places each address as its own type needs")]
pub fn netmask(ip: IpAddr) -> Option<IpAddr> {
    let mut size = 32 * 1024u32;
    // u64s: the list needs their alignment
    let mut buf: Vec<u64>;
    loop {
        buf = vec![0; size as usize / 8 + 1];
        let list = buf.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        let before = size;
        // SAFETY: a live buffer of `size` bytes
        let r = unsafe { GetAdaptersAddresses(u32::from(AF_UNSPEC), 0, std::ptr::null(), list, &raw mut size) };
        if r == ERROR_SUCCESS {
            break;
        }
        // too small: it said how much it needs
        if size <= before || size > 4 << 20 {
            return None;
        }
    }
    // SAFETY: the lists are walked only until their null ends, inside the buffer that is still alive; the
    // family says which address type a pointer refers to
    unsafe {
        let mut adapter = buf.as_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        while let Some(a) = adapter.as_ref() {
            let mut one = a.FirstUnicastAddress;
            while let Some(u) = one.as_ref() {
                if let Some(sa) = u.Address.lpSockaddr.as_ref() {
                    let bits = u32::from(u.OnLinkPrefixLength);
                    let found = match sa.sa_family {
                        AF_INET => {
                            let s = &*u.Address.lpSockaddr.cast::<SOCKADDR_IN>();
                            (IpAddr::from(s.sin_addr.S_un.S_addr.to_ne_bytes()), IpAddr::from(u32::MAX.checked_shl(32 - bits.min(32)).unwrap_or(0).to_be_bytes()))
                        }
                        AF_INET6 => {
                            let s = &*u.Address.lpSockaddr.cast::<SOCKADDR_IN6>();
                            (IpAddr::from(s.sin6_addr.u.Byte), IpAddr::from(u128::MAX.checked_shl(128 - bits.min(128)).unwrap_or(0).to_be_bytes()))
                        }
                        _ => (IpAddr::from([0, 0, 0, 0]), IpAddr::from([0, 0, 0, 0])),
                    };
                    if found.0 == ip {
                        return Some(found.1);
                    }
                }
                one = u.Next;
            }
            adapter = a.Next;
        }
    }
    None
}
