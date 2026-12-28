//! base64url without padding.

use crate::services::base64url::{decode, encode};

#[test]
fn base64url_both_ways() {
    for (bytes, text) in [
        (&b""[..], ""),
        (b"f", "Zg"),
        (b"fo", "Zm8"),
        (b"foo", "Zm9v"),
        (b"foob", "Zm9vYg"),
        (&[0xfb, 0xff, 0xfe][..], "-__-"),
    ] {
        assert_eq!(encode(bytes), text);
        assert_eq!(decode(text).as_deref(), Some(bytes));
    }
    assert_eq!(decode("Zm8=").as_deref(), Some(&b"fo"[..]));
    assert_eq!(decode("+//+").as_deref(), Some(&[0xfb, 0xff, 0xfe][..]));
    assert_eq!(decode("Zm 8"), None);
    let all: Vec<u8> = (0..=255).collect();
    assert_eq!(decode(&encode(&all)), Some(all));
}
