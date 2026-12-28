//! Connects to one of the home's computers: with encryption wherever the home can.

use std::path::Path;

use crate::adapters::files::known_home::Known;
use crate::adapters::http::discover::secure_port;
use crate::adapters::socket::pinned::Pinned;
use crate::adapters::socket::stream::{connect, Stream};
use crate::models::endpoint::{endpoint, Endpoint};

/// Is it plain HTTP over a network? (To this same machine there is nothing to listen in on.)
pub(super) fn in_the_open(e: &Endpoint) -> bool {
    let host = e.host();
    let here = host == "localhost" || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback());
    e.tls.is_none() && e.path == "/ws/view" && !here
}

/// Connect to one of the home's addresses: with encryption wherever the home can. Also what this
/// camera remembers of the home once it's let in, when that's new.
pub(crate) fn reach(dir: &Path, computer: &str, home_id: &str) -> Result<(Endpoint, Stream, Option<Known>), String> {
    let e = endpoint(computer)?;
    if !in_the_open(&e) {
        let s = connect(&e, None)?;
        return Ok((e, s, None));
    }
    let host = e.host().to_string();
    let to = |port: u16| Endpoint {
        hp: format!("{host}:{port}"),
        authority: format!("{host}:{port}"),
        tls: Some(host.clone()),
        path: e.path.clone(),
    };
    if let Some(known) = Known::load(dir, home_id) {
        let home = Pinned::new(known.certificates.clone());
        let first = connect(&to(known.port), Some(&home));
        // it may serve it on another port now
        let moved = || secure_port(computer).ok().flatten().filter(|p| *p != known.port);
        let (port, stream) = match first {
            Ok(s) => (known.port, s),
            Err(why) => match moved() {
                Some(p) => (p, connect(&to(p), Some(&home))?),
                None => return Err(why),
            },
        };
        return Ok((
            to(port),
            stream,
            (port != known.port).then_some(Known { port, ..known }),
        ));
    }
    // not let in yet: the computer there may be too old to have a secure page
    let any = Pinned::new(vec![]);
    if let Some((port, s)) = secure_port(computer)?.and_then(|p| Some((p, connect(&to(p), Some(&any)).ok()?))) {
        let seen = any
            .seen
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        return Ok((
            to(port),
            s,
            Some(Known {
                certificates: vec![seen],
                port,
            }),
        ));
    }
    let s = connect(&e, None)?;
    Ok((e, s, None))
}
