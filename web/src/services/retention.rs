//! A home's places for video, in the order the page shows them.

use domain::{Retention, StoragePlaces};

// ---- how long a home keeps its videos

/// Camera, home, cloud: whether each keeps video.
pub(crate) const fn places_on(p: StoragePlaces) -> [bool; 3] {
    [p.camera, p.home, p.cloud]
}

/// Camera, home, cloud: how many days each keeps; 0 as long as it can.
pub(crate) const fn days_of(k: &Retention) -> [u32; 3] {
    [k.camera_days, k.home_days, k.cloud_days]
}
