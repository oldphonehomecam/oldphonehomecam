//! Only a camera's address gets into the list.

use domain::WifiLogin;

use crate::models::rtsp::address::{list, parts};

pub(crate) fn login() -> WifiLogin {
    WifiLogin {
        login_name: "me".into(),
        password: "a'b c/@:%\n".into(),
    }
}

#[test]
fn a_login_can_not_change_the_list() {
    let view = "rtsp://192.168.1.9/stream1?a=1&b=2";
    let l = list(view, &login()).unwrap();
    assert_eq!(l.lines().count(), 4);
    assert!(
        l.contains("file 'rtsp://me:a%27b%20c%2F%40%3A%25%0A@192.168.1.9:554/stream1?a=1&b=2'"),
        "{l}"
    );
    assert!(list(view, &WifiLogin::default())
        .unwrap()
        .contains("file 'rtsp://192.168.1.9:554/"));
}

#[test]
fn only_a_camera_s_address() {
    assert_eq!(
        parts("rtsp://camera.local:8554/live/0"),
        Some(("camera.local", 8554, "/live/0"))
    );
    assert_eq!(parts("rtsp://10.0.0.2"), Some(("10.0.0.2", 554, "")));
    for bad in [
        "http://10.0.0.2/x",
        "file:///etc/passwd",
        "rtsp://a b/x",
        "rtsp://h/x'\nfile 'y",
        "rtsp://u:p@h/x",
        "rtsp:///x",
        "rtsp://h:0/x",
        "rtsp://h:99999/x",
    ] {
        assert_eq!(parts(bad), None, "{bad}");
    }
}
