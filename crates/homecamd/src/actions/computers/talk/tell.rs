//! What this computer tells the other: changed settings, the pieces it offers, and those the server has.

use std::time::{Duration, Instant};

use protocol::computer::ComputerMsg;

use crate::actions::computers::talk::connection::Talk;
use crate::actions::state::this_computer::ThisComputer;
use crate::adapters::http::connection::Out;

impl ThisComputer {
    /// The server has these: the others needn't send them again when they take over.
    pub(crate) fn tell_sent(&self, hashes: &[String]) {
        let live = self.computers.live.lock().expect("live lock");
        for say in live.values().filter_map(|l| l.say.as_ref()) {
            let _ = say.send(Out::Text(
                ComputerMsg::Sent {
                    hashes: hashes.to_vec(),
                }
                .to_json(),
            ));
        }
    }
}

impl Talk<'_> {
    pub(crate) fn tell_changes(&mut self) {
        let r = self.computer.store().changes().since(&self.computer.home_id, self.told);
        match r {
            Ok((changes, last)) => {
                self.told = last;
                for some in changes.chunks(200) {
                    self.w.say(&ComputerMsg::State { changes: some.to_vec() });
                }
            }
            Err(e) => eprintln!("homecamd: settings for another computer: {e}"),
        }
    }

    /// Offer the next pieces it lacks (at most 40 on their way).
    pub(crate) fn offer(&mut self) {
        let computer = self.computer;
        if !self.inflight.is_empty() && self.progress.elapsed() > Duration::from_secs(60) {
            self.inflight.clear(); // never answered: offer again
        }
        if self.inflight.len() >= 20 {
            return;
        }
        let retention = computer.retention();
        let (next, cameras) = {
            let st = computer.store();
            (
                st.computers().pieces_for(self.id, 80).unwrap_or_default(),
                st.cameras().list(&computer.home_id).unwrap_or_default(),
            )
        };
        // video the home doesn't keep is only listed there too
        let at_home = |p: &domain::Piece| {
            !p.kind.is_video()
                || cameras
                    .iter()
                    .find(|c| c.id == p.camera)
                    .is_none_or(|c| retention.places_for(&c.settings).home)
        };
        let (mut pieces, mut sent) = (vec![], vec![]);
        for (p, in_cloud) in next
            .into_iter()
            .filter(|(p, _)| !self.inflight.contains(&p.hash))
            .take(40)
        {
            if in_cloud {
                sent.push(p.hash.clone());
            }
            pieces.push(if at_home(&p) {
                p
            } else {
                domain::Piece { held: true, ..p }
            });
        }
        if pieces.is_empty() {
            return;
        }
        self.progress = Instant::now();
        self.inflight.extend(pieces.iter().map(|p| p.hash.clone()));
        self.w.say(&ComputerMsg::Have { pieces, sent });
    }
}
