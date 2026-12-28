//! Is this computer in charge now?

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use domain::Ms;

use crate::actions::computers::records::records;
use crate::actions::state::computers::{Live, CAUGHT_UP};
use crate::actions::state::this_computer::ThisComputer;
use crate::config::computer::settings::Join;
use crate::models::computers::Standing;
use crate::models::computers::{Computer, RECORD};
use crate::services::home::main_computer::leads;

pub(crate) fn decide(computer: &ThisComputer) {
    let me = &computer.computers;
    let known = records(computer);
    let out = computer.get("out").is_some();
    // the others find it where it is now, and the cameras know it when it takes over
    if let (Some(own), Some(at)) = (known.get(&me.key.id), computer.answers_at()) {
        if own.at != at || own.certificate != me.certificate {
            let own = Computer {
                at,
                certificate: me.certificate.clone(),
                ..own.clone()
            };
            let _ = computer.store.lock().expect("store lock").set(
                &format!("{RECORD}{}", me.key.id),
                &serde_json::to_string(&own).expect("a record serializes"),
            );
        }
    }
    let lead = match known.get(&me.key.id) {
        _ if out => false,
        None => me.join == Join::Own,
        Some(own) => {
            let main = computer.get("main").unwrap_or_default();
            let rank = |id: &str, joined: Ms| (id != main, joined, id.to_string());
            let live = me.live.lock().expect("live lock");
            let alive: Vec<(&String, &Live)> = live
                .iter()
                .filter(|(id, l)| known.contains_key(*id) && l.heard.elapsed() < me.times.dead)
                .collect();
            let now = computer.in_charge();
            // it has what it needs: nobody to get it from, or got it
            let ready = now
                || if alive.is_empty() {
                    me.started.elapsed() >= me.times.patience
                } else {
                    alive
                        .iter()
                        .all(|(_, l)| l.synced && (!l.beat.charge || l.beat.behind <= CAUGHT_UP))
                };
            me.ready.store(ready, Ordering::Relaxed);
            let others: Vec<Standing> = alive
                .iter()
                .map(|(id, l)| Standing {
                    rank: rank(id, known[*id].joined),
                    ready: l.beat.ready,
                    charge: l.beat.charge,
                })
                .collect();
            drop(live);
            let vacant = {
                let mut v = me.vacant.lock().expect("vacant lock");
                if now || others.iter().any(|o| o.charge) {
                    *v = None;
                } else if v.is_none() {
                    *v = Some(Instant::now());
                }
                v.map_or(Duration::ZERO, |t| t.elapsed())
            };
            leads(
                &Standing {
                    rank: rank(&me.key.id, own.joined),
                    ready,
                    charge: now,
                },
                &others,
                vacant,
                me.times.patience,
            )
        }
    };
    let changed = me.charge.send_if_modified(|c| std::mem::replace(c, lead) != lead);
    // for the recaps, their own program: the one in charge makes them
    let said = if lead { "1" } else { "0" };
    if (known.len() > 1 || !lead) && computer.get("in_charge").as_deref() != Some(said) {
        let _ = computer.store.lock().expect("store lock").set("in_charge", said);
    }
    if changed {
        eprintln!(
            "homecamd: {}",
            if lead {
                "this computer is in charge of the home now"
            } else {
                "another computer is in charge of the home; this one keeps a copy"
            }
        );
        computer.health_changed.notify_one();
    }
}
