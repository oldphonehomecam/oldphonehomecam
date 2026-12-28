//! Passwords, right and wrong.

use crate::adapters::password::{hash_password, verify_password};

#[test]
fn passwords() {
    let h = hash_password("correct horse");
    assert!(h.starts_with("$argon2id$"));
    assert!(verify_password(&h, "correct horse"));
    assert!(!verify_password(&h, "wrong"));
    assert!(!verify_password("garbage", "correct horse"));
}
