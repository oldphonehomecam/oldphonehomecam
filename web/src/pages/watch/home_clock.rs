//! A home's day, and its clock.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_videos::DayVideos;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::wording::times::hm;
use crate::adapters::clock;
use crate::adapters::home_clock::midnight;
use crate::locales::{fill, w};
use leptos::prelude::*;

/// Today's videos of the home, and when midnight passes with the page open, the new day's.
pub(crate) fn follow_today(ctx: Ctx, home: HomeCtx) -> DayVideos {
    let today = DayVideos::follow(
        ctx,
        home,
        midnight(clock::now_ms(), &home.info.with_untracked(|s| s.tz.clone())),
    );
    // midnight passed with the page open: the new day
    Effect::new(move |_| {
        let now = today.today();
        if today.day.get_untracked() != now {
            today.day.set(now);
        }
    });
    today
}

/// Its clock differs from this device's: what time it is there.
pub(crate) fn clock_there(ctx: Ctx, home: HomeCtx) -> Option<String> {
    let (tz, now) = (home.tz(), ctx.now.get());
    (hm(now, &tz) != hm(now, "")).then(|| fill(w().watch.home_time, &[("time", &hm(now, &tz))]))
}
