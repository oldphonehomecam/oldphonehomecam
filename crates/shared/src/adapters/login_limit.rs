//! Slows down password guessing, per address.

/// Slows down password guessing: after 5 wrong tries from one address, each further try waits
/// twice as long as the last (up to 15 minutes); a right password clears the count.
#[derive(Default)]
pub struct Limiter {
    pub(crate) tries: std::sync::Mutex<std::collections::HashMap<std::net::IpAddr, (u32, std::time::Instant)>>,
}

impl Limiter {
    /// Seconds this address must still wait before trying again (0: go ahead).
    pub fn wait_s(&self, ip: std::net::IpAddr) -> u64 {
        let t = self.tries.lock().expect("limiter lock");
        match t.get(&ip) {
            Some(&(n, last)) if n >= 5 => {
                let backoff = (1u64 << (n - 5).min(10)).min(900);
                backoff.saturating_sub(last.elapsed().as_secs())
            }
            _ => 0,
        }
    }

    /// Wrong tries this address has before waits start.
    pub fn left(&self, ip: std::net::IpAddr) -> u32 {
        5u32.saturating_sub(self.tries.lock().expect("limiter lock").get(&ip).map_or(0, |t| t.0))
    }

    pub fn record(&self, ip: std::net::IpAddr, ok: bool) {
        let mut t = self.tries.lock().expect("limiter lock");
        if ok {
            t.remove(&ip);
        } else {
            let e = t.entry(ip).or_insert_with(|| (0, std::time::Instant::now()));
            *e = (e.0 + 1, std::time::Instant::now());
        }
        if t.len() > 10_000 {
            t.retain(|_, (_, last)| last.elapsed().as_secs() < 3600);
        }
    }
}
