//! How a camera and the home computer's disk are, in words.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::wording::dates::short_day;
use crate::actions::wording::lengths::gb;
use crate::locales::{fill, w};
use domain::Disk;

/// "Last heard 3 h ago", or that it wasn't yet.
pub(crate) fn ago_or_never(ctx: Ctx, seen: i64, tz: &str) -> String {
    if seen > 0 {
        fill(w().camera_health.last_heard, &[("time", &ctx.ago(seen, tz))])
    } else {
        w().camera_health.not_heard_yet.into()
    }
}

/// A camera's state in More details: "Online · battery 54%, saving power", "Offline · seen 3 h
/// ago (battery was 100%)".
pub(crate) fn camera_now(ctx: Ctx, c: &domain::CameraHealth, tz: &str) -> String {
    let p = c.power.unwrap_or_default();
    if c.pending {
        return w().camera_health.waits_for_the_owner.into();
    }
    if !c.online {
        let state = if c.retired {
            w().camera_health.put_away
        } else {
            w().health.offline
        };
        let seen = if c.seen > 0 {
            fill(w().camera_health.last_heard_2, &[("time", &ctx.ago(c.seen, tz))])
        } else {
            String::new()
        };
        let battery = p
            .battery
            .map_or_default(|b| fill(w().camera_health.battery_was, &[("b", &b)]));
        return fill(
            w().camera_health.camera_offline_status,
            &[("state", &state), ("last_heard", &seen), ("battery", &battery)],
        );
    }
    let mut parts = vec![];
    parts.extend(p.battery.map(|b| {
        fill(
            if p.charging == Some(true) {
                w().camera_health.battery_charging
            } else {
                w().camera_health.battery
            },
            &[("b", &b)],
        )
    }));
    parts.extend(p.hot.then(|| w().camera_trouble.hot.to_string()));
    parts.extend(p.saver.then(|| w().camera_health.saving_power.to_string()));
    if parts.is_empty() {
        w().health.connected.into()
    } else {
        fill(
            w().health.connected_2,
            &[("value", &parts.join(w().shared.list_separator))],
        )
    }
}

/// "Moved 1 min ago · picture just now"
pub(crate) fn camera_activity(ctx: Ctx, c: &domain::CameraHealth, tz: &str) -> String {
    let when = |t: Option<domain::Ms>| t.filter(|&t| t > 0).map(|t| ctx.ago(t, tz));
    let moved = when(c.last_recording).map_or_else(
        || w().camera_health.no_movement_yet.to_string(),
        |a| fill(w().camera_health.moved, &[("a", &a)]),
    );
    let picture = when(c.last_still).map_or_else(
        || w().camera_health.no_picture_yet.to_string(),
        |a| fill(w().camera_health.picture, &[("a", &a)]),
    );
    fill(
        w().camera_health.camera_activity,
        &[("moved", &moved), ("picture", &picture)],
    )
}

/// "173.6 GB free of 929.5 GB", and "Keeps 92.9 GB free. Video since Sun 13 Dec."
pub(crate) fn space(d: &Disk, tz: &str) -> (String, String) {
    let floor = gb(d.floor);
    let more = d.oldest_video.map_or_else(
        || fill(w().health.disk_retention, &[("floor", &floor)]),
        |t| {
            fill(
                w().health.disk_retention_oldest,
                &[("floor", &floor), ("date", &short_day(t, tz))],
            )
        },
    );
    (
        fill(w().health.free_of, &[("size", &gb(d.free)), ("size2", &gb(d.total))]),
        more,
    )
}
