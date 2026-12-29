//! The home computer's settings.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

/// Whose computer this is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Join {
    /// its own home's: the first one
    Own,
    /// it joins the home of its home found on this network
    Found,
    /// it joins the home whose HTTPS page is here
    At(SocketAddr),
}

/// How long things take; tests use shorter ones.
#[derive(Clone, Copy, Debug)]
pub struct Times {
    /// between two signs of life
    pub beat: Duration,
    /// without any, a computer counts as gone
    pub dead: Duration,
    /// how long one that just started waits to hear from the others, and a lesser one for a better
    pub patience: Duration,
}

impl Default for Times {
    fn default() -> Self {
        Self {
            beat: Duration::from_secs(5),
            dead: Duration::from_secs(30),
            patience: Duration::from_secs(10),
        }
    }
}

pub struct Config {
    /// the home folder (may be a network share, with `index` elsewhere)
    pub store: PathBuf,
    /// the index, when not in the folder (a folder on a network share)
    pub index: Option<PathBuf>,
    pub home_id: String,
    /// the server, `https://host[:port]` (or `http://` for local tests), and the home computer's token;
    /// without one the home computer serves the LAN only
    pub cloud: Option<(String, String)>,
    /// the cloud server's 64-hex Ed25519 public key (from `./install.sh link`), for "Log in with your account"
    pub cloud_signing_key: Option<String>,
    /// extra CA certificate (PEM) to trust for the server, for tests
    pub ca: Option<PathBuf>,
    /// serve the web app's viewer on the LAN over plain HTTP here (no camera mode: browsers
    /// allow cameras only on HTTPS pages)
    pub http: Option<SocketAddr>,
    /// the same over HTTPS: lets browsers on the LAN be cameras (they allow cameras only on
    /// HTTPS pages); self-signed, plus the home name's real certificate with `names`
    pub https: Option<SocketAddr>,
    pub web: Option<PathBuf>,
    /// the names server (ours, `https://host`) that gives the home a name for a real certificate
    pub names: Option<String>,
    /// an address of this home outside its network, `https://host[:port]` with a real certificate
    /// (a reverse proxy in front of it): cameras that joined through the server try it first. Its
    /// connections then come from the proxy, and `X-Forwarded-For` says who connects
    pub public: Option<String>,
    /// the ACME directory for that certificate (Let's Encrypt), and an extra root for tests
    pub acme: (String, Option<PathBuf>),
    pub join: Join,
    pub times: Times,
}
