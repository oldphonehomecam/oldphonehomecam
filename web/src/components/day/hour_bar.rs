//! What the bar of hours says, and its columns.

use crate::actions::wording::times::hour_label;
use crate::actions::wording::videos::videos;
use crate::components::day::hours::HourBar;
use crate::locales::{fill, w};
use leptos::prelude::*;

impl HourBar {
    pub(crate) fn value(self) -> usize {
        self.held
            .get()
            .or_else(|| self.at.get())
            .or_else(|| self.last.get())
            .unwrap_or(0)
    }

    pub(crate) fn words(self, h: usize) -> String {
        let n = self.counts.with(|c| c[h]);
        let what = if n == 0 && (self.off.get().is_some_and(|o| h >= o) || self.off_hours.with(|o| o.contains(&h))) {
            w().day.camera_off.into()
        } else {
            videos(n, true)
        };
        fill(w().day.hour_status, &[("time", &hour_label(h)), ("status", &what)])
    }

    pub(crate) fn cols(self) -> impl IntoView {
        let Self {
            off_hours, held, at, ..
        } = self;
        let (c, now, off) = (self.counts.get(), self.now.get(), self.off.get());
        let max = c.iter().copied().max().unwrap_or(1).max(1);
        (0..24)
            .map(|h| {
                let class = if c[h] > 0 {
                    "hb has"
                } else if now.is_some_and(|m| h > m / 60) {
                    "hb later"
                } else if off.is_some_and(|o| h >= o) || off_hours.with(|o| o.contains(&h)) {
                    "hb off"
                } else {
                    "hb none"
                };
                view! { <i class=class class:in=move || held.get().or_else(|| at.get()) == Some(h)><b style=format!("--h:{:.2}", c[h] as f64 / max as f64)></b></i> }
            })
            .collect_view()
    }
}
