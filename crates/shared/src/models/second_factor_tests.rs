//! The codes of the standard's own examples.

use crate::models::second_factor::{base32, totp, verify_totp};

#[test]
fn totp_matches_rfc6238() {
    // RFC 6238 appendix B, SHA-1 secret "12345678901234567890"
    let secret = base32(b"12345678901234567890");
    assert_eq!(totp(&secret, 59), Some(287_082));
    assert_eq!(totp(&secret, 1_111_111_109), Some(81804));
    assert!(verify_totp(&secret, "081804", 1_111_111_109 + 25));
    assert!(verify_totp(&secret, "081 804", 1_111_111_109 + 25));
    assert!(!verify_totp(&secret, "08180", 1_111_111_109 + 25));
    assert!(!verify_totp(&secret, "081805", 1_111_111_109));
}
