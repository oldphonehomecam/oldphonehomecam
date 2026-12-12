//! What the home's programs leave for each other in the store's key-value table: which
//! cameras the owner approved (the agent sets it; recaps read it), and which days' recaps are
//! built from what (recaps set it; the agent clears a day when the owner deletes from it).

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

/// A timezone by IANA name, else this machine's.
pub fn zone(name: &str) -> TimeZone {
    TimeZone::get(name).unwrap_or_else(|_| TimeZone::system())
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
