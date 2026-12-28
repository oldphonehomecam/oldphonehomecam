//! What the home's programs leave for each other in the store's key-value table: which
//! cameras the owner approved (the home computer sets it; recaps read it), which days' recaps are
//! built from what (recaps set it; the home computer clears a day when the owner deletes from it), and
//! which recordings the owner deleted lately (so every place drops them, and late pieces of them
//! are not stored again).

use domain::Ms;
use jiff::tz::TimeZone;
use jiff::Timestamp;
use storage::db::Store;

type Error = Box<dyn std::error::Error + Send + Sync>;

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

/// A timezone by IANA name, else this machine's.
pub fn zone(name: &str) -> TimeZone {
    TimeZone::get(name).unwrap_or_else(|_| TimeZone::system())
}

/// Set to 1 when the owner's account wants times as "2:05 PM" (the home computer hears it from the server).
pub const HOUR12: &str = "home_hour12";

/// How this home's times are written.
pub fn hour12(st: &Store) -> bool {
    st.get(HOUR12).ok().flatten().is_some_and(|v| v == "1")
}

/// Where the recap of a camera's day keeps what it was built from.
pub fn recap_key(camera: &str, date: jiff::civil::Date) -> String {
    format!("recap:{camera}:{date}")
}

/// The owner deleted something recorded at `at`: that day's recap is built again.
pub fn forget(store: &mut Store, camera: &str, at: Ms, tz: &TimeZone) -> Result<(), Error> {
    let date = Timestamp::from_millisecond(at)?.to_zoned(tz.clone()).date();
    Ok(store.delete_key(&recap_key(camera, date))?)
}

/// How long a delete is remembered and passed on (to a store or camera that was away).
const DELETE_DAYS: i64 = 7;

fn deleted_key(home_id: &str, camera: &str, recording: &str) -> String {
    format!("deleted:{home_id}/{camera}/{recording}")
}

/// The owner deleted this recording.
pub fn mark_deleted(store: &mut Store, home_id: &str, camera: &str, recording: &str) -> Result<(), Error> {
    Ok(store.set(&deleted_key(home_id, camera, recording), &crate::common::now_ms().to_string())?)
}

pub fn is_deleted(store: &Store, home_id: &str, camera: &str, recording: &str) -> bool {
    store.get(&deleted_key(home_id, camera, recording)).ok().flatten().is_some()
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
    let since = crate::common::now_ms() - DELETE_DAYS * 86_400_000;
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

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{Kind, Piece};
    use std::sync::Mutex;

    #[test]
    fn a_delete_drops_once_and_turns_late_pieces_away() {
        let d = std::env::temp_dir().join(format!("homecamd-marks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let mut st = Store::open(&d).unwrap();
        let chunk = |n: u8| Piece::new("h", "camera", Kind::Chunk, 1000 + i64::from(n), 2000, Some("p1"), u32::from(n), &[n]);
        st.put(&chunk(0), &[0]).unwrap();
        assert!(drop_deleted(&mut st, "h", "camera", "p1").unwrap(), "first time: dropped, pass it on");
        assert!(!drop_deleted(&mut st, "h", "camera", "p1").unwrap(), "coming back around: nothing to pass on");
        assert_eq!(st.pieces("h", "camera", Kind::Chunk, 0, i64::MAX).unwrap(), [] as [Piece; 0]);
        assert_eq!(recent_deletes(&mut st, "h"), vec![("camera".into(), "p1".into())]);
        assert_eq!(recent_deletes(&mut st, "other"), [] as [(String, String); 0]);

        // a piece of it the camera still had: acknowledged so it lets go, but not stored
        let store = Mutex::new(st);
        let (want, ack) = crate::common::sync::Inbox::default().have(&store, vec![chunk(1)], |_| true, |_| false);
        assert_eq!(want, [] as [String; 0]);
        assert_eq!(ack, vec![chunk(1).hash]);
    }
}
