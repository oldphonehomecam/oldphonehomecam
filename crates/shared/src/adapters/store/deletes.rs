//! Which recordings the owner deleted lately, so that every place drops them and late pieces of them are
//! not stored again.

use storage::Store;

use crate::models::error::Error;

/// How long a delete is remembered and passed on (to a store or camera that was away).
pub(crate) const DELETE_DAYS: i64 = 7;

pub(crate) fn deleted_key(home_id: &str, camera: &str, recording: &str) -> String {
    format!("deleted:{home_id}/{camera}/{recording}")
}

/// The owner deleted this recording.
pub fn mark_deleted(store: &mut Store, home_id: &str, camera: &str, recording: &str) -> Result<(), Error> {
    Ok(store.set(
        &deleted_key(home_id, camera, recording),
        &crate::adapters::clock::now_ms().to_string(),
    )?)
}

pub fn is_deleted(store: &Store, home_id: &str, camera: &str, recording: &str) -> bool {
    store
        .get(&deleted_key(home_id, camera, recording))
        .ok()
        .flatten()
        .is_some()
}

/// Drop a recording the owner deleted and remember the delete. False when it was deleted here
/// already (a delete coming back around), so it is passed on only once.
pub fn drop_deleted(store: &mut Store, home_id: &str, camera: &str, recording: &str) -> Result<bool, Error> {
    if is_deleted(store, home_id, camera, recording) {
        return Ok(false);
    }
    store.delete_recording(home_id, camera, recording)?;
    mark_deleted(store, home_id, camera, recording)?;
    Ok(true)
}

/// A home's deletes of the last days, (camera, recording); older ones (of any home) are forgotten.
pub fn recent_deletes(store: &mut Store, of_home: &str) -> Vec<(String, String)> {
    let since = crate::adapters::clock::now_ms() - DELETE_DAYS * 86_400_000;
    let mut out = vec![];
    for (k, v) in store.get_prefix("deleted:").unwrap_or_default() {
        let parts: Vec<&str> = k.trim_start_matches("deleted:").splitn(3, '/').collect();
        match (v.parse::<i64>(), parts.as_slice()) {
            (Ok(t), &[home_id, camera, recording]) if t >= since => {
                if home_id == of_home {
                    out.push((camera.into(), recording.into()));
                }
            }
            _ => {
                let _ = store.delete_key(&k);
            }
        }
    }
    out
}
