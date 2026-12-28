//! TLS to the computers this camera knows, and to no other.

use std::sync::{Arc, Mutex};

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};

/// Takes the certificates it knows; when it knows none, any. Says which it saw.
#[derive(Debug)]
pub struct Pinned {
    pub(crate) known: Vec<String>,
    pub seen: Mutex<String>,
}

/// What a wrong certificate says of itself, for the camera's screen.
pub const STRANGER: &str = "another computer answers at the home's address";

impl Pinned {
    pub fn new(known: Vec<String>) -> Arc<Self> {
        Arc::new(Self {
            known,
            seen: Mutex::default(),
        })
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
    fn verify_server_cert(
        &self,
        cert: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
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
    fn verify_tls12_signature(
        &self,
        m: &[u8],
        c: &CertificateDer<'_>,
        d: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(m, c, d, &provider().signature_verification_algorithms)
    }

    fn verify_tls13_signature(
        &self,
        m: &[u8],
        c: &CertificateDer<'_>,
        d: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(m, c, d, &provider().signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        provider().signature_verification_algorithms.supported_schemes()
    }
}
