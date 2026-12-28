//! A home's videos of a day, all its cameras', kept current.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_times::{end_of, vids};
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::adapters::home_clock::DAY;
use crate::adapters::interval::Interval;
use crate::adapters::page::visible;
use crate::adapters::{cache, clock};
use crate::models::day_list::{Load, Vid};
use domain::{Ms, Recording};
use leptos::prelude::*;
use std::collections::HashMap;

/// A home's videos of a day, all its cameras', kept current.
#[derive(Clone, Copy)]
pub(crate) struct DayVideos {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    /// its midnight, in the home's time zone
    pub day: RwSignal<Ms>,
    /// newest first
    pub all: RwSignal<Vec<Vid>>,
    pub state: RwSignal<Load>,
    /// the cameras (ids) whose list didn't come
    pub failed: RwSignal<Vec<String>>,
    /// a list read since, with videos that aren't in `all`: they go in when the person says so
    pub(crate) waiting: RwSignal<Option<Vec<Vid>>>,
    /// hours shown whole, and how many of each
    pub(crate) whole: RwSignal<HashMap<usize, usize>>,
    /// a newer read drops an older one
    pub(crate) turn: StoredValue<u32>,
    /// when each camera's whole list was read last
    pub(crate) whole_at: StoredValue<HashMap<String, Ms>>,
    /// the person did something, last
    pub(crate) touched: StoredValue<Ms>,
}

impl DayVideos {
    /// Follows `day` of the home while the page shows it: read on each connect, today again every
    /// 20 s while it's seen.
    pub(crate) fn follow(ctx: Ctx, home: HomeCtx, day: Ms) -> Self {
        let d = Self {
            ctx,
            home,
            day: RwSignal::new(day),
            all: RwSignal::new(vec![]),
            state: RwSignal::new(Load::Loading),
            failed: RwSignal::new(vec![]),
            waiting: RwSignal::new(None),
            whole: RwSignal::new(HashMap::new()),
            turn: StoredValue::new(0),
            whole_at: StoredValue::new(HashMap::new()),
            touched: StoredValue::new(0),
        };
        // the cameras it's read of: one that joined is read too
        let cameras = Memo::new(move |_| d.cameras());
        Effect::new(move |prev: Option<Ms>| {
            let day = d.day.get();
            ctx.connects.track();
            let some = cameras.with(|c| !c.is_empty());
            if prev != Some(day) {
                d.start_over();
            }
            if some {
                d.read(true);
            } else if ctx.fresh.get() {
                d.state.set(Load::Ready);
            }
            day
        });
        let timer = Interval::new(20_000, move || {
            // and 5 min into the next day: what ended at midnight
            let now = clock::now_ms();
            if ctx.connected.get_untracked() && visible() && d.day.get_untracked() + DAY + 300_000 > now {
                d.read(false);
            }
        });
        let timer = StoredValue::new_local(Some(timer));
        let seen = window_event_listener_untyped("visibilitychange", move |_| {
            if visible() && ctx.connected.get_untracked() && d.day.get_untracked() + DAY > clock::now_ms() {
                d.read(false);
            }
        });
        let hand = window_event_listener(leptos::ev::pointerdown, move |_| d.touched.set_value(clock::now_ms()));
        on_cleanup(move || {
            timer.set_value(None);
            seen.remove();
            hand.remove();
        });
        d
    }

    /// Another day: what was seen of it last time, at once.
    pub(crate) fn start_over(self) {
        self.whole.set(HashMap::new());
        self.whole_at.set_value(HashMap::new());
        self.waiting.set(None);
        self.failed.set(vec![]);
        let (home_id, day, tz) = (self.home_id(), self.day.get_untracked(), self.tz());
        let kept: Option<Vec<Recording>> = cache::get(&cache::videos_key(&home_id, day)).map(|k| k.1);
        self.state.set(if kept.is_some() { Load::Ready } else { Load::Loading });
        self.all.set(vids(kept.unwrap_or_default(), day, end_of(day, &tz), &tz));
    }
}
