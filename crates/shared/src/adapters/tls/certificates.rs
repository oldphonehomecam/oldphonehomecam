//! The certificate a program serves now, changed while it runs, and the answers its CA asks for.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::server::{ClientHello, ResolvesServerCert};
use rustls::sign::CertifiedKey;

use crate::models::error::Error;

#[derive(Debug, Default)]
pub struct Certs {
    pub(crate) current: RwLock<Option<Arc<CertifiedKey>>>,
    /// HTTP-01 challenge token -> key authorization, served at /.well-known/acme-challenge/
    pub challenges: Mutex<HashMap<String, String>>,
}

impl ResolvesServerCert for Certs {
    fn resolve(&self, _hello: ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        self.current.read().ok()?.clone()
    }
}

impl Certs {
    pub fn install(&self, cert_pem: &[u8], key_pem: &[u8]) -> Result<(), Error> {
        let chain: Vec<CertificateDer<'static>> = CertificateDer::pem_slice_iter(cert_pem).collect::<Result<_, _>>()?;
        if chain.is_empty() {
            return Err("no certificate in PEM".into());
        }
        let key = PrivateKeyDer::from_pem_slice(key_pem)?;
        let signer = rustls::crypto::ring::sign::any_supported_type(&key)?;
        *self.current.write().expect("cert lock") = Some(Arc::new(CertifiedKey::new(chain, signer)));
        Ok(())
    }

    pub fn has_cert(&self) -> bool {
        self.current.read().is_ok_and(|c| c.is_some())
    }
}
