//! What a video says about itself once it's saved or shared: when it was filmed, by which camera and in which
//! home. Written here, as the file is made, so videos kept from before have it too.

use crate::actions::wording::dates::full_day;
use crate::actions::wording::times::{hm, hms};
use crate::actions::wording::videos::videos;
use crate::adapters::home_clock::iso;
use crate::locales::{fill, w};
use domain::{DayRecap, Ms, Recording};
use media::About;

/// `mp4` with `about` in it; as it was if that can't be done (the video matters more).
pub(crate) fn described(mp4: Vec<u8>, about: &About) -> Vec<u8> {
    media::describe(&mp4, about).unwrap_or(mp4)
}

/// One recording.
pub(crate) fn with_recording(mp4: Vec<u8>, p: &Recording, camera: &str, home: &str, tz: &str) -> Vec<u8> {
    let day = full_day(p.start, tz);
    let about = About {
        title: fill(
            w().saved.recording_title,
            &[("camera", &camera), ("day", &day), ("time", &hm(p.start, tz))],
        ),
        source: camera.into(),
        home: home.into(),
        comment: fill(
            w().saved.filmed_by_at_movement_from,
            &[
                ("camera", &camera),
                ("home", &home),
                ("time", &hms(p.start, tz)),
                ("time4", &hms(p.end, tz)),
                ("day", &day),
            ],
        ),
        at: p.start,
        local: iso(p.start, tz),
    };
    described(mp4, &about)
}

/// A day's recap, dated at noon: that is the same day in most other time zones, whose galleries
/// would else file it under the day before or after.
pub(crate) fn with_recap(mp4: Vec<u8>, day: Ms, source: &str, home: &str, comment: String, tz: &str) -> Vec<u8> {
    let noon = day + 12 * 3_600_000;
    let about = About {
        title: fill(
            w().saved.recap_of,
            &[("source", &source), ("date", &full_day(noon, tz))],
        ),
        source: source.into(),
        home: home.into(),
        comment,
        at: noon,
        local: iso(noon, tz),
    };
    described(mp4, &about)
}

/// One camera's day.
pub(crate) fn with_camera_day(mp4: Vec<u8>, day: Ms, camera: &str, home: &str, tz: &str) -> Vec<u8> {
    with_recap(
        mp4,
        day,
        camera,
        home,
        fill(w().saved.the_day_at_filmed_by, &[("home", &home), ("camera", &camera)]),
        tz,
    )
}

/// A whole home's day.
pub(crate) fn with_day(mp4: Vec<u8>, r: &DayRecap, home: &str, tz: &str) -> Vec<u8> {
    let cameras: Vec<String> = r
        .cameras
        .iter()
        .filter(|c| c.videos > 0)
        .map(|c| {
            fill(
                w().saved.camera_count,
                &[("name", &c.name), ("count", &videos(c.videos as usize, false))],
            )
        })
        .collect();
    with_recap(
        mp4,
        r.start,
        home,
        home,
        fill(
            w().saved.the_day_at_cameras,
            &[("home", &home), ("value", &cameras.join(w().shared.list_separator))],
        ),
        tz,
    )
}
