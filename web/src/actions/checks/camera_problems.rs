//! What needs a look with a camera that is connected: no picture comes, or it is about to stop.

use crate::actions::checks::look::Look;
use crate::actions::wording::times::since;
use crate::adapters::clock;
use crate::locales::{fill, w};
use crate::models::problem::Lead;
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
                    w().camera_health.no_picture_since,
                    &[("name", &c.name), ("time", &since(at, self.tz))],
                ),
                w().camera_health.no_picture_detail.into(),
                w().camera_health.no_picture_todo,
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
                    w().camera_health.low_battery,
                    &[("name", &c.name), ("value2", &p.battery.unwrap_or(0))],
                ),
                w().camera_health.low_battery_detail.into(),
                w().camera_health.plug_it_in,
                Lead::Camera(c.id.clone()),
            );
        } else if p.hot {
            self.add(
                false,
                fill(w().camera_health.is_hot, &[("name", &c.name)]),
                w().camera_health.hot_detail.into(),
                w().camera_health.hot_todo,
                Lead::Camera(c.id.clone()),
            );
        }
    }
}
