//! A key is kept, and a damaged one made anew.

use ring::signature::{UnparsedPublicKey, ECDSA_P256_SHA256_FIXED};

use crate::adapters::files::key::DeviceKey;

#[test]
fn a_kept_key_signs_what_the_computer_checks() {
    let f = std::env::temp_dir().join(format!("recorder-key-{}", std::process::id()));
    let k = DeviceKey::load(&f).unwrap();
    let again = DeviceKey::load(&f).unwrap();
    assert_eq!(k.id, again.id);
    assert!(k.id.starts_with("k-") && k.id.len() == 26);
    let sig = k.sign("abc").unwrap();
    assert!(
        UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, domain::unhex(&k.public).unwrap())
            .verify(b"homecam-camera:abc", &domain::unhex(&sig).unwrap())
            .is_ok()
    );
    // the phone died as it was written
    for damaged in [&b""[..], b"half a k"] {
        std::fs::write(&f, damaged).unwrap();
        let new = DeviceKey::load(&f).unwrap();
        assert!(new.id != k.id && new.id == DeviceKey::load(&f).unwrap().id);
    }
    let _ = std::fs::remove_file(f);
}
