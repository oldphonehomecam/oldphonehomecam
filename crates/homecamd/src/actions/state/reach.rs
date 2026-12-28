//! Where this computer can be reached: on the home network, from outside, and by the home's name.

use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};

use tokio::sync::Notify;

pub(crate) struct Reach {
    pub(crate) lan_ip: IpAddr,
    /// where it serves the app on the LAN: plain HTTP, HTTPS
    pub(crate) serves: (Option<SocketAddr>, Option<SocketAddr>),
    /// its address outside the home network (`Config::public`)
    pub(crate) public: Option<String>,
    /// the home's name (`<id>.<zone>`) and its certificate, once it has one (`names.rs`)
    pub(crate) named: Mutex<Option<(String, Arc<shared::tls::Certs>)>>,
    /// the home got another name: say it on the network
    pub(crate) renamed: Notify,
}

impl Reach {
    pub(crate) fn new(
        lan_ip: IpAddr,
        serves: (Option<SocketAddr>, Option<SocketAddr>),
        public: Option<String>,
    ) -> Self {
        Self {
            lan_ip,
            serves,
            public,
            named: Mutex::default(),
            renamed: Notify::new(),
        }
    }
}
