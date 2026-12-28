//! Keeps the home's store within the owner's setting, and off the end of the disk.

use std::sync::Arc;
use std::time::Duration;

use crate::actions::state::this_computer::ThisComputer;

/// Both limits, from now on.
pub(crate) fn keep_to_limits(computer: &Arc<ThisComputer>) {
    // the disk floor: cameras' uploads fill it too, not only a recorder here
    shared::disk_floor::floor_hourly(computer.clone(), |a| &a.store);
    // the storage setting: days limits, and video this home does not keep, every 10 minutes
    let a = computer.clone();
    shared::repeat::every(Duration::from_secs(600), move || {
        let retention = a.retention();
        let mut st = a.store.lock().expect("store lock");
        let cameras = st.cameras(&a.home_id).unwrap_or_default();
        shared::retention::apply_retention(&mut st, &a.home_id, &retention, &cameras, shared::retention::Here::Home);
    });
}
