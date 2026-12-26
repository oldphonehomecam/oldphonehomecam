//! What the home's programs leave for each other in the store's key-value table: which
//! cameras the owner approved (the agent sets it; recaps read it), which days' recaps are
//! built from what (recaps set it; the agent clears a day when the owner deletes from it), and
//! which periods the owner deleted lately (so every place drops them, and late pieces of them
//! are not stored again).

use jiff::tz::TimeZone;
use jiff::Timestamp;
use proto::Ms;
use store::db::Store;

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

/// Set to 1 when the owner's account wants times as "2:05 PM" (the agent hears it from the server).
pub const HOUR12: &str = "site_hour12";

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

fn deleted_key(site: &str, camera: &str, period: &str) -> String {
    format!("deleted:{site}/{camera}/{period}")
}

/// The owner deleted this period.
pub fn mark_deleted(store: &mut Store, site: &str, camera: &str, period: &str) -> Result<(), Error> {
    Ok(store.set(&deleted_key(site, camera, period), &crate::common::now_ms().to_string())?)
}

pub fn is_deleted(store: &Store, site: &str, camera: &str, period: &str) -> bool {
    store.get(&deleted_key(site, camera, period)).ok().flatten().is_some()
}

/// Drop a period the owner deleted and remember the delete. False when it was deleted here
/// already (a delete coming back around), so it is passed on only once.
pub fn drop_deleted(store: &mut Store, site: &str, camera: &str, period: &str) -> Result<bool, Error> {
    if is_deleted(store, site, camera, period) {
        return Ok(false);
    }
    store.delete_period(site, camera, period)?;
    mark_deleted(store, site, camera, period)?;
    Ok(true)
}

/// A home's deletes of the last days, (camera, period); older ones (of any home) are forgotten.
pub fn recent_deletes(store: &mut Store, of_site: &str) -> Vec<(String, String)> {
    let since = crate::common::now_ms() - DELETE_DAYS * 86_400_000;
    let mut out = vec![];
    for (k, v) in store.get_prefix("deleted:").unwrap_or_default() {
        let parts: Vec<&str> = k.trim_start_matches("deleted:").splitn(3, '/').collect();
        match (v.parse::<i64>(), parts.as_slice()) {
            (Ok(t), &[site, camera, period]) if t >= since => {
                if site == of_site {
                    out.push((camera.into(), period.into()));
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
    use proto::{Kind, Piece};
    use std::sync::Mutex;

    #[test]
    fn a_delete_drops_once_and_turns_late_pieces_away() {
        let d = std::env::temp_dir().join(format!("homecamd-marks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let mut st = Store::open(&d).unwrap();
        let chunk = |n: u8| Piece::new("h", "cam", Kind::Chunk, 1000 + i64::from(n), 2000, Some("p1"), u32::from(n), &[n]);
        st.put(&chunk(0), &[0]).unwrap();
        assert!(drop_deleted(&mut st, "h", "cam", "p1").unwrap(), "first time: dropped, pass it on");
        assert!(!drop_deleted(&mut st, "h", "cam", "p1").unwrap(), "coming back around: nothing to pass on");
        assert_eq!(st.pieces("h", "cam", Kind::Chunk, 0, i64::MAX).unwrap(), [] as [Piece; 0]);
        assert_eq!(recent_deletes(&mut st, "h"), vec![("cam".into(), "p1".into())]);
        assert_eq!(recent_deletes(&mut st, "other"), [] as [(String, String); 0]);

        // a piece of it the camera still had: acknowledged so it lets go, but not stored
        let store = Mutex::new(st);
        let (want, ack) = crate::common::sync::Inbox::default().have(&store, vec![chunk(1)], |_| true, |_| false);
        assert_eq!(want, [] as [String; 0]);
        assert_eq!(ack, vec![chunk(1).hash]);
    }
}
