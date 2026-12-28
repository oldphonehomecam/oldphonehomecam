//! When a home's day starts and ends, and what moved in it.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_videos::DayVideos;
use crate::actions::wording::times::{hm, hms};
use crate::adapters::home_clock::{DAY, clock, midnight};
use crate::models::day_list::Vid;
use crate::services::day_words::parse_day;
use domain::{Ms, Recording};
use leptos::prelude::*;
use std::collections::HashMap;

/// The day's end: the next midnight.
pub(crate) fn end_of(day: Ms, tz: &str) -> Ms {
    midnight(day + DAY + DAY / 2, tz)
}

/// What moved, newest first, each with its hour and time.
pub(crate) fn vids(mut v: Vec<Recording>, day: Ms, end: Ms, tz: &str) -> Vec<Vid> {
    // movement only (light changes and false starts keep no video); one over midnight is its first day's
    v.retain(|p| (p.open || p.is_movement()) && p.start >= day && p.start < end);
    v.sort_by(|a, b| b.start.cmp(&a.start).then_with(|| a.camera.cmp(&b.camera)));
    let mut minutes: HashMap<(String, Ms), usize> = HashMap::new();
    for p in &v {
        *minutes.entry((p.camera.clone(), p.start / 60_000)).or_default() += 1;
    }
    v.into_iter()
        .map(|p| {
            let hour = clock(p.start, tz)[3].clamp(0, 23) as usize;
            let time = if minutes[&(p.camera.clone(), p.start / 60_000)] > 1 {
                hms(p.start, tz)
            } else {
                hm(p.start, tz)
            };
            Vid { p, hour, time }
        })
        .collect()
}

/// How long a video is, s: what moved, and what the camera kept before and after it.
pub(crate) fn video_secs(d: DayVideos, p: &Recording) -> i64 {
    let before = d.home.info.with_untracked(|s| {
        s.cameras
            .iter()
            .find(|c| c.id == p.camera)
            .map_or(0, |c| i64::from(c.settings.pre_roll_s))
    });
    p.video_end
        .map_or_else(|| (p.end - p.start) / 1000, |end| (end - p.start) / 1000 + before)
        .max(1)
}

/// That day's midnight in the home's time zone.
pub(crate) fn day_ms(day: &str, tz: &str) -> Option<Ms> {
    parse_day(day).map(|d| midnight(d * DAY + DAY / 2, tz))
}
