//! When an ended plan's videos go, and when viewing starts anew.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::wording::dates::month_day;
use crate::adapters::clock;
use crate::locales::w;
use crate::models::account_info::READ_ONLY_GRACE_SECS;
use leptos::prelude::*;

/// When the account's saved videos go, once its plan ended: "14 Jan".
pub(crate) fn plan_ended(ctx: Ctx) -> Option<String> {
    let since = ctx
        .account
        .with(|a| a.is_read_only().then_some(a.read_only_since))
        .filter(|_| !ctx.lan.get())?;
    let tz = ctx
        .homes
        .with(|v| v.first().map(|s| s.tz.clone()))
        .unwrap_or_else(clock::browser_tz);
    // "Thu 14 Jan" without its weekday
    Some(since.map_or_else(
        || w().health.health_30_days_after_it_ended.into(),
        |s| month_day((s.saturating_add(READ_ONLY_GRACE_SECS) as i64) * 1000, &tz),
    ))
}

/// The first of next month, when viewing starts anew: "1 Jan".
pub(crate) fn next_month(ctx: Ctx) -> String {
    let c = crate::adapters::home_clock::clock(ctx.now.get(), "");
    let m = if c[1] == 12 { 1 } else { c[1] + 1 };
    let mid = domain::days_from_civil(if c[1] == 12 { c[0] + 1 } else { c[0] }, m, 1)
        * crate::adapters::home_clock::DAY
        + crate::adapters::home_clock::DAY / 2;
    month_day(mid, "UTC")
}
