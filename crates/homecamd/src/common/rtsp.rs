//! A ready-made camera's video (RTSP), read by ffmpeg.
//!
//! ffmpeg takes a login only inside the address, and a program's arguments are there for everyone on
//! the computer to see. So the address goes in through its input, as a list of one file. ffmpeg also
//! writes the address in its complaints: those are read here, and passed on without the login.

use std::fmt::Write as _;
use std::path::Path;

use domain::{WifiLogin, WifiTrouble};
use serde::{Deserialize, Serialize};

/// ffmpeg's arguments before the rest: read the list on its input. `arrival`: pictures are timed as they
/// arrive, for a video made anew: a camera's clock isn't this computer's, and the difference would add up
/// over days. Else they keep the camera's times.
pub fn args(arrival: bool) -> Vec<&'static str> {
    let mut a = vec!["-protocol_whitelist", "pipe,rtsp,rtp,tcp,udp,tls", "-f", "concat", "-safe", "0"];
    if arrival {
        a.extend(["-use_wallclock_as_timestamps", "1"]);
    }
    a.extend(["-i", "pipe:0"]);
    a
}

/// Where a camera's video is, and how to get in.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Source {
    /// `rtsp://host[:port]/path`, without a login
    pub view: String,
    /// the same pictures, small: where movement is looked for
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub small: Option<String>,
    pub size: (u32, u32),
    pub login: WifiLogin,
}

impl Source {
    pub fn load(file: &Path) -> Result<Self, String> {
        let s = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        serde_json::from_slice(&s).map_err(|e| format!("{}: {e}", file.display()))
    }
}

/// `view` in its parts (host, port, path from `/` on), if it's an address ffmpeg can be given: plain
/// characters only, so that it stays one line and one word of the list.
pub fn parts(view: &str) -> Option<(&str, u16, &str)> {
    let rest = view.strip_prefix("rtsp://")?;
    let (hp, path) = rest.find('/').map_or((rest, ""), |i| rest.split_at(i));
    let plain = |s: &str| s.bytes().all(|b| b.is_ascii_graphic() && !matches!(b, b'\'' | b'"' | b'\\'));
    let (host, port) = match hp.rsplit_once(':') {
        Some((h, p)) => (h, p.parse().ok()?),
        None => (hp, 554),
    };
    let host_ok = !host.is_empty() && host.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'));
    (host_ok && port != 0 && plain(path) && view.len() < 1000).then_some((host, port, path))
}

fn percent(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'~') {
            out.push(b.into());
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn with_login(view: &str, login: &WifiLogin) -> Option<String> {
    let (host, port, path) = parts(view)?;
    let who = if login.login_name.is_empty() && login.password.is_empty() { String::new() } else { format!("{}:{}@", percent(&login.login_name), percent(&login.password)) };
    Some(format!("rtsp://{who}{host}:{port}{path}"))
}

/// What ffmpeg reads on its input. The camera is asked over TCP (Wi-Fi loses packets), and one that
/// goes quiet for 10 s ends it.
pub fn list(view: &str, login: &WifiLogin) -> Result<String, String> {
    let at = with_login(view, login).ok_or("that isn't a camera's address")?;
    Ok(format!("ffconcat version 1.0\nfile '{at}'\noption rtsp_transport tcp\noption timeout 10000000\n"))
}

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
        line = line.replace(&percent(&login.password), "…").replace(&login.password, "…");
    }
    line
}

/// What a line ffmpeg wrote says about why there's no video.
pub fn trouble(line: &str) -> Option<WifiTrouble> {
    let has = |words: &[&str]| words.iter().any(|w| line.contains(w));
    if has(&["401 Unauthorized", "403 Forbidden"]) {
        Some(WifiTrouble::Login)
    } else if has(&["Connection refused", "timed out", "No route to host", "unreachable", "Name or service not known", "Failed to resolve"]) {
        Some(WifiTrouble::Away)
    } else if has(&["404 Not Found", "454 ", "400 Bad Request", "Invalid data found"]) {
        Some(WifiTrouble::NoVideo)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn login() -> WifiLogin {
        WifiLogin { login_name: "me".into(), password: "a'b c/@:%\n".into() }
    }

    #[test]
    fn a_login_can_not_change_the_list() {
        let view = "rtsp://192.168.1.9/stream1?a=1&b=2";
        let l = list(view, &login()).unwrap();
        assert_eq!(l.lines().count(), 4);
        assert!(l.contains("file 'rtsp://me:a%27b%20c%2F%40%3A%25%0A@192.168.1.9:554/stream1?a=1&b=2'"), "{l}");
        assert!(list(view, &WifiLogin::default()).unwrap().contains("file 'rtsp://192.168.1.9:554/"));
    }

    #[test]
    fn only_a_camera_s_address() {
        assert_eq!(parts("rtsp://camera.local:8554/live/0"), Some(("camera.local", 8554, "/live/0")));
        assert_eq!(parts("rtsp://10.0.0.2"), Some(("10.0.0.2", 554, "")));
        for bad in ["http://10.0.0.2/x", "file:///etc/passwd", "rtsp://a b/x", "rtsp://h/x'\nfile 'y", "rtsp://u:p@h/x", "rtsp:///x", "rtsp://h:0/x", "rtsp://h:99999/x"] {
            assert_eq!(parts(bad), None, "{bad}");
        }
    }

    #[test]
    fn complaints_without_the_login() {
        let l = WifiLogin { login_name: "camuser".into(), password: "Te-st#1".into() };
        let line = "[concat @ 0x7] Impossible to open 'rtsp://camuser:Te%2Dst%231@10.0.0.2:554/stream1'";
        assert_eq!(hide(line, &l), "[concat @ 0x7] Impossible to open 'rtsp://10.0.0.2:554/stream1'");
        assert_eq!(hide("two rtsp://a:b@c/d and rtsp://e/f@g", &l), "two rtsp://c/d and rtsp://e/f@g");
        assert_eq!(hide("password Te-st#1 or Te%2Dst%231", &l), "password … or …");
    }

    #[test]
    fn why_there_is_no_video() {
        assert_eq!(trouble("pipe:0: Server returned 401 Unauthorized (authorization failed)"), Some(WifiTrouble::Login));
        assert_eq!(trouble("Error opening input: Connection refused"), Some(WifiTrouble::Away));
        assert_eq!(trouble("method DESCRIBE failed: 404 Not Found"), Some(WifiTrouble::NoVideo));
        assert_eq!(trouble("deprecated pixel format used"), None);
    }
}
