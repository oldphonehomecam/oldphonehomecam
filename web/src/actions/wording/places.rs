//! Where videos are kept and how long, in words, and what is asked before that changes.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::wording::lists::and;
use crate::locales::{fill, w};
use domain::StoragePlaces;
use leptos::prelude::*;

/// "at home and in the cloud"
pub(crate) fn places_words(p: StoragePlaces, has_cloud: bool, heading: bool) -> String {
    let mut places = Vec::new();
    for (on, title, inline) in [
        (p.home, w().retention.at_home_2, w().retention.at_home),
        (
            p.cloud && has_cloud,
            w().retention.in_the_cloud_2,
            w().retention.in_the_cloud,
        ),
        (p.camera, w().retention.on_the_camera, w().retention.on_camera_inline),
    ] {
        if on {
            places.push(if heading && places.is_empty() { title } else { inline }.into());
        }
    }
    if places.is_empty() {
        if heading {
            w().retention.nowhere
        } else {
            w().retention.nowhere_inline
        }
        .into()
    } else {
        and(&places)
    }
}

/// What the cloud keeps at most, in days: the plan's.
pub(crate) fn cloud_cap(ctx: Ctx) -> Option<u32> {
    (!ctx.lan.get())
        .then(|| ctx.account.with(|a| a.limits.retention_days))
        .filter(|d| *d > 0)
}

/// Before changing where videos are kept: what is deleted, and what the yes is called.
pub(crate) fn places_question(
    ctx: Ctx,
    was: StoragePlaces,
    to: StoragePlaces,
    has_cloud: bool,
    camera: Option<&str>,
) -> Option<(String, (&'static str, &'static str))> {
    if was.cloud && !to.cloud && has_cloud {
        let text = camera.map_or_else(
            || w().retention.delete_cloud.to_string(),
            |name| fill(w().camera_settings.delete_camera_cloud, &[("name", &name)]),
        );
        let next = if to.home {
            Some(w().retention.new_video_home)
        } else if to.camera {
            Some(w().retention.new_video_camera)
        } else {
            None
        };
        let text = next.map_or_else(
            || text.clone(),
            |next| fill(w().shared.sentences, &[("first", &text), ("last", &next)]),
        );
        return Some((text, (w().retention.delete_and_save, w().settings.saving)));
    }
    // the home computer lets go only of what the cloud has
    (was.home && !to.home && to.cloud && has_cloud).then(|| {
        let text = cloud_cap(ctx).map_or_else(
            || w().retention.drop_home_copies.into(),
            |n| {
                let template = if crate::locales::lang().one(i64::from(n)) {
                    w().retention.drop_home_copies_one
                } else {
                    w().retention.drop_home_copies_other
                };
                fill(template, &[("n", &n)])
            },
        );
        (text, (w().camera_settings.turn_off, w().settings.saving))
    })
}

/// "30 days", "until space runs low"
pub(crate) fn days_words(d: u32, cloud: bool, heading: bool) -> String {
    if d == 0 {
        return match (cloud, heading) {
            (true, true) => w().retention.as_long_heading,
            (true, false) => w().retention.as_long_as_possible,
            (false, true) => w().retention.space_low_heading,
            (false, false) => w().retention.until_space_runs_low,
        }
        .into();
    }
    let template = if crate::locales::lang().one(i64::from(d)) {
        w().retention.days_one
    } else {
        w().retention.days_other
    };
    fill(template, &[("n", &d)])
}
