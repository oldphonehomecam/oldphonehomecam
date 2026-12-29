use ring::rand::SystemRandom;
use ring::signature::{Ed25519KeyPair, KeyPair};

use crate::models::signing::{verify_statement, AccountStatement};

#[test]
fn signed_statement_verifies_and_rejects_wrong_home_nonce_or_expiry() {
    let doc = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
    let kp = Ed25519KeyPair::from_pkcs8(doc.as_ref()).unwrap();
    let pk = domain::hex(kp.public_key().as_ref());
    let stmt = AccountStatement {
        iss: "https://app.oldphonehomecam.com".into(),
        aud: "home-1".into(),
        sub: "u-alice".into(),
        role: "owner".into(),
        nonce: "n-abc".into(),
        exp: 2000,
    };
    let payload = stmt.to_json_bytes();
    let payload_hex = domain::hex(&payload);
    let sig_hex = domain::hex(kp.sign(&payload).as_ref());

    assert_eq!(
        verify_statement(&pk, &payload_hex, &sig_hex, "home-1", "n-abc", 1900),
        Some(stmt)
    );
    assert!(verify_statement(&pk, &payload_hex, &sig_hex, "home-2", "n-abc", 1900).is_none());
    assert!(verify_statement(&pk, &payload_hex, &sig_hex, "home-1", "n-other", 1900).is_none());
    assert!(verify_statement(&pk, &payload_hex, &sig_hex, "home-1", "n-abc", 2000).is_none());
}
