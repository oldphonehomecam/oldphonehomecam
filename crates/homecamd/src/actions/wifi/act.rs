//! What the owner asks about Wi-Fi cameras, at home.

use std::sync::Arc;

use domain::WifiFound;
use protocol::{Reason, WifiAct};
use shared::approvals::{approved_key, removed_key};
use shared::clock::now_ms;

use crate::actions::state::this_computer::ThisComputer;
use crate::actions::wifi::look::look;
use crate::actions::wifi::start::start;
use crate::adapters::onvif::find::find;
use crate::adapters::wifi::at_home::at_home;
use crate::models::rtsp::address;
use crate::models::rtsp::source::Source;

/// What the owner asked, at home.
pub(crate) async fn act(computer: &Arc<ThisComputer>, what: WifiAct) -> Result<serde_json::Value, Reason> {
    let json = |v: serde_json::Result<serde_json::Value>| v.map_err(Reason::failed);
    match what {
        WifiAct::Find => {
            let found = find(computer.lan_ip()).await.map_err(Reason::failed)?;
            let have = computer.wifi.list();
            let mut found: Vec<WifiFound> = found
                .into_iter()
                .map(|f| {
                    let host = f.address.split(':').next().unwrap_or("");
                    WifiFound {
                        added: have.iter().any(|w| w.address == host),
                        address: f.address,
                        name: f.name,
                    }
                })
                .collect();
            found.sort_by(|a, b| (a.added, &a.name, &a.address).cmp(&(b.added, &b.name, &b.address)));
            json(serde_json::to_value(found))
        }
        WifiAct::Look { address, login } => json(serde_json::to_value(look(&address, &login).await?)),
        WifiAct::List => json(serde_json::to_value(computer.wifi.list())),
        WifiAct::Add {
            view,
            small,
            size,
            login,
            name,
            camera,
        } => {
            let name = name.trim();
            if name.is_empty() || name.chars().count() > 60 {
                return Err(Reason::NameLength { most: 60 });
            }
            let (host, ..) = address::parts(&view).ok_or(Reason::NotACameraAddress)?;
            at_home(host).await?;
            if small
                .as_deref()
                .is_some_and(|s| address::parts(s).is_none_or(|p| p.0 != host))
            {
                return Err(Reason::BadRequest);
            }
            if !(16..=16384).contains(&size.0) || !(16..=16384).contains(&size.1) {
                return Err(Reason::BadRequest);
            }
            let again = camera.is_some();
            let (id, others) = computer.wifi.keep(
                camera,
                Source {
                    view,
                    small,
                    size,
                    login,
                },
            )?;
            {
                // the owner adds it: nothing left to approve
                let st = computer.store();
                let known = st.cameras().get(&computer.home_id, &id).ok().flatten();
                if known.is_none() || !again {
                    st.cameras()
                        .upsert(&computer.home_id, &id, name, None, Some(now_ms()))
                        .map_err(Reason::failed)?;
                }
                let _ = st.settings().delete(&removed_key(&id));
                st.settings().set(&approved_key(&id), "1").map_err(Reason::failed)?;
            }
            for id in others.iter().chain([&id]) {
                start(computer, id);
            }
            computer.announce_cameras().await;
            Ok(serde_json::Value::String(id))
        }
    }
}
