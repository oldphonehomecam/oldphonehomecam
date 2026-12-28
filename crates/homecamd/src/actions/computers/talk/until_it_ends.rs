//! Listens to the other computer and tells it what's new, for as long as they are connected.

use std::time::{Duration, Instant};

use crate::actions::computers::talk::connection::Talk;

impl Talk<'_> {
    pub(crate) async fn run(&mut self) {
        let me = &self.computer.computers;
        // all settings first, then the beat that says so
        self.tell_changes();
        self.beat();
        let mut charge = me.charge.subscribe();
        let mut tick = tokio::time::interval(Duration::from_millis(500).min(me.times.beat));
        let mut heard = Instant::now();
        loop {
            tokio::select! {
                m = self.w.hear.recv() => {
                    let Some(m) = m else { return };
                    heard = Instant::now();
                    if !self.on(m).await {
                        return;
                    }
                }
                _ = tick.tick() => {
                    self.tell_changes();
                    self.offer();
                    if self.beat_at.elapsed() >= me.times.beat {
                        self.beat();
                    }
                    let current = me.live.lock().expect("live lock").get(self.id).is_some_and(|l| l.connection == self.connection);
                    // quiet for too long, taken out by the owner, or it connected again
                    if heard.elapsed() > me.times.dead || !current {
                        return;
                    }
                }
                Some(h) = self.gone.recv() => {
                    self.inflight.remove(&h);
                    let _ = self.computer.store.lock().expect("store lock").computer_has(self.id, &[h]);
                    self.offer();
                }
                Ok(()) = charge.changed() => self.beat(),
            }
        }
    }
}
