//! What the other computer says.

use std::time::Instant;

use domain::Ms;
use protocol::computer::ComputerMsg;
use shared::clock::now_ms;

use crate::actions::computers::talk::connection::Talk;
use crate::adapters::http::connection::In;
use crate::models::computers::Beat;

impl Talk<'_> {
    /// A message from the other; false ends the connection.
    pub(crate) async fn on(&mut self, m: In) -> bool {
        let computer = self.computer;
        {
            let mut live = computer.computers.live.lock().expect("live lock");
            let Some(l) = live.get_mut(self.id).filter(|l| l.connection == self.connection) else {
                return false;
            };
            (l.heard, l.heard_ms) = (Instant::now(), now_ms());
        }
        let m = match m {
            In::Open { .. } => return true,
            In::Binary(b) => {
                self.piece(&b);
                return true;
            }
            In::Text(t) => match serde_json::from_str::<ComputerMsg>(&t) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("homecamd: another computer said something odd: {e}");
                    return true;
                }
            },
        };
        match m {
            ComputerMsg::Beat {
                ready,
                charge,
                behind,
                disk,
                urls,
                cameras,
            } => {
                self.last_seen(cameras);
                let changed = {
                    let mut live = computer.computers.live.lock().expect("live lock");
                    live.get_mut(self.id).is_some_and(|l| {
                        let changed = l.beat.charge != charge || !l.synced;
                        l.synced = true;
                        l.beat = Beat {
                            ready,
                            charge,
                            behind,
                            disk,
                            urls,
                        };
                        changed
                    })
                };
                if changed {
                    computer.health_changed.notify_one();
                }
            }
            ComputerMsg::State { changes } => self.settings(changes).await,
            ComputerMsg::Secrets(s) => {
                if let Err(e) = computer.keep_secrets(&s) {
                    eprintln!("homecamd: the home's name and cloud link not kept: {e}");
                }
            }
            ComputerMsg::Have { pieces, sent } => self.have(pieces, &sent),
            ComputerMsg::Want { hashes } => {
                self.progress = Instant::now();
                let _ = self.fetch.send(hashes);
            }
            ComputerMsg::Ack { hashes } => {
                self.progress = Instant::now();
                for h in &hashes {
                    self.inflight.remove(h);
                }
                let _ = computer
                    .store
                    .lock()
                    .expect("store lock")
                    .computer_has(self.id, &hashes);
                self.offer();
            }
            ComputerMsg::Sent { hashes } => {
                let _ = computer.store.lock().expect("store lock").mark_forwarded(&hashes);
                // still on their way here, some
                self.sent.extend(hashes.into_iter().filter(|h| self.inbox.waits_for(h)));
            }
            ComputerMsg::Refused { .. } => {
                computer.thrown_out();
                return false;
            }
            ComputerMsg::Hello { .. }
            | ComputerMsg::Challenge { .. }
            | ComputerMsg::Proof { .. }
            | ComputerMsg::Waiting
            | ComputerMsg::In => {}
        }
        true
    }

    /// So that one that takes over can say when a camera was last there. To the minute is enough.
    pub(crate) fn last_seen(&self, cameras: Vec<(String, Ms)>) {
        let mut st = self.computer.store.lock().expect("store lock");
        for (id, seen) in cameras {
            if let Some(c) = st
                .camera(&self.computer.home_id, &id)
                .ok()
                .flatten()
                .filter(|c| c.seen + 60_000 < seen)
            {
                let _ = st.upsert_camera(&self.computer.home_id, &id, &c.name, None, Some(seen));
            }
        }
    }
}
