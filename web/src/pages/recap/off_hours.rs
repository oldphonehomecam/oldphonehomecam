//! The hours of a day nobody was watching.

use crate::actions::recap::read_recap::known_gaps;
use crate::pages::recap::shown_day::ShownDay;
use domain::{CameraRecap, Ms};
use leptos::prelude::*;

pub(crate) const HOUR: Ms = 3_600_000;

impl ShownDay {
    /// The hours nobody was watching: of the chosen camera, or when every one was off.
    pub(crate) fn off_hours(self) -> Vec<usize> {
        let Self {
            home, d, only, recap, ..
        } = self;
        let Some(r) = recap.get().filter(|_| !d.is_today()) else {
            return vec![];
        };
        let off = |c: &CameraRecap, h: usize| {
            let (h0, h1) = (r.start + h as Ms * HOUR, r.start + (h as Ms + 1) * HOUR);
            c.gaps.iter().map(|g| (g[1].min(h1) - g[0].max(h0)).max(0)).sum::<Ms>() > HOUR / 2
        };
        let chosen = only.get();
        let of: Vec<&CameraRecap> = known_gaps(home, &r)
            .into_iter()
            .filter(|c| chosen.as_ref().is_none_or(|x| *x == c.camera))
            .collect();
        // of all cameras: only when nothing at all is known of that hour
        let all = chosen.is_some() || of.len() == r.cameras.len();
        (0..24)
            .filter(|&h| all && !of.is_empty() && of.iter().all(|c| off(c, h)))
            .collect::<Vec<usize>>()
    }
}
