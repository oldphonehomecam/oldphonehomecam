//! Which cameras the owner let in, and which were removed: the home computer notes it, recaps read it.

use storage::Store;

/// Is a camera let in? Cameras with a key (`k-` ids: browsers, phones, Linux cameras) once the
/// owner approved them (or joined before there was an owner); the kitchen's old recorder,
/// which wrote into the store itself, always.
pub fn approved(st: &Store, camera: &str) -> bool {
    !camera.starts_with("k-") || st.get(&approved_key(camera)).ok().flatten().is_some()
}

pub fn approved_key(camera: &str) -> String {
    format!("camera_ok:{camera}")
}

/// Set when the owner removes a camera; a person starting it again clears it.
pub fn removed_key(camera: &str) -> String {
    format!("removed:{camera}")
}
