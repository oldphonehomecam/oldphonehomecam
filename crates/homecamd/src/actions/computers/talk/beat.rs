//! Beats: each computer tells the other how it is, again and again (ready, in charge, how far behind, its
//! disk, its addresses), and when its cameras were last there. What is heard decides who is in charge.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use domain::Ms;
use protocol::computer::ComputerMsg;
use shared::clock::now_ms;
use shared::disk_floor;

use crate::actions::computers::talk::connection::Talk;
use crate::models::computers::Beat;

impl Talk<'_> {
    /// Tells the other how this computer is; the one in charge sends the home's secrets too, once an hour.
    pub(crate) fn beat(&mut self) {
        let computer = self.computer;
        self.beat_at = Instant::now();
        let charge = computer.in_charge();
        let online: Vec<String> = computer.online.ids();
        let (behind, disk, cameras) = {
            let st = computer.store();
            let cameras = if charge {
                st.cameras().list(&computer.home_id).unwrap_or_default()
            } else {
                vec![]
            };
            let cameras = cameras
                .into_iter()
                .map(|c| (c.seen.max(if online.contains(&c.id) { now_ms() } else { 0 }), c.id))
                .map(|(seen, id)| (id, seen))
                .collect();
            (
                st.computers().lacks(self.id).unwrap_or(0),
                disk_floor::disk(&st, &computer.home_id),
                cameras,
            )
        };
        self.w.say(&ComputerMsg::Beat {
            ready: computer.computers.ready.load(Ordering::Relaxed),
            charge,
            behind,
            disk,
            urls: computer.lan_urls(),
            cameras,
        });
        if charge && self.secrets_at.is_none_or(|t| t.elapsed() > Duration::from_secs(3600)) {
            self.secrets_at = Some(Instant::now());
            self.w.say(&ComputerMsg::Secrets(computer.secrets()));
        }
    }

    /// Keeps its beat; the health page hears of it when its charge changed, or it's the first since it
    /// connected.
    pub(crate) fn heard_beat(&self, beat: Beat, cameras: Vec<(String, Ms)>) {
        self.last_seen(cameras);
        let computer = self.computer;
        let changed = {
            let mut live = computer.computers.live.lock().expect("live lock");
            live.get_mut(self.id).is_some_and(|l| {
                let changed = l.beat.charge != beat.charge || !l.synced;
                l.synced = true;
                l.beat = beat;
                changed
            })
        };
        if changed {
            computer.health_changed.notify_one();
        }
    }

    /// So that one that takes over can say when a camera was last there. To the minute is enough.
    pub(crate) fn last_seen(&self, cameras: Vec<(String, Ms)>) {
        let (st, home) = (self.computer.store(), &self.computer.home_id);
        for (id, seen) in cameras {
            let known = st.cameras().get(home, &id).ok().flatten();
            if let Some(c) = known.filter(|c| c.seen + 60_000 < seen) {
                let _ = st.cameras().upsert(home, &id, &c.name, None, Some(seen));
            }
        }
    }
}
