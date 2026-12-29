//! What the other computer says.

use std::time::Instant;

use protocol::computer::ComputerMsg;
use shared::clock::now_ms;

use crate::actions::computers::talk::connection::Talk;
use crate::adapters::http::connection::In;
use crate::models::computers::Beat;

impl Talk<'_> {
    /// A message from the other; false ends the connection.
    pub(crate) async fn on(&mut self, m: In) -> bool {
        if !self.heard() {
            return false;
        }
        match m {
            In::Open { .. } => true,
            In::Binary(b) => {
                self.piece(&b);
                true
            }
            In::Text(t) => match serde_json::from_str::<ComputerMsg>(&t) {
                Ok(m) => self.said(m).await,
                Err(e) => {
                    eprintln!("homecamd: another computer said something odd: {e}");
                    true
                }
            },
        }
    }

    /// Notes that the other is there; false when this connection is no longer the one with it.
    fn heard(&self) -> bool {
        let mut live = self.computer.computers.live.lock().expect("live lock");
        let Some(l) = live.get_mut(self.id).filter(|l| l.connection == self.connection) else {
            return false;
        };
        (l.heard, l.heard_ms) = (Instant::now(), now_ms());
        true
    }

    /// What the other said; false ends the connection.
    async fn said(&mut self, m: ComputerMsg) -> bool {
        let computer = self.computer;
        match m {
            ComputerMsg::Beat {
                ready,
                charge,
                behind,
                disk,
                urls,
                cameras,
            } => {
                self.heard_beat(
                    Beat {
                        ready,
                        charge,
                        behind,
                        disk,
                        urls,
                    },
                    cameras,
                );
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
                let _ = computer.store().computers().has(self.id, &hashes);
                self.offer();
            }
            ComputerMsg::Sent { hashes } => {
                let _ = computer.store().forwarding().sent(&hashes);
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
}
