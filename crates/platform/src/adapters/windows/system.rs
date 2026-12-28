//! This computer and its clock, and how much of it this program takes, on Windows 10 and later.

use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows_sys::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED};
use windows_sys::Win32::System::SystemInformation::{ComputerNamePhysicalDnsHostname, GetComputerNameExW};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetPriorityClass, IDLE_PRIORITY_CLASS};
use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime};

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
    let split = |t: i64| FILETIME {
        dwLowDateTime: t as u32,
        dwHighDateTime: (t >> 32) as u32,
    };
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
