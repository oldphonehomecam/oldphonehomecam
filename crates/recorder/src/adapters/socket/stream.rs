//! A connection to the home computer, encrypted or not.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

use crate::adapters::socket::pinned::{provider, Pinned};
use crate::models::endpoint::Endpoint;

/// A connection to the home computer: plain on the home's network, or TLS to its secure name.
pub(crate) enum Stream {
    Plain(TcpStream),
    Tls(Box<rustls::StreamOwned<rustls::ClientConnection, TcpStream>>),
}

impl Stream {
    pub(crate) fn tcp(&self) -> &TcpStream {
        match self {
            Self::Plain(s) => s,
            Self::Tls(s) => &s.sock,
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(s) => s.read(buf),
            Self::Tls(s) => s.read(buf),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(s) => s.write(buf),
            Self::Tls(s) => s.write(buf),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::Plain(s) => s.flush(),
            Self::Tls(s) => s.flush(),
        }
    }
}

/// The TLS settings, made once: the public roots (Let's Encrypt signs the homes' names).
fn tls_config() -> Arc<rustls::ClientConfig> {
    static CONFIG: std::sync::OnceLock<Arc<rustls::ClientConfig>> = std::sync::OnceLock::new();
    CONFIG
        .get_or_init(|| {
            let roots = rustls::RootCertStore {
                roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
            };
            let config = rustls::ClientConfig::builder_with_provider(provider())
                .with_safe_default_protocol_versions()
                .expect("ring supports the default TLS versions")
                .with_root_certificates(roots)
                .with_no_client_auth();
            Arc::new(config)
        })
        .clone()
}

/// `home`: it must be one of these computers; else its certificate must carry its name.
pub(crate) fn connect(e: &Endpoint, home: Option<&Arc<Pinned>>) -> Result<Stream, String> {
    let hp = &e.hp;
    let addr = hp
        .to_socket_addrs()
        .map_err(|err| format!("{hp}: {err}"))?
        .next()
        .ok_or_else(|| format!("{hp}: no address"))?;
    let s = TcpStream::connect_timeout(&addr, Duration::from_secs(5)).map_err(|err| format!("{hp}: {err}"))?;
    s.set_read_timeout(Some(Duration::from_secs(10))).ok();
    s.set_write_timeout(Some(Duration::from_secs(20))).ok();
    let Some(name) = &e.tls else {
        return Ok(Stream::Plain(s));
    };
    let server = rustls::pki_types::ServerName::try_from(name.clone()).map_err(|err| format!("{name}: {err}"))?;
    let conn = rustls::ClientConnection::new(home.map_or_else(tls_config, Pinned::config), server)
        .map_err(|err| format!("{name}: {err}"))?;
    let mut tls = rustls::StreamOwned::new(conn, s);
    // the handshake now, so a wrong certificate fails here, clearly
    while tls.conn.is_handshaking() {
        tls.conn
            .complete_io(&mut tls.sock)
            .map_err(|err| format!("{name}: {err}"))?;
    }
    Ok(Stream::Tls(Box::new(tls)))
}
