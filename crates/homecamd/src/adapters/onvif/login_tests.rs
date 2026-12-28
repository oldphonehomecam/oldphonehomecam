//! What goes out of a login.

use domain::WifiLogin;

use crate::adapters::onvif::login::{clock, Login};

#[test]
fn a_camera_with_a_wrong_clock() {
    let xml = "<tt:UTCDateTime><tt:Time><tt:Hour>0</tt:Hour><tt:Minute>1</tt:Minute><tt:Second>5</tt:Second></tt:Time><tt:Date><tt:Year>1970</tt:Year><tt:Month>1</tt:Month><tt:Day>1</tt:Day></tt:Date></tt:UTCDateTime>";
    assert_eq!(clock(xml), Some(65));
    assert_eq!(clock("<x/>"), None);
}

#[test]
fn the_password_goes_out_only_as_a_digest() {
    let l = WifiLogin {
        login_name: "a<b".into(),
        password: "secret-word".into(),
    };
    let h = Login { login: &l, ahead: 0 }.header();
    assert!(h.contains("a&lt;b") && h.contains("PasswordDigest") && !h.contains("secret-word"));
}
