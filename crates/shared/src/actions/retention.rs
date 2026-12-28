//! Lets go of the video a store must not keep, by the owner's setting.

use domain::{Camera, Retention};
use storage::Store;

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
pub fn apply_retention(store: &Store, home_id: &str, retention: &Retention, cameras: &[Camera], here: Here) {
    let days = match here {
        Here::Home => retention.home_days,
        Here::Cloud => retention.cloud_days,
    };
    let now = crate::adapters::clock::now_ms();
    let before = |days: u32| now - i64::from(days) * 86_400_000;
    let mut freed = 0;
    for c in cameras {
        let p = retention.places_for(&c.settings);
        let r = match here {
            Here::Cloud if !p.cloud => store.pieces().delete_video(home_id, &c.id, i64::MAX, false, false),
            Here::Home if !p.home && p.cloud => store.pieces().delete_video(home_id, &c.id, i64::MAX, true, false),
            _ if days > 0 => store.pieces().delete_video(home_id, &c.id, before(days), false, false),
            _ => Ok(0),
        };
        if retention.camera_days > 0 {
            if let Err(e) = store
                .pieces()
                .delete_video(home_id, &c.id, before(retention.camera_days), false, true)
            {
                eprintln!("homecamd: keeping {home_id}/{}: {e}", c.id);
            }
        }
        match r {
            Ok(n) => freed += n,
            Err(e) => eprintln!("homecamd: keeping {home_id}/{}: {e}", c.id),
        }
    }
    if freed > 0 {
        eprintln!(
            "homecamd: {home_id}: let go of {} MB of video by the home's storage setting",
            freed >> 20
        );
    }
}
