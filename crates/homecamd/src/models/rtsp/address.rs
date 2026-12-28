//! A camera's address, given to ffmpeg. ffmpeg takes a login only inside the address, and a program's
//! arguments are there for everyone on the computer to see. So the address goes in through its input, as a
//! list of one file.

use std::fmt::Write as _;

use domain::WifiLogin;

/// ffmpeg's arguments before the rest: read the list on its input. `arrival`: pictures are timed as they
/// arrive, for a video made anew: a camera's clock isn't this computer's, and the difference would add up
/// over days. Else they keep the camera's times.
pub fn args(arrival: bool) -> Vec<&'static str> {
    let mut a = vec![
        "-protocol_whitelist",
        "pipe,rtsp,rtp,tcp,udp,tls",
        "-f",
        "concat",
        "-safe",
        "0",
    ];
    if arrival {
        a.extend(["-use_wallclock_as_timestamps", "1"]);
    }
    a.extend(["-i", "pipe:0"]);
    a
}

/// `view` in its parts (host, port, path from `/` on), if it's an address ffmpeg can be given: plain
/// characters only, so that it stays one line and one word of the list.
pub fn parts(view: &str) -> Option<(&str, u16, &str)> {
    let rest = view.strip_prefix("rtsp://")?;
    let (hp, path) = rest.find('/').map_or((rest, ""), |i| rest.split_at(i));
    let plain = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b'\'' | b'"' | b'\\'))
    };
    let (host, port) = match hp.rsplit_once(':') {
        Some((h, p)) => (h, p.parse().ok()?),
        None => (hp, 554),
    };
    let host_ok = !host.is_empty()
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'));
    (host_ok && port != 0 && plain(path) && view.len() < 1000).then_some((host, port, path))
}

pub(crate) fn percent(s: &str) -> String {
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

pub(crate) fn with_login(view: &str, login: &WifiLogin) -> Option<String> {
    let (host, port, path) = parts(view)?;
    let who = if login.login_name.is_empty() && login.password.is_empty() {
        String::new()
    } else {
        format!("{}:{}@", percent(&login.login_name), percent(&login.password))
    };
    Some(format!("rtsp://{who}{host}:{port}{path}"))
}

/// What ffmpeg reads on its input. The camera is asked over TCP (Wi-Fi loses packets), and one that
/// goes quiet for 10 s ends it.
pub fn list(view: &str, login: &WifiLogin) -> Result<String, String> {
    let at = with_login(view, login).ok_or("that isn't a camera's address")?;
    Ok(format!(
        "ffconcat version 1.0\nfile '{at}'\noption rtsp_transport tcp\noption timeout 10000000\n"
    ))
}
