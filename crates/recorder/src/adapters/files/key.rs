//! This camera's key: a P-256 key pair made once and kept in the app's private folder. The
//! camera's id comes from its public key, and the home computer checks a signature on every connection
//! (the same scheme as the web camera's key).

use std::path::Path;

use domain::hex;
use ring::rand::SystemRandom;
use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};

use crate::adapters::files::write_safely::write_safely;

pub struct DeviceKey {
    /// `k-` and the first 24 hex digits of the public key's SHA-256
    pub id: String,
    /// the raw public key (uncompressed point), hex
    pub public: String,
    pair: EcdsaKeyPair,
}

impl DeviceKey {
    /// The key in `file`, made there the first time.
    pub fn load(file: &Path) -> Result<Self, String> {
        let rng = SystemRandom::new();
        let read = |pkcs8: &[u8]| EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8, &rng);
        let kept = match std::fs::read(file) {
            // a damaged one (a phone that lost power as it was made) is no key: a new one, which
            // the owner approves again, or this device could never be a camera any more
            Ok(b) => read(&b)
                .inspect_err(|_| eprintln!("recorder: the key in {} is damaged: making a new one", file.display()))
                .ok(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("cannot read the key: {e}")),
        };
        let pair = if let Some(p) = kept {
            p
        } else {
            let doc = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng)
                .map_err(|_| "cannot make a key")?;
            write_safely(file, doc.as_ref()).map_err(|e| format!("cannot keep the key: {e}"))?;
            read(doc.as_ref()).map_err(|_| "cannot make a key")?
        };
        let raw = pair.public_key().as_ref();
        Ok(Self {
            id: format!("k-{}", &domain::hash(raw)[..24]),
            public: hex(raw),
            pair,
        })
    }

    /// The proof for the home computer's challenge: `homecam-camera:` + nonce, signed (r||s, hex).
    pub fn sign(&self, nonce: &str) -> Result<String, String> {
        let sig = self
            .pair
            .sign(&SystemRandom::new(), format!("homecam-camera:{nonce}").as_bytes())
            .map_err(|_| "cannot sign")?;
        Ok(hex(sig.as_ref()))
    }
}
