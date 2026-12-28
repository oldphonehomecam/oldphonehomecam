//! Where a home computer is: its address, taken apart.

/// An address of the home computer (`http://host:port` or `https://<name>:port`), or a direct
/// cloud server camera endpoint (`https://api.oldphonehomecam.com/ws/camera?home_id=<id>`).
pub(crate) struct Endpoint {
    /// host:port to connect to
    pub(crate) hp: String,
    /// authority for the WebSocket URL / HTTP `Host` header (omits default `:443` / `:80`)
    pub(crate) authority: String,
    /// the name the certificate must carry, for `https` / `wss`
    pub(crate) tls: Option<String>,
    /// WebSocket path (defaults to `/ws/view` for LAN home computers, or `/ws/camera?home_id=...` for cloud)
    pub(crate) path: String,
}

impl Endpoint {
    pub(crate) fn host(&self) -> &str {
        self.hp.rsplit_once(':').map_or(&self.hp, |(h, _)| h)
    }

    pub(crate) fn url(&self, path: &str) -> String {
        format!(
            "{}://{}{path}",
            if self.tls.is_some() { "wss" } else { "ws" },
            self.authority
        )
    }
}

pub(crate) fn endpoint(computer: &str) -> Result<Endpoint, String> {
    let a = computer.trim();
    let (secure, rest) = if let Some(r) = a.strip_prefix("https://").or_else(|| a.strip_prefix("wss://")) {
        (true, r)
    } else if let Some(r) = a.strip_prefix("http://").or_else(|| a.strip_prefix("ws://")) {
        (false, r)
    } else {
        (false, a)
    };
    let (host_port, raw_path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let path = match raw_path.trim_end_matches('/') {
        "" => "/ws/view".to_string(),
        p if p.starts_with("/ws/") => p.to_string(),
        _ => return Err("the home's address looks like http://192.168.1.10:8766".into()),
    };
    if host_port.is_empty() || host_port.contains("://") {
        return Err("the home's address looks like http://192.168.1.10:8766".into());
    }
    let hp = if host_port.contains(':') {
        host_port.to_string()
    } else {
        format!("{host_port}:{}", if secure { 443 } else { 80 })
    };
    let authority = host_port.to_string();
    let tls = secure.then(|| hp.rsplit_once(':').map_or(hp.as_str(), |(h, _)| h).to_string());
    Ok(Endpoint {
        hp,
        authority,
        tls,
        path,
    })
}
