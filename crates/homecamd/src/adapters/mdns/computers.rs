//! A home's computers, when there are several, announce themselves to each other (`_homecam-computer._tcp`).

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;

use mdns_sd::{Receiver, ResolvedService, ServiceDaemon, ServiceEvent, ServiceInfo};

use crate::adapters::mdns::announce::{Announced, HOME};

pub(crate) const COMPUTER: &str = "_homecam-computer._tcp.local.";

/// `https` port of an announcement at an IPv4 address of its.
pub(crate) fn at(s: &ResolvedService) -> Option<SocketAddr> {
    let port = s.get_property_val_str("https")?.parse().ok()?;
    Some(SocketAddr::new(s.get_addresses_v4().into_iter().next()?.into(), port))
}

/// This computer among the home's, saying where it is and hearing where the others are.
pub(crate) struct Computers {
    pub(crate) home_id: String,
    pub(crate) others: Receiver<ServiceEvent>,
    pub(crate) homes: Receiver<ServiceEvent>,
    pub(crate) home: Mutex<Option<SocketAddr>>,
    /// says goodbye when dropped
    pub(crate) _announced: Announced,
}

impl Computers {
    pub(crate) fn start(home_id: &str, id: &str, ip: IpAddr, https: Option<SocketAddr>) -> Option<Self> {
        let port = https.filter(|a| !a.ip().is_loopback())?.port();
        let start = || -> Result<Self, mdns_sd::Error> {
            let daemon = ServiceDaemon::new()?;
            let (others, homes) = (daemon.browse(COMPUTER)?, daemon.browse(HOME)?);
            let txt = HashMap::from([
                ("home_id".to_string(), home_id.to_string()),
                ("id".to_string(), id.to_string()),
                ("https".to_string(), port.to_string()),
            ]);
            let info = ServiceInfo::new(COMPUTER, id, &format!("homecam-{id}.local."), ip, port, txt)?;
            let name = info.get_fullname().to_string();
            daemon.register(info)?;
            Ok(Self {
                home_id: home_id.into(),
                others,
                homes,
                home: Mutex::default(),
                _announced: Announced { daemon, name },
            })
        };
        start()
            .map_err(|e| eprintln!("homecamd: can't look for the home's other computers on the network: {e}"))
            .ok()
    }

    /// The other computers of this home heard since the last time.
    pub(crate) fn heard(&self, mut one: impl FnMut(String, SocketAddr)) {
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
    pub(crate) fn home(&self) -> Option<SocketAddr> {
        let mut home = self.home.lock().expect("home lock");
        for e in self.homes.try_iter() {
            match e {
                ServiceEvent::ServiceResolved(s) if s.get_property_val_str("home_id") == Some(&self.home_id) => {
                    *home = at(&s).or(*home);
                }
                _ => {}
            }
        }
        *home
    }
}
