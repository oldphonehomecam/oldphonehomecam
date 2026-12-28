//! Which cameras there are: a question everyone on the network hears (WS-Discovery).

use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use tokio::net::UdpSocket;
use tokio::time::timeout;

use crate::adapters::onvif::xml::{text, url};
use crate::models::escaping::percent_decode;

/// A camera that answered: its address (with the port, when it isn't 80) and name.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Seen {
    pub(crate) address: String,
    pub(crate) name: String,
}

/// Ask everyone on the network of `lan`, and listen for 3 s.
pub(crate) async fn find(lan: IpAddr) -> std::io::Result<Vec<Seen>> {
    let socket = UdpSocket::bind(SocketAddr::new(lan, 0)).await?;
    let id = uuid();
    let probe = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><e:Envelope xmlns:e="http://www.w3.org/2003/05/soap-envelope" xmlns:w="http://schemas.xmlsoap.org/ws/2004/08/addressing" xmlns:d="http://schemas.xmlsoap.org/ws/2005/04/discovery" xmlns:dn="http://www.onvif.org/ver10/network/wsdl"><e:Header><w:MessageID>uuid:{id}</w:MessageID><w:To>urn:schemas-xmlsoap-org:ws:2005:04:discovery</w:To><w:Action>http://schemas.xmlsoap.org/ws/2005/04/discovery/Probe</w:Action></e:Header><e:Body><d:Probe><d:Types>dn:NetworkVideoTransmitter</d:Types></d:Probe></e:Body></e:Envelope>"#
    );
    let mut found: Vec<Seen> = vec![];
    let mut buf = vec![0u8; 65536];
    // twice: Wi-Fi drops such packets easily
    for wait in [Duration::from_secs(1), Duration::from_secs(2)] {
        socket.send_to(probe.as_bytes(), "239.255.255.250:3702").await?;
        let _ = timeout(wait, async {
            while let Ok((n, from)) = socket.recv_from(&mut buf).await {
                let Some(seen) = answer(&String::from_utf8_lossy(&buf[..n]), from.ip()) else {
                    continue;
                };
                if !found.iter().any(|f| f.address == seen.address) {
                    found.push(seen);
                }
            }
        })
        .await;
    }
    Ok(found)
}

/// One camera's answer. It's at the address it answered from, whatever it believes.
pub(crate) fn answer(xml: &str, from: IpAddr) -> Option<Seen> {
    let at = text(xml, "XAddrs")?;
    let port = at.split_whitespace().find_map(|u| Some(url(u)?.1)).unwrap_or(80);
    let scope = |what: &str| {
        let scopes = text(xml, "Scopes")?;
        let v = scopes.split_whitespace().find_map(|s| {
            s.strip_prefix("onvif://www.onvif.org/")?
                .strip_prefix(what)?
                .strip_prefix('/')
                .map(String::from)
        })?;
        Some(percent_decode(&v).unwrap_or(v))
    };
    let name = scope("name").or_else(|| scope("hardware")).unwrap_or_default();
    Some(Seen {
        address: if port == 80 {
            from.to_string()
        } else {
            format!("{from}:{port}")
        },
        name: name.chars().take(60).collect(),
    })
}

pub(crate) fn uuid() -> String {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("random bytes");
    let h = domain::hex(&b);
    format!("{}-{}-4{}-a{}-{}", &h[..8], &h[8..12], &h[13..16], &h[17..20], &h[20..])
}
