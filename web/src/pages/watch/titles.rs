//! What the first page is called, on its tab and behind Back.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_times::day_ms;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::recap::recaps::Recaps;
use crate::actions::wording::days::page_day_title;
use crate::adapters::page;
use crate::locales::{fill, w};
use crate::models::want::Want;
use leptos::prelude::*;

/// What a camera's view says Back leads to: the day under it, or the first page.
pub(crate) fn back_label(ctx: Ctx, recaps: Recaps) -> Signal<String> {
    Signal::derive(move || {
        recaps
            .open
            .with(|o| o.as_ref().map(|(h, d)| (h.tz(), d.clone())))
            .map_or_else(
                || {
                    ctx.homes.with(|v| {
                        if let [one] = v.as_slice() {
                            one.name.clone()
                        } else {
                            w().watch.your_cameras.into()
                        }
                    })
                },
                |(tz, day)| day_ms(&day, &tz).map_or(day, |ms| page_day_title(ms, &tz, ctx.now.get())),
            )
    })
}

/// The tab's title: the home's name, while no camera or day is open.
pub(crate) fn home_title(
    ctx: Ctx,
    open: RwSignal<Option<(HomeCtx, Want)>>,
    recaps: Recaps,
    need_login: RwSignal<bool>,
    free_gate: RwSignal<bool>,
) {
    Effect::new(move |_| {
        if open.with(Option::is_some) || recaps.open.with(Option::is_some) || need_login.get() {
            return;
        }
        let t = if free_gate.get() {
            w().watch.watch_on_your_home_wi_2.into()
        } else {
            ctx.homes.with(|s| match s.as_slice() {
                [one] => fill(w().page.title_home, &[("name", &one.name)]),
                _ => w().watch.your_cameras_old_phone_home.into(),
            })
        };
        if let Some(d) = page::window().document() {
            d.set_title(&t);
        }
    });
}
