//! The certificate a browser gets.

use std::sync::{Arc, RwLock};

use rustls::server::{ClientHello, ResolvesServerCert};
use rustls::sign::CertifiedKey;
use shared::tls::Certs;

/// The certificate a browser gets: the home name's when it asked for that name and there is one,
/// else the self-signed one.
#[derive(Debug)]
pub struct ByName {
    pub own: Arc<Certs>,
    pub named: Arc<Certs>,
    /// `.<id>.<zone>`, once known
    pub suffix: RwLock<Option<String>>,
}

impl ResolvesServerCert for ByName {
    fn resolve(&self, hello: ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        let asked = hello.server_name().map(str::to_ascii_lowercase);
        let ours = self
            .suffix
            .read()
            .ok()
            .and_then(|s| s.clone())
            .is_some_and(|s| asked.as_deref().is_some_and(|a| a.ends_with(&s)));
        if ours && self.named.has_cert() {
            self.named.resolve(hello)
        } else {
            self.own.resolve(hello)
        }
    }
}
