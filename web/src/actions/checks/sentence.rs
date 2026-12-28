//! How a home is, in a sentence.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::wording::lists::and;
use crate::actions::wording::times::since;
use crate::locales::{fill, w};
use crate::models::problem::{Lead, Problem};
use leptos::prelude::*;

/// How the home is, in a sentence: its icon's kind ("bad", "todo", "ok", "unknown"), the words, and more
/// after them.
pub(crate) fn sentence(ctx: Ctx, home: HomeCtx, list: &[Problem]) -> (&'static str, String, String) {
    if ctx.starting.get()
        || (ctx.connected.get()
            && (!ctx.fresh.get() || (home.health.with(Option::is_none) && !home.check_failed.get())))
    {
        return ("unknown", w().health.checking.into(), String::new());
    }
    if !ctx.connected.get() || home.health.with(Option::is_none) {
        return (
            "unknown",
            w().health.not_known_right_now.into(),
            fill(
                w().health.last_checked,
                &[("time", &since(ctx.listed_at.get(), &home.tz()))],
            ),
        );
    }
    if let Some(first) = list.first() {
        return first_problem(home, first, list);
    }
    let names: Vec<String> = home.info.with(|s| {
        s.cameras
            .iter()
            .filter(|c| !c.pending && !c.settings.retired)
            .map(|c| c.name.clone())
            .collect()
    });
    // at home, cameras that record straight to the cloud aren't seen
    let count = if ctx.lan.get() && home.info.with(|s| s.cloud) {
        w().camera_health.cameras_are_on
    } else {
        w().camera_health.all_cameras_on
    };
    let words = match names.as_slice() {
        [] => String::new(),
        [one] => fill(w().camera_health.is_on, &[("one", &one)]),
        [a, b] => fill(w().camera_health.and_are_on, &[("a", &a), ("b", &b)]),
        v => fill(count, &[("n", &v.len())]),
    };
    if names.is_empty() {
        return ("none", String::new(), String::new());
    }
    ("ok", words, String::new())
}

/// The sentence of a home with problems: the first one, and how many more.
pub(crate) fn first_problem(home: HomeCtx, first: &Problem, list: &[Problem]) -> (&'static str, String, String) {
    // several offline: one sentence for them
    let off: Vec<String> = list
        .iter()
        .filter(|p| p.broken && matches!(p.lead, Lead::Camera(_)))
        .filter_map(|p| {
            if let Lead::Camera(id) = &p.lead {
                home.info
                    .with(|s| s.cameras.iter().find(|c| c.id == *id).map(|c| c.name.clone()))
            } else {
                None
            }
        })
        .collect();
    let kind = if first.broken { "bad" } else { "todo" };
    let (what, said) = match off.len() {
        2 if first.broken && matches!(first.lead, Lead::Camera(_)) => {
            (fill(w().camera_health.are_offline, &[("value", &and(&off))]), 2)
        }
        n @ 3.. if first.broken && matches!(first.lead, Lead::Camera(_)) => {
            (fill(w().camera_health.cameras_are_offline, &[("n", &n)]), n)
        }
        // shorter than on the sheet: it stands on one line
        _ => (first.short_headline.as_ref().unwrap_or(&first.headline).clone(), 1),
    };
    let more = list.len() - said;
    (
        kind,
        what,
        if more > 0 {
            fill(w().health.and_more, &[("more", &more)])
        } else {
            String::new()
        },
    )
}
