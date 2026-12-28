//! An address in its two parts.

use domain::WifiLogin;

use crate::models::rtsp::login::split_login;

#[test]
fn a_whole_address_brings_its_login() {
    let (l, v) = split_login("rtsp://me:a%40b@10.0.0.2:554/s?u=x@y");
    assert_eq!(
        (l.unwrap(), v.as_str()),
        (
            WifiLogin {
                login_name: "me".into(),
                password: "a@b".into()
            },
            "rtsp://10.0.0.2:554/s?u=x@y"
        )
    );
    assert_eq!(split_login("rtsp://10.0.0.2/s"), (None, "rtsp://10.0.0.2/s".into()));
}
