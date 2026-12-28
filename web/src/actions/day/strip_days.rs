//! Which days the strip shows.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_videos::DayVideos;
use crate::adapters::home_clock::{DAY, midnight};
use domain::Ms;
use leptos::prelude::*;

/// The strip's days, before an older one is asked for.
pub(crate) const STRIP: i64 = 14;

/// The days of the strip: the last ones, or those around an older one.
pub(crate) fn strip_days(d: DayVideos, today: Memo<Ms>) -> Memo<Vec<Ms>> {
    let tz = d.tz();
    Memo::new(move |_| {
        let (today, on) = (today.get(), d.day.get());
        let back = |from: Ms, n: i64| midnight(from + DAY / 2 - n * DAY, &tz);
        let first = back(today, STRIP - 1);
        let mut v: Vec<Ms> = if on < first {
            (-3..=3).rev().map(|n| back(on, n)).collect()
        } else {
            (1..STRIP).rev().map(|n| back(today, n)).collect()
        };
        v.push(today);
        v
    })
}
