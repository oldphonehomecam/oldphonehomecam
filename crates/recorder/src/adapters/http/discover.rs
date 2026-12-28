//! Which home a computer serves, and the home's other computers.

use crate::adapters::http::ask::ask;
use crate::models::endpoint::endpoint;

/// The home a home computer serves.
pub struct Found {
    pub home_id: String,
    pub name: String,
    /// its secure address by name (`https://<name>:port`, a real certificate), when it has one
    pub secure: Option<String>,
}

/// The port of the secure page of the computer at `computer`, if it has one.
pub(crate) fn secure_port(computer: &str) -> Result<Option<u16>, String> {
    let list = ask(computer, "POST /api/discover", "{}")?;
    Ok(list[0]["secure_ip"]
        .as_str()
        .and_then(|u| u.rsplit_once(':')?.1.parse().ok()))
}

/// The home a home computer serves.
pub fn discover(computer: &str) -> Result<Found, String> {
    let list = ask(computer, "POST /api/discover", "{}")?;
    let first = &list[0];
    // by name only: by address it is self-signed, which the camera refuses
    let secure = first["secure"].as_str().filter(|u| {
        endpoint(u).is_ok_and(|e| e.tls.as_deref().is_some_and(|h| h.parse::<std::net::IpAddr>().is_err()))
    });
    match (first["id"].as_str(), first["name"].as_str()) {
        (Some(id), Some(name)) => Ok(Found {
            home_id: id.into(),
            name: name.into(),
            secure: secure.map(Into::into),
        }),
        _ => Err("this address isn't a home computer's".into()),
    }
}

/// The plain pages of the home's computers that home computer knows of, the one in charge first; none
/// while the home has one computer.
pub fn computers(computer: &str) -> Result<Vec<String>, String> {
    let v = ask(computer, "GET /api/computers", "")?;
    Ok(v["urls"].as_array().map_or_default(|a| {
        a.iter()
            .filter_map(|u| u.as_str())
            .filter(|u| u.starts_with("http://"))
            .map(String::from)
            .collect()
    }))
}
