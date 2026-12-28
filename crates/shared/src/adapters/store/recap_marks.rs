//! Which days' recaps are built from what: recaps note it, and the home computer clears a day when the
//! owner deletes from it.

use domain::Ms;
use jiff::tz::TimeZone;
use jiff::Timestamp;
use storage::Store;

use crate::models::error::Error;

/// Where the recap of a camera's day keeps what it was built from.
pub fn recap_key(camera: &str, date: jiff::civil::Date) -> String {
    format!("recap:{camera}:{date}")
}

/// The owner deleted something recorded at `at`: that day's recap is built again.
pub fn forget(store: &Store, camera: &str, at: Ms, tz: &TimeZone) -> Result<(), Error> {
    let date = Timestamp::from_millisecond(at)?.to_zoned(tz.clone()).date();
    Ok(store.settings().delete(&recap_key(camera, date))?)
}
