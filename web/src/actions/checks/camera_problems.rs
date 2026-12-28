//! What needs a look with a camera.

use crate::actions::checks::problems::Look;
use crate::actions::wording::times::since;
use crate::adapters::clock;
use crate::locales::{fill, w};
use crate::models::problem::{Lead, Problem};
use domain::CameraHealth;
use leptos::prelude::*;

impl Look<'_> {
    /// How often this camera takes a picture between videos, and whether it only just joined.
    pub(crate) fn settings(&self, id: &str) -> Option<(domain::Between, bool)> {
        self.home.info.with(|s| {
            s.cameras
                .iter()
                .find(|c| c.id == id)
                .map(|c| (c.settings.between, self.ctx.joined.with(|j| j.contains(id))))
        })
    }

    pub(crate) fn offline(&mut self, c: &CameraHealth) {
        if self.settings(&c.id).is_some_and(|s| s.1) {
            return;
        }
        let lead = Lead::Camera(c.id.clone());
        if c.seen <= 0 {
            self.add(
                true,
                fill(w().camera_health.hasnt_connected_yet, &[("name", &c.name)]),
                String::new(),
                w().camera_health.check_that_its_on_and_2,
                lead,
            );
            return;
        }
        let (detail, todo) = offline_words(c);
        let time = since(c.seen, self.tz);
        let args: &[(&str, &dyn std::fmt::Display)] = &[("name", &c.name), ("time", &time)];
        self.v.push(Problem {
            broken: true,
            headline: fill(w().camera_health.has_been_offline_since, args),
            short_headline: Some(fill(w().camera_health.short_offline, args)),
            detail,
            todo,
            lead,
        });
    }

    /// Connected, and yet no picture comes.
    pub(crate) fn no_picture(&mut self, c: &CameraHealth) {
        let every = self.settings(&c.id).and_then(|s| {
            if let domain::Between::Pictures { every_s } = s.0 {
                Some(i64::from(every_s))
            } else {
                None
            }
        });
        // while it records a video it takes no pictures: one that began after the last may go on
        let newest = c.last_still.max(c.last_recording);
        let long = if c.last_recording > c.last_still {
            3_600_000
        } else {
            600_000
        };
        if let (Some(every), Some(at)) = (every, newest.filter(|t| *t > 0))
            && self.h.at - at > (every * 5_000).max(long)
            // one that just came back has old pictures: this page has seen it connected long enough to know
            && self.ctx.there.with_value(|t| t.get(&c.id).is_some_and(|since| clock::now_ms() - since > (every * 3_000).max(180_000)))
            && self.up
        {
            self.add(
                false,
                fill(
                    w().camera_health.no_picture_from_since,
                    &[("name", &c.name), ("time", &since(at, self.tz))],
                ),
                w().camera_health.its_connected_but_sends_none.into(),
                w().camera_health.check_that_nothing_else_uses,
                Lead::Camera(c.id.clone()),
            );
        }
    }

    /// About to stop: its battery is low, or it is hot.
    pub(crate) fn power(&mut self, c: &CameraHealth) {
        let p = c.power.unwrap_or_default();
        if p.low() {
            self.add(
                false,
                fill(
                    w().camera_health.has_battery_and_isnt_plugged,
                    &[("name", &c.name), ("value2", &p.battery.unwrap_or(0))],
                ),
                w().camera_health.it_stops_recording_when_the.into(),
                w().camera_health.plug_it_in,
                Lead::Camera(c.id.clone()),
            );
        } else if p.hot {
            self.add(
                false,
                fill(w().camera_health.is_hot, &[("name", &c.name)]),
                w().camera_health.it_records_at_lower_quality.into(),
                w().camera_health.move_it_out_of_the,
                Lead::Camera(c.id.clone()),
            );
        }
    }
}

/// Why a camera may be offline, and what to do: (detail, what to do).
pub(crate) fn offline_words(c: &CameraHealth) -> (String, String) {
    let p = c.power.unwrap_or_default();
    match p.battery {
        Some(b) if b <= 20 && p.charging != Some(true) => (
            fill(w().camera_health.its_battery_was_at_and, &[("b", &b)]),
            w().camera_health.plug_it_in_and_start.into(),
        ),
        _ => (
            w().camera_health.a_phone_or_laptop_goes.into(),
            w().camera_health.check_that_its_on_plugged.into(),
        ),
    }
}
