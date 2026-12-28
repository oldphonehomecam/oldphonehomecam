//! The home's computers for its pages.

use domain::{ComputerHealth, Disk, Ms};
use protocol::computer::NotIn;
use shared::clock::now_ms;
use shared::disk_floor;

use crate::actions::computers::records::records;
use crate::actions::state::this_computer::ThisComputer;
use crate::config::computer::settings::Join;

impl ThisComputer {
    /// Joining: the code to compare, or why there is none; none once in, or for a home's own.
    pub(crate) fn joining(&self) -> Option<Result<String, NotIn>> {
        let me = &self.computers;
        (me.join != Join::Own && !records(self).contains_key(&me.key.id))
            .then(|| me.joining.lock().expect("joining lock").clone())
    }

    /// The home's computers for its pages: when there are several, or one asks to join.
    pub(crate) fn computers(&self) -> Vec<ComputerHealth> {
        let me = &self.computers;
        let known = records(self);
        let main = self.get("main").unwrap_or_default();
        let live = me.live.lock().expect("live lock");
        let st = self.store.lock().expect("store lock");
        let mut v: Vec<(Ms, ComputerHealth)> = known
            .into_iter()
            .map(|(id, c)| {
                let l = live.get(&id);
                let own = id == me.key.id;
                let online = own || l.is_some_and(|l| l.heard.elapsed() < me.times.dead);
                let h = ComputerHealth {
                    main: id == main,
                    in_charge: if own {
                        self.in_charge()
                    } else {
                        online && l.is_some_and(|l| l.beat.charge)
                    },
                    online,
                    seen: if own { now_ms() } else { l.map_or(0, |l| l.heard_ms) },
                    behind: if own { 0 } else { st.computer_lacks(&id).unwrap_or(0) },
                    disk: if own {
                        disk_floor::disk(&st, &self.home_id)
                    } else {
                        l.map_or_else(Disk::default, |l| l.beat.disk.clone())
                    },
                    urls: if own {
                        self.lan_urls()
                    } else {
                        l.map_or_default(|l| l.beat.urls.clone())
                    },
                    name: c.name,
                    id,
                    ..ComputerHealth::default()
                };
                (c.joined, h)
            })
            .collect();
        drop((st, live));
        v.sort_by_key(|(joined, c)| (!c.main, *joined, c.id.clone()));
        let mut v: Vec<ComputerHealth> = v.into_iter().map(|x| x.1).collect();
        let asks = me.pending.lock().expect("pending lock");
        v.extend(asks.iter().map(|(id, p)| ComputerHealth {
            id: id.clone(),
            name: p.name.clone(),
            online: true,
            code: Some(p.code.clone()),
            seen: now_ms(),
            ..Default::default()
        }));
        // one that let its last other go is the only one again
        if v.len() < 2 && !v.iter().any(|c| c.code.is_some()) {
            vec![]
        } else {
            v
        }
    }
}
