//! The name of a passkey made here.

use crate::actions::passkeys::device_name::device_name;

#[test]
fn names_the_browser_and_system() {
    let android = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Mobile Safari/537.36";
    assert_eq!(device_name(android), "Chrome on Android");
    let mac = "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15";
    assert_eq!(device_name(mac), "Safari on Mac");
    let edge = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36 Edg/131.0";
    assert_eq!(device_name(edge), "Edge on Windows");
    assert_eq!(device_name("curl/8"), "Passkey");
}
