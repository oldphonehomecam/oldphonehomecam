//! This camera's key: a P-256 key pair made once and kept in the app's private folder. The
//! camera's id comes from its public key, and the agent checks a signature on every connection
//! (the same scheme as the web camera's key).

use std::path::Path;

use ring::rand::SystemRandom;
use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};

pub struct DeviceKey {
    /// `k-` and the first 24 hex digits of the public key's SHA-256
    pub id: String,
    /// the raw public key (uncompressed point), hex
    pub public: String,
    pair: EcdsaKeyPair,
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

impl DeviceKey {
    /// The key in `file`, made there the first time.
    pub fn load(file: &Path) -> Result<DeviceKey, String> {
        let rng = SystemRandom::new();
        let pkcs8 = match std::fs::read(file) {
            Ok(b) => b,
            Err(_) => {
                let doc = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng).map_err(|_| "cannot make a key")?;
                std::fs::write(file, doc.as_ref()).map_err(|e| format!("cannot keep the key: {e}"))?;
                doc.as_ref().to_vec()
            }
        };
        let pair = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &pkcs8, &rng).map_err(|_| "the stored key is damaged")?;
        let raw = pair.public_key().as_ref();
        Ok(DeviceKey { id: format!("k-{}", &proto::hash(raw)[..24]), public: hex(raw), pair })
    }

    /// The proof for the agent's challenge: `homecam-camera:` + nonce, signed (r||s, hex).
    pub fn sign(&self, nonce: &str) -> Result<String, String> {
        let sig = self.pair.sign(&SystemRandom::new(), format!("homecam-camera:{nonce}").as_bytes()).map_err(|_| "cannot sign")?;
        Ok(hex(sig.as_ref()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{UnparsedPublicKey, ECDSA_P256_SHA256_FIXED};

    #[test]
    fn a_kept_key_signs_what_the_agent_checks() {
        let f = std::env::temp_dir().join(format!("camcore-key-{}", std::process::id()));
        let k = DeviceKey::load(&f).unwrap();
        let again = DeviceKey::load(&f).unwrap();
        assert_eq!(k.id, again.id);
        assert!(k.id.starts_with("k-") && k.id.len() == 26);
        let sig = k.sign("abc").unwrap();
        let unhex = |s: &str| (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect::<Vec<u8>>();
        assert!(UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, unhex(&k.public)).verify(b"homecam-camera:abc", &unhex(&sig)).is_ok());
        let _ = std::fs::remove_file(f);
    }
}
