//! How current the things to check are.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::checks::open_checks::Checks;
use crate::actions::homes::ctx::Ctx;
use crate::actions::wording::times::since;
use crate::locales::{fill, w};
use leptos::prelude::*;

/// How current the list is: (sign, headline, line, "Try now").
pub(crate) type Current = (&'static str, &'static str, String, bool);

/// How current the list is, when that isn't simply "checked just now".
pub(crate) fn how_current(ctx: Ctx, n: Checks) -> Option<Current> {
    let home = n.home;
    if !ctx.connected.get() {
        let headline = if ctx.starting.get() {
            w().health.checking
        } else {
            w().health.not_known_right_now
        };
        return Some((
            "unknown",
            headline,
            fill(
                w().health.last_checked_2,
                &[("time", &since(ctx.listed_at.get(), &home.tz()))],
            ),
            false,
        ));
    }
    if home.health.with(Option::is_none) {
        return Some(if home.check_failed.get() {
            (
                "unknown",
                w().health.couldnt_check,
                w().health.the_cameras_may_still_work.into(),
                true,
            )
        } else {
            ("unknown", w().health.checking, String::new(), false)
        });
    }
    n.list
        .with(Vec::is_empty)
        .then(|| ("ok", w().health.nothing_to_check, String::new(), false))
}
