//! The homes announced on this network.

use std::net::SocketAddr;
use std::time::{Duration, Instant};

use mdns_sd::{ServiceDaemon, ServiceEvent};

use crate::adapters::mdns::announce::HOME;
use crate::adapters::mdns::computers::at;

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
        let f = Found {
            name: s.get_property_val_str("name").unwrap_or(&home_id).to_string(),
            home_id,
            at,
        };
        if !found.contains(&f) {
            found.push(f);
        }
    }
    let _ = daemon.shutdown();
    Ok(found)
}
