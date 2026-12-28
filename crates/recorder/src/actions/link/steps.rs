//! Do what a message from the home computer asks of the camera.

use std::sync::atomic::Ordering;

use protocol::{Msg, Reason};

use crate::actions::link::connection::{send, Connection};
use crate::actions::link::pieces::{send_wanted, sent};
use crate::actions::shared::Shared;
use crate::adapters::files::known_home::Known;
use crate::models::link_state::{LinkState, Stopped};
use crate::models::step::Step;
use crate::models::voice::Voice;

impl Connection<'_> {
    /// Seconds to wait before the next connection, when this one is over.
    pub(super) fn take(&mut self, m: Msg) -> Result<Option<u64>, String> {
        let sh = self.sh;
        let step = self.up.on_message(m, self.t0.elapsed().as_secs_f64());
        match step {
            Step::Prove(nonce) => send(
                &mut self.ws,
                &Msg::Proof {
                    sig: sh.key.sign(&nonce)?,
                },
            )?,
            Step::Welcome {
                home_name, settings, ..
            } => {
                sh.set_link(LinkState::Connected { home: home_name });
                sh.encrypted.store(self.encrypted, Ordering::Relaxed);
                // the owner let it in: this computer is its home
                if let Some(k) = self.news.take() {
                    k.save(&sh.dir, &self.home_id)
                        .map_err(|e| format!("can't remember the home: {e}"))?;
                }
                if let Some(s) = settings {
                    sh.rec().settings = s;
                    let _ = std::fs::write(sh.dir.join("settings.json"), serde_json::to_vec(&s).unwrap_or_default());
                }
            }
            // only the home itself says which its others are
            Step::Home(certificates) => Known::learn(&sh.dir, &self.home_id, certificates),
            Step::Send(wanted) => send_wanted(sh, &mut self.ws, &mut self.up, wanted)?,
            Step::Done { pieces, prune } => sent(sh, pieces, prune),
            Step::Live(on) => {
                let mut r = sh.rec();
                r.out.live = on.then(|| self.live.clone());
                r.set_live(on);
            }
            Step::Say { id, volume, pcm } => sh.voice.hear(id, Voice { volume, pcm }),
            Step::Forget(recording) => {
                sh.outbox.forget(&recording);
                sh.outbox_ready();
            }
            Step::Replaced => return Ok(Some(end(sh, Stopped::Replaced))),
            Step::Removed => return Ok(Some(end(sh, Stopped::Removed))),
            Step::Refused { reason, wait_s } => {
                sh.set_link(match reason {
                    Reason::CameraWaits => LinkState::Waiting,
                    reason => LinkState::Refused { reason },
                });
                return Ok(Some(wait_s));
            }
            Step::Nothing => {}
        }
        Ok(None)
    }
}

/// The camera stops by itself: why, for its screen.
fn end(sh: &Shared, why: Stopped) -> u64 {
    sh.rec().out.failed = Some(why);
    sh.stop.store(true, Ordering::Relaxed);
    0
}
