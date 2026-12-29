//! What the camera sends the home computer without being asked: live video, the voice's answers, the
//! battery, and the offer of what the outbox holds.

use std::sync::atomic::Ordering;

use protocol::Msg;
use tungstenite::Message;

use crate::actions::link::connection::{send, Connection};

impl Connection<'_> {
    pub(super) fn now(&self) -> f64 {
        self.t0.elapsed().as_secs_f64()
    }

    /// Live video, answers, the battery, and what the outbox holds.
    pub(super) fn send_waiting(&mut self) -> Result<(), String> {
        // live frames first: someone is watching now
        while let Ok(f) = self.live_rx.try_recv() {
            self.live.queued.fetch_sub(f.len(), Ordering::Relaxed);
            self.ws.send(Message::Binary(f.into())).map_err(|e| e.to_string())?;
        }
        for said in self.sh.voice.answers() {
            send(&mut self.ws, &said)?;
        }
        if self.up.welcomed() {
            let p = self.sh.rec().power;
            if self.sent_power != Some(p) {
                send(&mut self.ws, &Msg::Power(p))?;
                self.sent_power = Some(p);
            }
        }
        if self.up.due(self.now()) {
            if let Some(have) = self.up.offer(self.sh.outbox_ready(), self.now()) {
                send(&mut self.ws, &have)?;
            }
        }
        Ok(())
    }
}
