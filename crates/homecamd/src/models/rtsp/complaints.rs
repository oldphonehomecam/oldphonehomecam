//! What ffmpeg says of a camera. It writes the address in its complaints: those are read here, and passed
//! on without the login.

use domain::{WifiLogin, WifiTrouble};

use crate::models::rtsp::address::percent;

/// A line ffmpeg wrote, without the login.
pub fn hide(line: &str, login: &WifiLogin) -> String {
    let mut line = line.to_string();
    // whatever stands before the @ of an address
    let mut from = 0;
    while let Some(i) = line[from..].find("rtsp://").map(|i| from + i + 7) {
        let end = line[i..].find(['/', ' ']).map_or(line.len(), |n| i + n);
        if let Some(at) = line[i..end].rfind('@') {
            line.replace_range(i..=i + at, "");
        }
        from = i;
    }
    if login.password.len() >= 4 {
        line = line
            .replace(&percent(&login.password), "…")
            .replace(&login.password, "…");
    }
    line
}

/// What a line ffmpeg wrote says about why there's no video.
pub fn trouble(line: &str) -> Option<WifiTrouble> {
    let has = |words: &[&str]| words.iter().any(|w| line.contains(w));
    if has(&["401 Unauthorized", "403 Forbidden"]) {
        Some(WifiTrouble::Login)
    } else if has(&[
        "Connection refused",
        "timed out",
        "No route to host",
        "unreachable",
        "Name or service not known",
        "Failed to resolve",
    ]) {
        Some(WifiTrouble::Away)
    } else if has(&["404 Not Found", "454 ", "400 Bad Request", "Invalid data found"]) {
        Some(WifiTrouble::NoVideo)
    } else {
        None
    }
}
