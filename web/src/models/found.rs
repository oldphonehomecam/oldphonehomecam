//! A home found on this network, or from a link.

use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct Found {
    pub id: String,
    pub name: String,
    /// the home computer's HTTPS address, where a browser may use the camera: by the home's
    /// name (a real certificate) when it has one
    #[serde(default)]
    pub secure: Option<String>,
    /// the same by its address (self-signed: browsers warn once), for when the name doesn't
    /// resolve (a router that blocks public names pointing to home addresses)
    #[serde(default)]
    pub secure_ip: Option<String>,
    /// one of its devices is on this device's network now (our server says so)
    #[serde(default)]
    pub here: bool,
}
