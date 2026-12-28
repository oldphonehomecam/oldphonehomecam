//! An address that came with its login inside.

use domain::WifiLogin;

use crate::models::escaping::percent_decode;

/// `rtsp://login_name:password@host/…` in its two parts.
pub(crate) fn split_login(view: &str) -> (Option<WifiLogin>, String) {
    let rest = view.strip_prefix("rtsp://").unwrap_or(view);
    let end = rest.find('/').unwrap_or(rest.len());
    let Some(at) = rest[..end].rfind('@') else {
        return (None, view.to_string());
    };
    let plain = |s: &str| percent_decode(s).unwrap_or_else(|| s.to_string());
    let (login_name, password) = rest[..at].split_once(':').unwrap_or((&rest[..at], ""));
    (
        Some(WifiLogin {
            login_name: plain(login_name),
            password: plain(password),
        }),
        format!("rtsp://{}", &rest[at + 1..]),
    )
}
