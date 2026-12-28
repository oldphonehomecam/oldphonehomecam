//! Settings that changed on the other computer.

use crate::actions::computers::talk::connection::Talk;

impl Talk<'_> {
    pub(crate) async fn settings(&self, changes: Vec<protocol::computer::Change>) {
        let computer = self.computer;
        let (mut computers, mut cameras) = (false, false);
        for c in changes {
            // a video the owner deleted there goes here too, and from the server
            let deleted = c
                .key
                .strip_prefix(&format!("k:deleted:{}/", computer.home_id))
                .and_then(|r| r.split_once('/'))
                .filter(|_| c.value.is_some());
            let r = if let Some((camera, recording)) = deleted {
                let new = computer.store.lock().expect("store lock").is_newer(&c).unwrap_or(false);
                if new {
                    if let Err(e) = computer.forget(camera, recording, true).await {
                        eprintln!("homecamd: deleting {camera}/{recording}: {e}");
                    }
                    computer.store.lock().expect("store lock").changed_at(&c)
                } else {
                    Ok(())
                }
            } else {
                computer
                    .store
                    .lock()
                    .expect("store lock")
                    .apply(&computer.home_id, &c)
                    .map(|new| {
                        computers |= new && c.key.starts_with("k:computer:");
                        cameras |= new && c.key.starts_with("c:");
                    })
            };
            if let Err(e) = r {
                eprintln!("homecamd: a setting from another computer ({}): {e}", c.key);
            }
        }
        if computers {
            computer.follow_records();
            computer.health_changed.notify_one();
        }
        if cameras {
            computer.sight_changed.notify_one();
        }
    }
}
