//! The home's name (docs/ARCHITECTURE.md, Moving the bytes): a real certificate for its HTTPS
//! page, so a browser camera opens it with no warning.
//!
//! The agent asks the names server (`NAMES_SERVER`, ours) once for an id, kept in
//! `<store>/name.json`. It gets a certificate for `*.<id>.<zone>` from Let's Encrypt, proving it
//! with a TXT that server answers, and renews it every 60 days. Its page is then
//! `https://<its address with dashes>.<id>.<zone>:<port>`: the names server reads the address
//! back from the name. Browsers that open it by its address still get the self-signed one.

use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use rustls::server::{ClientHello, ResolvesServerCert};
use rustls::sign::CertifiedKey;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::agent::Agent;
use crate::common::acme::{Acme, Certs, SetTxt};

type Error = Box<dyn std::error::Error + Send + Sync>;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Name {
    pub id: String,
    pub secret: String,
    /// e.g. `home.example.com`
    pub zone: String,
}

impl Name {
    /// `<id>.<zone>`: what every page name of this home ends with.
    pub fn domain(&self) -> String {
        format!("{}.{}", self.id, self.zone)
    }
}

/// This home's page name at `ip` (IPv4 only), under `domain`.
pub fn host(ip: IpAddr, domain: &str) -> Option<String> {
    match ip {
        IpAddr::V4(v4) if !v4.is_loopback() => Some(format!("{}.{domain}", v4.to_string().replace('.', "-"))),
        _ => None,
    }
}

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
        let ours = self.suffix.read().ok().and_then(|s| s.clone()).is_some_and(|s| asked.as_deref().is_some_and(|a| a.ends_with(&s)));
        if ours && self.named.has_cert() {
            self.named.resolve(hello)
        } else {
            self.own.resolve(hello)
        }
    }
}

/// Where the ACME CA is: Let's Encrypt, or `ACME_DIRECTORY` (with `ACME_ROOT`) for tests.
#[derive(Clone)]
pub struct Ca {
    pub directory: String,
    pub root: Option<PathBuf>,
}

/// Get the home's name (once), then keep its certificate. Retries every hour while the names
/// server can't be reached. Runs forever.
pub async fn keep(agent: Arc<Agent>, server: String, server_ca: Option<PathBuf>, ca: Ca, dir: PathBuf, by_name: Arc<ByName>) {
    let name = loop {
        match name(&server, &dir, server_ca.as_deref()).await {
            Ok(n) => break n,
            Err(e) => {
                eprintln!("homecamd: no home name yet ({e}); browsers warn once on the HTTPS page; trying again in an hour");
                tokio::time::sleep(Duration::from_secs(3600)).await;
            }
        }
    };
    let domain = name.domain();
    *by_name.suffix.write().expect("name lock") = Some(format!(".{domain}"));
    *agent.named.lock().expect("name lock") = Some((domain.clone(), by_name.named.clone()));
    eprintln!("homecamd: this home's name is *.{domain}");
    let acme = Acme { domains: vec![format!("*.{domain}")], email: None, directory: ca.directory, root: ca.root, dir: dir.join("name-cert"), dns: Some(set_txt(server, name, server_ca)) };
    acme.run(by_name.named.clone()).await;
}

/// The home's name: kept in `dir/name.json`, else a new one from the names server.
async fn name(server: &str, dir: &Path, ca: Option<&Path>) -> Result<Name, Error> {
    let f = dir.join("name.json");
    if let Ok(n) = std::fs::read(&f).map_err(Error::from).and_then(|b| serde_json::from_slice::<Name>(&b).map_err(Error::from)) {
        return Ok(n);
    }
    let n: Name = serde_json::from_str(&post(server, "/api/names", "{}", ca).await?)?;
    if !crate::common::valid_name_id(&n.id) || n.zone.is_empty() {
        return Err(format!("the names server gave an unusable name: {n:?}").into());
    }
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut w = std::fs::OpenOptions::new().create(true).write(true).truncate(true).mode(0o600).open(&f)?;
        w.write_all(&serde_json::to_vec(&n)?)?;
    }
    Ok(n)
}

fn set_txt(server: String, name: Name, ca: Option<PathBuf>) -> SetTxt {
    Arc::new(move |value| {
        let (server, ca) = (server.clone(), ca.clone());
        let body = serde_json::json!({ "id": name.id, "secret": name.secret, "value": value }).to_string();
        Box::pin(async move { post(&server, "/api/names/txt", &body, ca.as_deref()).await.map(|_| ()) })
    })
}

/// POST JSON to the names server (`https://host[:port]`, or `http://` for tests); the body of a
/// 200 answer.
async fn post(server: &str, path: &str, body: &str, ca: Option<&Path>) -> Result<String, Error> {
    let (tls, rest) = match server.trim_end_matches('/').split_once("://") {
        Some(("https", r)) => (true, r.to_string()),
        Some(("http", r)) => (false, r.to_string()),
        _ => return Err(format!("names server {server:?}: use https://host").into()),
    };
    let host = rest.rsplit_once(':').map_or(rest.as_str(), |(h, _)| h).to_string();
    let addr = if rest.contains(':') { rest.clone() } else { format!("{rest}:{}", if tls { 443 } else { 80 }) };
    let req = format!("POST {path} HTTP/1.1\r\nHost: {rest}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    let tcp = tokio::time::timeout(Duration::from_secs(10), tokio::net::TcpStream::connect(&addr)).await??;
    let mut raw = vec![];
    let io = async {
        if tls {
            let cfg = Arc::new(super::link::client_tls(ca)?);
            let mut s = tokio_rustls::TlsConnector::from(cfg).connect(rustls::pki_types::ServerName::try_from(host.clone())?, tcp).await?;
            s.write_all(req.as_bytes()).await?;
            s.read_to_end(&mut raw).await?;
        } else {
            let mut s = tcp;
            s.write_all(req.as_bytes()).await?;
            s.read_to_end(&mut raw).await?;
        }
        Ok::<_, Error>(())
    };
    tokio::time::timeout(Duration::from_secs(30), io).await??;
    let text = String::from_utf8_lossy(&raw);
    let (head, body) = text.split_once("\r\n\r\n").ok_or("the names server's answer has no body")?;
    let status = head.split_whitespace().nth(1).unwrap_or("");
    let body = if head.to_ascii_lowercase().contains("transfer-encoding: chunked") { unchunk(body) } else { body.to_string() };
    if status != "200" {
        return Err(format!("the names server said {status}: {}", body.trim()).into());
    }
    Ok(body)
}

/// A chunked body as one.
fn unchunk(mut b: &str) -> String {
    let mut out = String::new();
    while let Some((size, rest)) = b.split_once("\r\n") {
        let n = usize::from_str_radix(size.trim(), 16).unwrap_or(0);
        if n == 0 || rest.len() < n {
            break;
        }
        out.push_str(&rest[..n]);
        b = rest[n..].trim_start_matches("\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_name_carries_the_address() {
        assert_eq!(host("192.168.1.194".parse().unwrap(), "k7f3ab9q.home.example.com").as_deref(), Some("192-168-1-194.k7f3ab9q.home.example.com"));
        assert_eq!(host("127.0.0.1".parse().unwrap(), "x.example.com"), None);
        assert_eq!(host("fd00::1".parse().unwrap(), "x.example.com"), None);
    }

    #[test]
    fn chunked_bodies_join() {
        assert_eq!(unchunk("2\r\nok\r\n3\r\n!!!\r\n0\r\n\r\n"), "ok!!!");
    }
}
