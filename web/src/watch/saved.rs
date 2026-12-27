//! What a video says about itself once it's saved or shared: when it was filmed, by which camera
//! and in which home. Written here, as the file is made, so videos kept from before have it too.

use media::About;
use proto::{DayRecap, Ms, Period};

use super::day::videos;
use super::time::{full_day, hm, hms, iso};

/// `mp4` with `about` in it; as it was if that can't be done (the video matters more).
fn with(mp4: Vec<u8>, about: &About) -> Vec<u8> {
    media::describe(&mp4, about).unwrap_or(mp4)
}

/// One recording.
pub(super) fn recording(mp4: Vec<u8>, p: &Period, camera: &str, home: &str, tz: &str) -> Vec<u8> {
    let day = full_day(p.start, tz);
    let about = About {
        title: format!("{camera} · {day}, {}", hm(p.start, tz)),
        source: camera.into(),
        home: home.into(),
        comment: format!("Filmed by {camera} at {home}. Movement from {} to {} on {day}.", hms(p.start, tz), hms(p.end, tz)),
        at: p.start,
        local: iso(p.start, tz),
    };
    with(mp4, &about)
}

/// A day's recap, dated at noon: that is the same day in most other time zones, whose galleries
/// would else file it under the day before or after.
fn recap(mp4: Vec<u8>, day: Ms, source: &str, home: &str, comment: String, tz: &str) -> Vec<u8> {
    let noon = day + 12 * 3_600_000;
    let about = About { title: format!("{source} · Recap of {}", full_day(noon, tz)), source: source.into(), home: home.into(), comment, at: noon, local: iso(noon, tz) };
    with(mp4, &about)
}

/// One camera's day.
pub(super) fn camera_recap(mp4: Vec<u8>, day: Ms, camera: &str, home: &str, tz: &str) -> Vec<u8> {
    recap(mp4, day, camera, home, format!("The day at {home}, filmed by {camera}."), tz)
}

/// A whole home's day.
pub(super) fn day_recap(mp4: Vec<u8>, r: &DayRecap, home: &str, tz: &str) -> Vec<u8> {
    let cameras: Vec<String> = r.cameras.iter().filter(|c| c.videos > 0).map(|c| format!("{} ({})", c.name, videos(c.videos as usize))).collect();
    recap(mp4, r.start, home, home, format!("The day at {home}. Cameras: {}.", cameras.join(", ")), tz)
}
