//! A proof counts for its own challenge only.

use domain::hex;
use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};

use crate::models::camera_key::{camera_id, camera_proof_ok};

#[test]
fn camera_proofs() {
    let rng = ring::rand::SystemRandom::new();
    let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng).unwrap();
    let kp = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.as_ref(), &rng).unwrap();
    let key = hex(kp.public_key().as_ref());
    let sig = hex(kp.sign(&rng, b"homecam-camera:abc").unwrap().as_ref());
    assert!(camera_proof_ok(&key, "abc", &sig));
    assert!(!camera_proof_ok(&key, "abd", &sig));
    assert!(camera_id(&key).starts_with("k-") && camera_id(&key).len() == 26);
}
