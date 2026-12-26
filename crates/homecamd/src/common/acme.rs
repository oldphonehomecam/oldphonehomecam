//! TLS: certificates from files, or from an ACME CA (Let's Encrypt), renewed after 60 days: the
//! server's with the HTTP-01 check served on port 80, an agent's home name with the DNS-01 check
//! (a TXT its server answers); the agent's self-signed one; and serving an app over TLS.

use std::collections::HashMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

use instant_acme::{Account, AccountCredentials, AuthorizationStatus, ChallengeType, Identifier, NewAccount, NewOrder, OrderStatus, RetryPolicy};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::server::{ClientHello, ResolvesServerCert};
use rustls::sign::CertifiedKey;

use crate::common::unix;

type Error = Box<dyn std::error::Error + Send + Sync>;

#[derive(Debug, Default)]
pub struct Certs {
    current: RwLock<Option<Arc<CertifiedKey>>>,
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

/// A self-signed certificate for this machine on the home network (its address, its host name,
/// `<host>.local`, localhost), made once and kept in `dir`. Browsers warn about it once.
pub fn self_signed(dir: &Path, ip: std::net::IpAddr) -> Result<Arc<Certs>, Error> {
    let (crt, key) = (dir.join("agent-tls.crt"), dir.join("agent-tls.key"));
    if !crt.exists() || !key.exists() {
        let host = std::fs::read_to_string("/etc/hostname").map_or_else(|_| String::new(), |h| h.trim().to_string());
        let mut names = vec!["localhost".to_string(), ip.to_string()];
        if !host.is_empty() {
            names.push(host.clone());
            names.push(format!("{host}.local"));
        }
        let c = rcgen::generate_simple_self_signed(names)?;
        std::fs::write(&crt, c.cert.pem())?;
        std::fs::write(&key, c.signing_key.serialize_pem())?;
        std::fs::set_permissions(&key, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    }
    let certs = Arc::new(Certs::default());
    certs.install(&std::fs::read(&crt)?, &std::fs::read(&key)?)?;
    Ok(certs)
}

/// The TLS crypto provider (ring; aws-lc-rs would add post-quantum key exchange but a C build).
#[allow(deprecated)]
pub fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

pub fn server_config(certs: Arc<dyn ResolvesServerCert>) -> Arc<rustls::ServerConfig> {
    let mut c =
        rustls::ServerConfig::builder_with_provider(provider()).with_safe_default_protocol_versions().expect("ring supports the default versions").with_no_client_auth().with_cert_resolver(certs);
    c.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Arc::new(c)
}

/// Sets (a value) or clears (none) the TXT `_acme-challenge.<name>` for the DNS-01 check.
pub type SetTxt = Arc<dyn Fn(Option<String>) -> Pin<Box<dyn Future<Output = Result<(), Error>> + Send>> + Send + Sync>;

pub struct Acme {
    pub domains: Vec<String>,
    pub email: Option<String>,
    /// ACME directory URL (default: Let's Encrypt production)
    pub directory: String,
    /// extra root CA for the ACME server itself (tests with Pebble)
    pub root: Option<PathBuf>,
    /// where the account, key and certificate are kept
    pub dir: PathBuf,
    /// prove the names with DNS-01 through this, instead of HTTP-01 on port 80
    pub dns: Option<SetTxt>,
}

impl Acme {
    /// Keep a valid certificate installed: load the saved one, and order a new one when there is
    /// none or it is 60 days old. Runs forever.
    pub async fn run(self, certs: Arc<Certs>) {
        let (cert, key, issued) = (self.dir.join("cert.pem"), self.dir.join("key.pem"), self.dir.join("issued"));
        loop {
            let age = std::fs::read_to_string(&issued).ok().and_then(|s| s.trim().parse::<u64>().ok()).map(|t| unix().saturating_sub(t));
            if let (Some(age), Ok(c), Ok(k)) = (age, std::fs::read(&cert), std::fs::read(&key)) {
                if !certs.has_cert() {
                    if let Err(e) = certs.install(&c, &k) {
                        eprintln!("homecamd: saved certificate unusable: {e}");
                    }
                }
                let renew_in = (60 * 86400u64).saturating_sub(age);
                if renew_in > 0 && certs.has_cert() {
                    tokio::time::sleep(Duration::from_secs(renew_in.min(86400))).await;
                    continue;
                }
            }
            match self.order(&certs).await {
                Ok((c, k)) => {
                    let saved = std::fs::create_dir_all(&self.dir)
                        .and_then(|()| write_private(&key, k.as_bytes()))
                        .and_then(|()| std::fs::write(&cert, c.as_bytes()))
                        .and_then(|()| std::fs::write(&issued, unix().to_string()));
                    if let Err(e) = saved {
                        eprintln!("homecamd: certificate not saved: {e}");
                    }
                    match certs.install(c.as_bytes(), k.as_bytes()) {
                        Ok(()) => eprintln!("homecamd: certificate issued for {}", self.domains.join(", ")),
                        Err(e) => eprintln!("homecamd: issued certificate unusable: {e}"),
                    }
                }
                Err(e) => {
                    eprintln!("homecamd: certificate order failed ({e}); retrying in an hour");
                    tokio::time::sleep(Duration::from_secs(3600)).await;
                }
            }
        }
    }

    async fn account(&self) -> Result<Account, Error> {
        let builder = || match &self.root {
            Some(r) => Account::builder_with_root(r),
            None => Account::builder(),
        };
        let creds = self.dir.join("account.json");
        if let Ok(j) = std::fs::read(&creds) {
            let c: AccountCredentials = serde_json::from_slice(&j)?;
            return Ok(builder()?.from_credentials(c).await?);
        }
        let contact = self.email.as_ref().map(|e| format!("mailto:{e}"));
        let contacts: Vec<&str> = contact.iter().map(String::as_str).collect();
        let (account, c) = builder()?.create(&NewAccount { contact: &contacts, terms_of_service_agreed: true, only_return_existing: false }, self.directory.clone(), None).await?;
        std::fs::create_dir_all(&self.dir)?;
        write_private(&creds, &serde_json::to_vec(&c)?)?;
        Ok(account)
    }

    async fn order(&self, certs: &Certs) -> Result<(String, String), Error> {
        let account = self.account().await?;
        let ids: Vec<Identifier> = self.domains.iter().map(|d| Identifier::Dns(d.clone())).collect();
        let mut order = account.new_order(&NewOrder::new(&ids)).await?;
        let mut tokens = vec![];
        let mut auths = order.authorizations();
        while let Some(a) = auths.next().await {
            let mut a = a?;
            if a.status == AuthorizationStatus::Valid {
                continue;
            }
            if let Some(set) = &self.dns {
                let mut ch = a.challenge(ChallengeType::Dns01).ok_or("the CA offers no DNS-01 challenge")?;
                set(Some(ch.key_authorization().dns_value())).await?;
                ch.set_ready().await?;
            } else {
                let mut ch = a.challenge(ChallengeType::Http01).ok_or("the CA offers no HTTP-01 challenge")?;
                certs.challenges.lock().expect("challenge lock").insert(ch.token.clone(), ch.key_authorization().as_str().to_string());
                tokens.push(ch.token.clone());
                ch.set_ready().await?;
            }
        }
        let status = order.poll_ready(&RetryPolicy::default()).await;
        for t in &tokens {
            certs.challenges.lock().expect("challenge lock").remove(t);
        }
        if let Some(set) = &self.dns {
            let _ = set(None).await;
        }
        match status? {
            OrderStatus::Ready => {}
            s => return Err(format!("order not ready: {s:?}").into()),
        }
        let key = order.finalize().await?;
        let chain = order.poll_certificate(&RetryPolicy::default()).await?;
        Ok((chain, key))
    }
}

pub fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new().create(true).write(true).truncate(true).mode(0o600).open(path)?;
    f.write_all(bytes)?;
    // whole, also after a power cut
    f.sync_all()
}

/// Serve `app` over TLS on `listener` (HTTP/2 and 1.1), with each request's peer address.
pub async fn serve_tls(listener: tokio::net::TcpListener, tls: Arc<rustls::ServerConfig>, app: axum::Router) -> std::io::Result<()> {
    let tls = tokio_rustls::TlsAcceptor::from(tls);
    loop {
        let Ok((tcp, peer)) = listener.accept().await else { continue };
        let (tls, app) = (tls.clone(), app.clone());
        tokio::spawn(async move {
            let Ok(Ok(stream)) = tokio::time::timeout(Duration::from_secs(10), tls.accept(tcp)).await else { return };
            let svc = tower::ServiceExt::map_request(app, move |mut r: hyper::Request<hyper::body::Incoming>| {
                r.extensions_mut().insert(axum::extract::ConnectInfo(peer));
                r
            });
            let svc = hyper_util::service::TowerToHyperService::new(svc);
            let _ = hyper_util::server::conn::auto::Builder::new(hyper_util::rt::TokioExecutor::new()).serve_connection_with_upgrades(hyper_util::rt::TokioIo::new(stream), svc).await;
        });
    }
}
