//! What the home says and hears on its own network (mDNS): the computer in charge announces the
//! home, so that phones find it with no address typed (`_homecam._tcp`); a home's computers, when
//! there are several, announce themselves to each other (`_homecam-computer._tcp`).

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use mdns_sd::{Receiver, ResolvedService, ServiceDaemon, ServiceEvent, ServiceInfo};

const HOME: &str = "_homecam._tcp.local.";
const COMPUTER: &str = "_homecam-computer._tcp.local.";

/// An announcement, taken back when dropped.
pub(super) struct Announced {
    daemon: ServiceDaemon,
    name: String,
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
pub(super) fn announce_home(home_id: &str, name: &str, computer: Option<&str>, ip: IpAddr, http: SocketAddr, https: Option<u16>) -> Option<Announced> {
    // nothing on the network can reach it
    if ip.is_loopback() || http.ip().is_loopback() {
        return None;
    }
    let mut txt = HashMap::from([("home_id".to_string(), home_id.to_string()), ("name".to_string(), name.to_string())]);
    if let Some(p) = https {
        txt.insert("https".into(), p.to_string());
    }
    let host = computer.map_or_else(|| format!("homecam-{home_id}.local."), |c| format!("homecam-{home_id}-{}.local.", &c[c.len().saturating_sub(6)..]));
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

/// `https` port of an announcement at an IPv4 address of its.
fn at(s: &ResolvedService) -> Option<SocketAddr> {
    let port = s.get_property_val_str("https")?.parse().ok()?;
    Some(SocketAddr::new(s.get_addresses_v4().into_iter().next()?.into(), port))
}

/// This computer among the home's, saying where it is and hearing where the others are.
pub(super) struct Computers {
    home_id: String,
    others: Receiver<ServiceEvent>,
    homes: Receiver<ServiceEvent>,
    home: Mutex<Option<SocketAddr>>,
    /// says goodbye when dropped
    _announced: Announced,
}

impl Computers {
    pub(super) fn start(home_id: &str, id: &str, ip: IpAddr, https: Option<SocketAddr>) -> Option<Self> {
        let port = https.filter(|a| !a.ip().is_loopback())?.port();
        let start = || -> Result<Self, mdns_sd::Error> {
            let daemon = ServiceDaemon::new()?;
            let (others, homes) = (daemon.browse(COMPUTER)?, daemon.browse(HOME)?);
            let txt = HashMap::from([("home_id".to_string(), home_id.to_string()), ("id".to_string(), id.to_string()), ("https".to_string(), port.to_string())]);
            let info = ServiceInfo::new(COMPUTER, id, &format!("homecam-{id}.local."), ip, port, txt)?;
            let name = info.get_fullname().to_string();
            daemon.register(info)?;
            Ok(Self { home_id: home_id.into(), others, homes, home: Mutex::default(), _announced: Announced { daemon, name } })
        };
        start().map_err(|e| eprintln!("homecamd: can't look for the home's other computers on the network: {e}")).ok()
    }

    /// The other computers of this home heard since the last time.
    pub(super) fn heard(&self, mut one: impl FnMut(String, SocketAddr)) {
        for e in self.others.try_iter() {
            if let ServiceEvent::ServiceResolved(s) = e {
                if s.get_property_val_str("home_id") == Some(&self.home_id) {
                    if let (Some(id), Some(at)) = (s.get_property_val_str("id"), at(&s)) {
                        one(id.to_string(), at);
                    }
                }
            }
        }
    }

    /// Where this home's page is, announced on the network.
    pub(super) fn home(&self) -> Option<SocketAddr> {
        let mut home = self.home.lock().expect("home lock");
        for e in self.homes.try_iter() {
            match e {
                ServiceEvent::ServiceResolved(s) if s.get_property_val_str("home_id") == Some(&self.home_id) => *home = at(&s).or(*home),
                _ => {}
            }
        }
        *home
    }
}

/// A home found on this network.
#[derive(Debug, PartialEq, Eq)]
pub struct Found {
    pub home_id: String,
    pub name: String,
    pub at: SocketAddr,
}

/// The homes announced on this network, looking for `t`.
pub fn find(t: Duration) -> Result<Vec<Found>, String> {
    let daemon = ServiceDaemon::new().map_err(|e| e.to_string())?;
    let rx = daemon.browse(HOME).map_err(|e| e.to_string())?;
    let (until, mut found) = (Instant::now() + t, vec![]);
    while let Ok(e) = rx.recv_deadline(until) {
        let ServiceEvent::ServiceResolved(s) = e else { continue };
        let Some(at) = at(&s) else { continue };
        let home_id = s.get_property_val_str("home_id").unwrap_or_default().to_string();
        let f = Found { name: s.get_property_val_str("name").unwrap_or(&home_id).to_string(), home_id, at };
        if !found.contains(&f) {
            found.push(f);
        }
    }
    let _ = daemon.shutdown();
    Ok(found)
}
