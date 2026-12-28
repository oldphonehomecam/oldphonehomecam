//! Which computers are this camera's home. On the home network a camera sends over TLS to a
//! computer whose certificate no authority signed, so the camera remembers it: the one it first
//! joined, and the home's others as that one names them. From then on it sends to no other, and
//! never again without encryption: something else at that address gets nothing.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use serde::{Deserialize, Serialize};

/// The computers of one home, as this camera knows them.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Eq, Debug)]
pub struct Known {
    /// SHA-256 of their certificates
    pub certificates: Vec<String>,
    /// where their secure pages are
    pub port: u16,
}

fn file(dir: &Path, home_id: &str) -> PathBuf {
    dir.join(format!("home-{home_id}.json"))
}

impl Known {
    /// None: this camera hasn't been let into that home yet (or not over TLS).
    pub fn load(dir: &Path, home_id: &str) -> Option<Self> {
        let k: Self = serde_json::from_slice(&std::fs::read(file(dir, home_id)).ok()?).ok()?;
        (!k.certificates.is_empty()).then_some(k)
    }

    pub fn save(&self, dir: &Path, home_id: &str) -> std::io::Result<()> {
        crate::key::write_safely(&file(dir, home_id), &serde_json::to_vec(self).unwrap_or_default())
    }

    /// The home, which this camera is connected to, says these are all its computers.
    pub fn learn(dir: &Path, home_id: &str, certificates: Vec<String>) {
        let known = Self::load(dir, home_id).filter(|k| k.certificates.iter().any(|c| certificates.contains(c)) && k.certificates != certificates);
        if let Some(Err(e)) = known.map(|k| Self { certificates, ..k }.save(dir, home_id)) {
            eprintln!("recorder: can't remember the home's computers: {e}");
        }
    }
}

/// Takes the certificates it knows; when it knows none, any. Says which it saw.
#[derive(Debug)]
pub struct Pinned {
    known: Vec<String>,
    pub seen: Mutex<String>,
}

/// What a wrong certificate says of itself, for the camera's screen.
pub const STRANGER: &str = "another computer answers at the home's address";

impl Pinned {
    pub fn new(known: Vec<String>) -> Arc<Self> {
        Arc::new(Self { known, seen: Mutex::default() })
    }

    pub fn config(self: &Arc<Self>) -> Arc<rustls::ClientConfig> {
        let config = rustls::ClientConfig::builder_with_provider(provider())
            .with_safe_default_protocol_versions()
            .expect("ring supports the default TLS versions")
            .dangerous()
            .with_custom_certificate_verifier(self.clone())
            .with_no_client_auth();
        Arc::new(config)
    }
}

/// ring, like the home computer (aws-lc-rs would add post-quantum key exchange but a C build).
#[allow(deprecated)]
pub fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

impl ServerCertVerifier for Pinned {
    fn verify_server_cert(&self, cert: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: &ServerName<'_>, _: &[u8], _: UnixTime) -> Result<ServerCertVerified, rustls::Error> {
        let hash = domain::hash(cert);
        let ours = self.known.is_empty() || self.known.contains(&hash);
        *self.seen.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = hash;
        if ours {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General(STRANGER.into()))
        }
    }

    // that it holds the certificate's key
    fn verify_tls12_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(m, c, d, &provider().signature_verification_algorithms)
    }

    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(m, c, d, &provider().signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        provider().signature_verification_algorithms.supported_schemes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_home_is_remembered_and_others_are_not_it() {
        let dir = std::env::temp_dir().join(format!("recorder-trust-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(Known::load(&dir, "home"), None);
        let k = Known { certificates: vec!["a".into()], port: 8767 };
        k.save(&dir, "home").unwrap();
        assert_eq!((Known::load(&dir, "home"), Known::load(&dir, "cabin")), (Some(k), None));
        // a spare joined; and a list without the one it knows isn't its home's
        let has = || Known::load(&dir, "home").unwrap().certificates;
        Known::learn(&dir, "home", vec!["a".into(), "b".into()]);
        Known::learn(&dir, "home", vec!["x".into()]);
        assert_eq!(has(), ["a", "b"]);
        let _ = std::fs::remove_dir_all(&dir);

        let check = |p: &Pinned, cert: &[u8]| p.verify_server_cert(&CertificateDer::from(cert.to_vec()), &[], &ServerName::try_from("10.0.0.1").unwrap(), &[], UnixTime::now()).is_ok();
        let first = Pinned::new(vec![]);
        assert!(check(&first, b"ours"));
        let after = Pinned::new(vec![first.seen.lock().unwrap().clone()]);
        assert!(check(&after, b"ours") && !check(&after, b"theirs"));
    }
}
