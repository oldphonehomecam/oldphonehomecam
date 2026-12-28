//! Times in words, on the clock the person chose, in the home's time zone.

use crate::actions::state::ctx::Ctx;
use crate::actions::wording::dates::{day_words, short_day};
use crate::adapters::clock::now_ms;
use crate::adapters::home_clock::{clock, midnight};
use crate::locales::{fill, w};
use domain::{Ms, clock_hour, half, hour_words, time_words};
use leptos::prelude::*;

/// "10:24", "Fri 25 Dec, 12:23": since when, in the home's time zone.
pub(crate) fn since(ms: Ms, tz: &str) -> String {
    let today = midnight(now_ms(), tz);
    if ms >= today {
        hm(ms, tz)
    } else {
        fill(
            w().dates.date_at_time,
            &[("date", &short_day(ms, tz)), ("time", &hm(ms, tz))],
        )
    }
}

thread_local! {
    /// times as "2:05 PM", not "14:05"
    static HOUR12: ArcRwSignal<bool> = ArcRwSignal::new(false);
}

/// Write times on this clock from now on: what shows one changes with it.
pub(crate) fn use_clock(hour12: bool) {
    HOUR12.with(|s| {
        if s.get_untracked() != hour12 {
            s.set(hour12);
        }
    });
}

/// The clock times are written on. Followed where that's possible: many are written only once.
pub(crate) fn hour12() -> bool {
    HOUR12.with(|s| {
        if leptos::reactive::graph::Observer::get().is_some() {
            s.get()
        } else {
            s.get_untracked()
        }
    })
}

/// "14:05", "2:05 PM"
pub(crate) fn clock_words(h: i64, mi: i64) -> String {
    time_words(h as u32, mi as u32, hour12())
}

/// An hour of the day: "14:00", "2 PM".
pub(crate) fn hour_label(h: usize) -> String {
    hour_words(h as u32, hour12())
}

/// Under the hours of a day: "00", "12 AM".
pub(crate) fn hour_short(h: usize) -> String {
    if hour12() { hour_label(h) } else { format!("{h:02}") }
}

/// How long ago, in words: "just now", "5 min ago", "3 h ago"; older than a day, the day and
/// time ("Sat 12 Dec, 14:02"). A time in the future (clocks differ) is "just now".
pub(crate) fn ago(ms: Ms, tz: &str) -> String {
    let s = (now_ms() - ms).max(0) / 1000;
    match s {
        0..60 => w().dates.time_just_now.into(),
        60..3600 => fill(w().dates.time_minutes_ago, &[("n", &(s / 60))]),
        3600..86_400 => fill(w().dates.time_hours_ago, &[("n", &(s / 3600))]),
        _ => {
            let c = clock(ms, tz);
            fill(
                w().dates.date_at_time,
                &[
                    ("date", &day_words(c, false, false)),
                    ("time", &clock_words(c[3], c[4])),
                ],
            )
        }
    }
}

/// The clock time: "14:02", "2:02 PM".
pub(crate) fn hm(ms: Ms, tz: &str) -> String {
    let [_, _, _, h, mi, _] = clock(ms, tz);
    clock_words(h, mi)
}

/// The clock time with its seconds: "14:02:31", "2:02:31 PM".
pub(crate) fn hms(ms: Ms, tz: &str) -> String {
    let [_, _, _, h, mi, s] = clock(ms, tz);
    if hour12() {
        format!("{}:{mi:02}:{s:02}\u{a0}{}", clock_hour(h as u32), half(h as u32))
    } else {
        format!("{h:02}:{mi:02}:{s:02}")
    }
}

impl Ctx {
    /// [`ago`], kept current.
    pub(crate) fn ago(self, ms: Ms, tz: &str) -> String {
        self.now.track();
        ago(ms, tz)
    }
}
