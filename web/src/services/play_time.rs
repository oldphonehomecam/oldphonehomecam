//! A moment of a video, as its player says it.

/// "0:07", "12:40"
pub(crate) fn play_time(secs: f64) -> String {
    // the end of a 5:00 video can be a hair before it
    let s = (secs.max(0.0) + 0.1) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}
