//! The home computer's own certificate, for its pages by address.

use std::path::Path;
use std::sync::Arc;

use crate::adapters::tls::certificates::Certs;
use crate::models::error::Error;

/// A self-signed certificate for this machine on the home network (its address, its host name,
/// `<host>.local`, localhost), made once and kept in `dir`. Browsers warn about it once.
pub fn self_signed(dir: &Path, ip: std::net::IpAddr) -> Result<Arc<Certs>, Error> {
    let (crt, key) = (dir.join("computer-tls.crt"), dir.join("computer-tls.key"));
    if !crt.exists() || !key.exists() {
        let host = platform::host_name().unwrap_or_default();
        let mut names = vec!["localhost".to_string(), ip.to_string()];
        if !host.is_empty() {
            names.push(host.clone());
            names.push(format!("{host}.local"));
        }
        let c = rcgen::generate_simple_self_signed(names)?;
        std::fs::write(&crt, c.cert.pem())?;
        platform::write_private(&key, c.signing_key.serialize_pem().as_bytes())?;
    }
    let certs = Arc::new(Certs::default());
    certs.install(&std::fs::read(&crt)?, &std::fs::read(&key)?)?;
    Ok(certs)
}
