//! Connects to the computers that joined before this one, and to a home to join.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use protocol::computer::NotIn;

use crate::actions::computers::connect::connect;
use crate::actions::computers::records::records;
use crate::actions::state::this_computer::ThisComputer;
use crate::config::computer::settings::Join;

/// Connect to the computers that joined before this one, and to a home to join.
pub(crate) fn dial(computer: &Arc<ThisComputer>, mdns: Option<&crate::adapters::mdns::computers::Computers>) {
    let me = &computer.computers;
    if me.port.is_none() || computer.get("out").is_some() {
        return;
    }
    let known = records(computer);
    let mut to: Vec<(String, Option<String>, Vec<SocketAddr>)> = vec![];
    if let Some(own) = known.get(&me.key.id) {
        let live = me.live.lock().expect("live lock");
        let seen = me.seen.lock().expect("seen lock");
        for (id, c) in known
            .iter()
            .filter(|(id, c)| (c.joined, id.as_str()) < (own.joined, me.key.id.as_str()))
        {
            if live.get(id).is_none_or(|l| l.say.is_none()) {
                to.push((
                    id.clone(),
                    Some(c.key.clone()),
                    seen.get(id).copied().into_iter().chain(c.at.parse().ok()).collect(),
                ));
            }
        }
    } else if me.join != Join::Own {
        let typed = if let Join::At(a) = me.join { Some(a) } else { None };
        let at: Vec<SocketAddr> = typed
            .into_iter()
            .chain(mdns.and_then(crate::adapters::mdns::computers::Computers::home))
            .collect();
        if at.is_empty() {
            *me.joining.lock().expect("joining lock") = Err(NotIn::NoHomeFound);
        } else {
            to.push((String::new(), None, at));
        }
    }
    for (id, key, mut at) in to {
        if !me.dialing.lock().expect("dialing lock").insert(id.clone()) {
            continue;
        }
        at.dedup();
        let computer = computer.clone();
        tokio::spawn(async move {
            for a in at {
                match connect(&computer, a, key.as_deref()).await {
                    Ok(()) => break,
                    Err(e) => {
                        let e = e
                            .downcast()
                            .map_or_else(|e| NotIn::Failed { detail: e.to_string() }, |e| *e);
                        if key.is_none() {
                            *computer.computers.joining.lock().expect("joining lock") = Err(e.clone());
                        }
                        // once a try is noise while the other is off
                        if computer
                            .computers
                            .live
                            .lock()
                            .expect("live lock")
                            .get(&id)
                            .is_none_or(|l| l.heard.elapsed() < Duration::from_secs(60))
                        {
                            eprintln!("homecamd: the home's computer at {a}: {e}");
                        }
                    }
                }
            }
            tokio::time::sleep(Duration::from_secs(3).min(computer.computers.times.beat)).await;
            computer.computers.dialing.lock().expect("dialing lock").remove(&id);
        });
    }
}
