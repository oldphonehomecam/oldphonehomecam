//! The store's disk floor: when free space runs low, the oldest video goes.

use std::time::Duration;

use domain::{Camera, Retention};
use storage::db::{default_floor, disk_space, Store};

/// Which store this is, for [`apply_retention`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Here {
    Home,
    Cloud,
}

/// The video this store must not keep (docs/ARCHITECTURE.md, Storage): older than
/// its days limit, or of a camera whose video is not kept here. The home computer lets go of
/// video only once the server has it. Entries of video held on a camera go with the camera's
/// days limit.
pub fn apply_retention(store: &mut Store, home_id: &str, retention: &Retention, cameras: &[Camera], here: Here) {
    let days = match here {
        Here::Home => retention.home_days,
        Here::Cloud => retention.cloud_days,
    };
    let now = crate::common::now_ms();
    let before = |days: u32| now - i64::from(days) * 86_400_000;
    let mut freed = 0;
    for c in cameras {
        let p = retention.places_for(&c.settings);
        let r = match here {
            Here::Cloud if !p.cloud => store.delete_video(home_id, &c.id, i64::MAX, false, false),
            Here::Home if !p.home && p.cloud => store.delete_video(home_id, &c.id, i64::MAX, true, false),
            _ if days > 0 => store.delete_video(home_id, &c.id, before(days), false, false),
            _ => Ok(0),
        };
        if retention.camera_days > 0 {
            if let Err(e) = store.delete_video(home_id, &c.id, before(retention.camera_days), false, true) {
                eprintln!("homecamd: keeping {home_id}/{}: {e}", c.id);
            }
        }
        match r {
            Ok(n) => freed += n,
            Err(e) => eprintln!("homecamd: keeping {home_id}/{}: {e}", c.id),
        }
    }
    if freed > 0 {
        eprintln!("homecamd: {home_id}: let go of {} MB of video by the home's storage setting", freed >> 20);
    }
}

/// The disk floor once an hour, off the async threads (`store` picks the store out of `owner`).
pub fn floor_hourly<T: Send + Sync + 'static>(owner: std::sync::Arc<T>, store: fn(&T) -> &std::sync::Mutex<Store>) {
    every(Duration::from_secs(3600), move || enforce_floor(&mut store(&owner).lock().expect("store lock")));
}

/// Run `job` now and then every `recording`, off the async threads.
pub fn every(recording: Duration, job: impl Fn() + Send + Sync + 'static) {
    let job = std::sync::Arc::new(job);
    tokio::spawn(async move {
        loop {
            let j = job.clone();
            let _ = tokio::task::spawn_blocking(move || j()).await;
            tokio::time::sleep(recording).await;
        }
    });
}

/// The store's disk, for the health page: its size, free space, floor, and oldest video it
/// holds (a server that only lists the home's video has none).
pub fn disk(store: &Store, home_id: &str) -> domain::Disk {
    let (free, total) = disk_space(store.root()).unwrap_or_default();
    domain::Disk { total, free, floor: default_floor(total), oldest_video: store.oldest_stored_video(home_id).ok().flatten() }
}

/// Keep the store's disk above its floor: delete the oldest recordings if it is below.
pub fn enforce_floor(store: &mut Store) {
    let root = store.root().to_path_buf();
    let floor = disk_space(&root).map(|(_, total)| default_floor(total));
    match floor.map_err(storage::db::Error::from).and_then(|f| store.enforce_floor(f, || disk_space(&root).map(|(free, _)| free))) {
        Ok(0) => {}
        Ok(n) => eprintln!("homecamd: disk floor: deleted {} MB of the oldest recordings", n >> 20),
        Err(e) => eprintln!("homecamd: disk floor: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{CameraSettings, Kind, Piece, StoragePlaces};

    fn store(name: &str) -> Store {
        let d = std::env::temp_dir().join(format!("homecamd-keep-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        Store::open(&d).unwrap()
    }

    /// Two old and two new chunks plus a picture for `camera`; the first chunk forwarded.
    fn record(st: &mut Store, camera: &str, now: i64) {
        let day = 86_400_000;
        let mut first = true;
        for (n, t) in [now - 10 * day, now - 9 * day, now - 1000, now].into_iter().enumerate() {
            let bytes = format!("{camera}{n}");
            let p = Piece::new("h", camera, Kind::Chunk, t, t + 2000, Some("p1"), n as u32, bytes.as_bytes());
            st.put(&p, bytes.as_bytes()).unwrap();
            if first {
                st.mark_forwarded(std::slice::from_ref(&p.hash)).unwrap();
                first = false;
            }
        }
        st.put(&Piece::new("h", camera, Kind::Picture, now - 10 * day, now - 10 * day, Some("p1"), 0, camera.as_bytes()), camera.as_bytes()).unwrap();
    }

    fn count(st: &Store, camera: &str, kind: Kind) -> usize {
        st.pieces("h", camera, kind, 0, i64::MAX).unwrap().len()
    }

    fn camera(id: &str, places: Option<StoragePlaces>) -> Camera {
        Camera { id: id.into(), name: id.into(), settings: CameraSettings { places, ..Default::default() }, seen: 0, online: false, pending: false, talks: false, recognises: false }
    }

    #[test]
    fn each_store_keeps_what_the_setting_says() {
        let now = crate::common::now_ms();
        let cloud_only = Some(StoragePlaces { camera: false, home: false, cloud: true });
        let home_only = Some(StoragePlaces { camera: false, home: true, cloud: false });
        let cameras = [camera("both", None), camera("srv", cloud_only), camera("home", home_only)];
        let retention = Retention { home_days: 7, ..Default::default() };

        let mut home = store("home");
        for c in &cameras {
            record(&mut home, &c.id, now);
        }
        apply_retention(&mut home, "h", &retention, &cameras, Here::Home);
        assert_eq!(count(&home, "both", Kind::Chunk), 2, "the 7-day limit drops the two old ones");
        assert_eq!(count(&home, "srv", Kind::Chunk), 3, "not kept at home: only what the server has goes");
        assert_eq!(count(&home, "home", Kind::Chunk), 2);
        assert!(cameras.iter().all(|c| count(&home, &c.id, Kind::Picture) == 1), "pictures stay");

        let mut cloud = store("cloud");
        for c in &cameras {
            record(&mut cloud, &c.id, now);
        }
        apply_retention(&mut cloud, "h", &retention, &cameras, Here::Cloud);
        assert_eq!(count(&cloud, "both", Kind::Chunk), 4, "no days limit on the server");
        assert_eq!(count(&cloud, "home", Kind::Chunk), 0, "not kept on the server");
        assert_eq!(count(&cloud, "home", Kind::Picture), 1);
    }
}
