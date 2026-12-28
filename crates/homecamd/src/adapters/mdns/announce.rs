//! The computer in charge announces the home, so that phones find it with no address typed (`_homecam._tcp`).

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use mdns_sd::{ServiceDaemon, ServiceInfo};

pub(crate) const HOME: &str = "_homecam._tcp.local.";

/// An announcement, taken back when dropped.
pub(crate) struct Announced {
    pub(crate) daemon: ServiceDaemon,
    pub(crate) name: String,
}

impl Drop for Announced {
    fn drop(&mut self) {
        // a goodbye, so that phones don't go on trying this computer
        if let Ok(done) = self.daemon.unregister(&self.name) {
            let _ = done.recv_timeout(Duration::from_millis(500));
        }
        let _ = self.daemon.shutdown();
    }
}

/// Say that this home is here: its name, id and its page's ports. `computer`: this computer's id,
/// when the home has several (each needs its own host name).
pub(crate) fn announce_home(
    home_id: &str,
    name: &str,
    computer: Option<&str>,
    ip: IpAddr,
    http: SocketAddr,
    https: Option<u16>,
) -> Option<Announced> {
    // nothing on the network can reach it
    if ip.is_loopback() || http.ip().is_loopback() {
        return None;
    }
    let mut txt = HashMap::from([
        ("home_id".to_string(), home_id.to_string()),
        ("name".to_string(), name.to_string()),
    ]);
    if let Some(p) = https {
        txt.insert("https".into(), p.to_string());
    }
    let host = computer.map_or_else(
        || format!("homecam-{home_id}.local."),
        |c| format!("homecam-{home_id}-{}.local.", &c[c.len().saturating_sub(6)..]),
    );
    let shown = ServiceDaemon::new().and_then(|daemon| {
        let info = ServiceInfo::new(HOME, name, &host, ip, http.port(), txt)?;
        let name = info.get_fullname().to_string();
        daemon.register(info)?;
        Ok(Announced { daemon, name })
    });
    match shown {
        Ok(d) => {
            eprintln!("homecamd: announced on the home network as {name:?} (mDNS _homecam._tcp)");
            Some(d)
        }
        Err(e) => {
            eprintln!("homecamd: can't announce on the home network (phones need its address typed): {e}");
            None
        }
    }
}
