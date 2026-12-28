//! The store's disk floor: when free space runs low, the oldest video goes.

use std::time::Duration;

use storage::{default_floor, disk_space, Store};

use crate::actions::repeat::every;

/// The disk floor once an hour, off the async threads (`store` picks the store out of `owner`).
pub fn floor_hourly<T: Send + Sync + 'static>(owner: std::sync::Arc<T>, store: fn(&T) -> &std::sync::Mutex<Store>) {
    every(Duration::from_secs(3600), move || {
        enforce_floor(&store(&owner).lock().expect("store lock"));
    });
}

/// The store's disk, for the health page: its size, free space, floor, and oldest video it
/// holds (a server that only lists the home's video has none).
pub fn disk(store: &Store, home_id: &str) -> domain::Disk {
    let (free, total) = disk_space(store.root()).unwrap_or_default();
    domain::Disk {
        total,
        free,
        floor: default_floor(total),
        oldest_video: store.pieces().oldest_video(home_id).ok().flatten(),
    }
}

/// Keep the store's disk above its floor: delete the oldest recordings if it is below.
pub fn enforce_floor(store: &Store) {
    let root = store.root().to_path_buf();
    let floor = disk_space(&root).map(|(_, total)| default_floor(total));
    match floor
        .map_err(storage::Error::from)
        .and_then(|f| store.pieces().keep_floor(f, || disk_space(&root).map(|(free, _)| free)))
    {
        Ok(0) => {}
        Ok(n) => eprintln!("homecamd: disk floor: deleted {} MB of the oldest recordings", n >> 20),
        Err(e) => eprintln!("homecamd: disk floor: {e}"),
    }
}
