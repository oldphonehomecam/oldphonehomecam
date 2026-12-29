//! A camera that is offline: what it says, why it may be, and what to do.

use crate::actions::checks::look::Look;
use crate::actions::wording::times::since;
use crate::locales::{fill, w};
use crate::models::problem::{Lead, Problem};
use domain::CameraHealth;

impl Look<'_> {
    /// Offline, or never connected yet; nothing while it only just joined.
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
                w().camera_health.never_connected_todo,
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
}

/// Why a camera may be offline, and what to do: (detail, what to do).
pub(crate) fn offline_words(c: &CameraHealth) -> (String, String) {
    let p = c.power.unwrap_or_default();
    match p.battery {
        Some(b) if b <= 20 && p.charging != Some(true) => (
            fill(w().camera_health.battery_ran_out_detail, &[("b", &b)]),
            w().camera_health.battery_ran_out_todo.into(),
        ),
        _ => (
            w().camera_health.offline_detail.into(),
            w().camera_health.offline_todo.into(),
        ),
    }
}
