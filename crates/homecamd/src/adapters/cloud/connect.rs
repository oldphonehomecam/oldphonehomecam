//! The way to the server: its address, whom to trust, and what goes out.

use bytes::Bytes;
use shared::Error;

/// What the link to the server carries out.
pub(crate) enum LinkOut {
    Text(String),
    Bin(Bytes),
}

pub(crate) fn client_tls(ca: Option<&std::path::Path>) -> Result<rustls::ClientConfig, Error> {
    use rustls::pki_types::pem::PemObject;
    let mut roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    if let Some(ca) = ca {
        for c in rustls::pki_types::CertificateDer::pem_file_iter(ca)? {
            roots.add(c?)?;
        }
    }
    Ok(rustls::ClientConfig::builder_with_provider(shared::tls::provider())
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth())
}

pub(crate) fn ws_url(server: &str, path: &str) -> String {
    let s = server.trim_end_matches('/');
    let s = s
        .strip_prefix("https://")
        .map(|r| format!("wss://{r}"))
        .or_else(|| s.strip_prefix("http://").map(|r| format!("ws://{r}")))
        .unwrap_or_else(|| s.to_string());
    format!("{s}{path}")
}
