//! Complaints without the login, and what they mean.

use domain::{WifiLogin, WifiTrouble};

use crate::models::rtsp::complaints::{hide, trouble};

#[test]
fn complaints_without_the_login() {
    let l = WifiLogin {
        login_name: "camuser".into(),
        password: "Te-st#1".into(),
    };
    let line = "[concat @ 0x7] Impossible to open 'rtsp://camuser:Te%2Dst%231@10.0.0.2:554/stream1'";
    assert_eq!(
        hide(line, &l),
        "[concat @ 0x7] Impossible to open 'rtsp://10.0.0.2:554/stream1'"
    );
    assert_eq!(
        hide("two rtsp://a:b@c/d and rtsp://e/f@g", &l),
        "two rtsp://c/d and rtsp://e/f@g"
    );
    assert_eq!(hide("password Te-st#1 or Te%2Dst%231", &l), "password … or …");
}

#[test]
fn why_there_is_no_video() {
    assert_eq!(
        trouble("pipe:0: Server returned 401 Unauthorized (authorization failed)"),
        Some(WifiTrouble::Login)
    );
    assert_eq!(
        trouble("Error opening input: Connection refused"),
        Some(WifiTrouble::Away)
    );
    assert_eq!(
        trouble("method DESCRIBE failed: 404 Not Found"),
        Some(WifiTrouble::NoVideo)
    );
    assert_eq!(trouble("deprecated pixel format used"), None);
}
