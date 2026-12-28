//! Decides every second who is in charge, and looks for the others.

use std::sync::Arc;
use std::time::Duration;

use crate::actions::computers::decide::decide;
use crate::actions::computers::dial::dial;
use crate::actions::computers::records::records;
use crate::actions::state::this_computer::ThisComputer;
use crate::config::computer::settings::Join;

impl ThisComputer {
    pub(crate) fn in_charge(&self) -> bool {
        *self.computers.charge.borrow()
    }
}

/// Decide every second who is in charge, and look for the others. Runs forever.
pub(crate) async fn run(computer: Arc<ThisComputer>) {
    let me = &computer.computers;
    computer.follow_records();
    let mut mdns = None;
    let mut told = computer.certificates();
    let mut tick = tokio::time::interval(Duration::from_secs(1).min(me.times.beat));
    loop {
        tick.tick().await;
        // a home's only computer has nobody to look for
        if mdns.is_none() && (me.join != Join::Own || !records(&computer).is_empty()) {
            mdns = crate::adapters::mdns::computers::Computers::start(
                &computer.home_id,
                &me.key.id,
                computer.lan_ip(),
                computer.reach.serves.1,
            );
        }
        if let Some(m) = &mdns {
            m.heard(|id, at| {
                me.seen.lock().expect("seen lock").insert(id, at);
            });
        }
        decide(&computer);
        computer.tell_cameras(&mut told);
        dial(&computer, mdns.as_ref());
    }
}
