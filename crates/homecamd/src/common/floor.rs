//! The store's disk floor: when free space runs low, the oldest video goes.

use std::time::Duration;

use store::db::{default_floor, disk_space, Store};

/// The disk floor once an hour, off the async threads (`store` picks the store out of `owner`).
pub fn floor_hourly<T: Send + Sync + 'static>(owner: std::sync::Arc<T>, store: fn(&T) -> &std::sync::Mutex<Store>) {
    tokio::spawn(async move {
        loop {
            let o = owner.clone();
            let _ = tokio::task::spawn_blocking(move || keep_floor(&mut store(&o).lock().expect("store lock"))).await;
            tokio::time::sleep(Duration::from_secs(3600)).await;
        }
    });
}

/// The store's disk, for the health page: its size, free space, floor, and oldest video kept.
pub fn disk(store: &Store, site: &str) -> proto::Disk {
    let (free, total) = disk_space(store.root()).unwrap_or_default();
    proto::Disk { total, free, floor: default_floor(total), oldest_video: store.span(site, None, proto::Kind::Chunk).ok().and_then(|s| s.0) }
}

/// Keep the store's disk above its floor: delete the oldest recordings if it is below.
pub fn keep_floor(store: &mut Store) {
    let root = store.root().to_path_buf();
    let floor = disk_space(&root).map(|(_, total)| default_floor(total));
    match floor.map_err(store::db::Error::from).and_then(|f| store.enforce_floor(f, || disk_space(&root).map(|(free, _)| free))) {
        Ok(0) => {}
        Ok(n) => eprintln!("homecamd: disk floor: deleted {} MB of the oldest recordings", n >> 20),
        Err(e) => eprintln!("homecamd: disk floor: {e}"),
    }
}
