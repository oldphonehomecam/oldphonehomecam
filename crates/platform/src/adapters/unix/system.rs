//! This computer and its clock, and how much of it this program takes, on Linux and Android.

/// This computer's name on its network.
pub fn host_name() -> Option<String> {
    let n = std::fs::read_to_string("/etc/hostname")
        .or_else(|_| std::fs::read_to_string("/proc/sys/kernel/hostname"))
        .ok()?;
    Some(n.trim().to_string()).filter(|n| !n.is_empty())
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
