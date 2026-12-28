//! The addresses of the home computer's pages.

use std::net::{IpAddr, SocketAddr};

use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::network::lan_ip;

impl ThisComputer {
    /// This machine's address on the home network now.
    pub(crate) fn lan_ip(&self) -> IpAddr {
        lan_ip().unwrap_or(self.reach.lan_ip)
    }

    /// The addresses of its own pages (`0.0.0.0` stands for its LAN address): by its name first,
    /// when it has a certificate for it.
    pub(crate) fn lan_urls(&self) -> Vec<String> {
        let (http, https) = self.reach.serves;
        let lan = self
            .named_url()
            .into_iter()
            .chain(http.map(|a| self.url("http", a)))
            .chain(https.map(|a| self.url("https", a)));
        self.reach.public.clone().into_iter().chain(lan).collect()
    }

    /// Its HTTPS address, where a browser may use the camera: by its name (no warning) when it
    /// has a certificate for it, else by its address (self-signed: browsers warn once).
    pub(crate) fn secure_url(&self) -> Option<String> {
        self.named_url()
            .or_else(|| self.reach.serves.1.map(|a| self.url("https", a)))
    }

    /// Its HTTPS address by the home's name, with a certificate for it.
    pub(crate) fn named_url(&self) -> Option<String> {
        let port = self.reach.serves.1?.port();
        let named = self.reach.named.lock().expect("name lock");
        let (domain, certs) = named.as_ref()?;
        if !certs.has_cert() {
            return None;
        }
        Some(format!(
            "https://{}:{port}",
            crate::adapters::names::page_name::host(self.lan_ip(), domain)?
        ))
    }

    pub(crate) fn url(&self, scheme: &str, a: SocketAddr) -> String {
        let ip = if a.ip().is_unspecified() { self.lan_ip() } else { a.ip() };
        format!("{scheme}://{}", SocketAddr::new(ip, a.port()))
    }
}
