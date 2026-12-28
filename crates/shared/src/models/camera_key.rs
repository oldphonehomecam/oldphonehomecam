//! A camera is its key: the id that comes from it, and the proof that it holds it.

use domain::unhex;

/// A browser camera's id for its public key (hex, raw P-256 point).
pub fn camera_id(key_hex: &str) -> String {
    format!("k-{}", &domain::hash(&unhex(key_hex).unwrap_or_default())[..24])
}

/// Did the holder of `key_hex` sign this challenge?
pub fn camera_proof_ok(key_hex: &str, nonce: &str, sig_hex: &str) -> bool {
    use ring::signature::{UnparsedPublicKey, ECDSA_P256_SHA256_FIXED};
    let (Some(key), Some(sig)) = (unhex(key_hex), unhex(sig_hex)) else {
        return false;
    };
    UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, key)
        .verify(format!("homecam-camera:{nonce}").as_bytes(), &sig)
        .is_ok()
}
