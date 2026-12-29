//! The recordings still to look at: finished ones of the last day with a picture, on approved cameras that
//! want it.

use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

use domain::{Ms, Recording};
use storage::Store;

use crate::adapters::model::Error;

/// recordings older than this are left as they are
const BACK: Ms = 24 * 3_600_000;

fn now_ms() -> Ms {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as Ms)
}

fn approved(st: &Store, camera: &str) -> bool {
    !camera.starts_with("k-") || st.settings().is_set(&format!("camera_ok:{camera}"))
}

/// Finished recordings of the last day that nobody looked at, on cameras that want it.
pub(crate) fn waiting(st: &Store, home_id: &str, unreadable: &HashSet<String>) -> Result<Vec<Recording>, Error> {
    let now = now_ms();
    let mut out = vec![];
    for c in st
        .cameras()
        .list(home_id)?
        .iter()
        .filter(|c| c.settings.recognise && approved(st, &c.id))
    {
        let new = st.recordings().list(home_id, &c.id, now - BACK, now)?;
        out.extend(new.into_iter().filter(|p| {
            p.is_movement()
                && !p.open
                && p.recognition.is_none()
                && p.picture
                    .as_ref()
                    .is_some_and(|h| !unreadable.contains(h) && st.pieces().has(h).unwrap_or(false))
        }));
    }
    // what happened last first
    out.sort_by_key(|p| std::cmp::Reverse(p.start));
    Ok(out)
}
