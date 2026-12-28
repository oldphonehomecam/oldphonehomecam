//! The day the page shows: of which home, its videos, and what the server made of it.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_times::day_ms;
use crate::actions::day::day_videos::DayVideos;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::recap::read_recap::{kept_recap, read_recap, seen_key};
use crate::actions::recap::recaps::Recaps;
use crate::actions::wording::days::page_day_title;
use crate::actions::wording::videos::videos;
use crate::adapters::home_clock::{midnight, stamp};
use crate::adapters::page::focus_soon;
use crate::adapters::{clock, page, storage};
use crate::locales::{fill, w};
use crate::models::day_list::Load;
use domain::{DayRecap, Ms};
use leptos::prelude::*;
use leptos::task::spawn_local;

/// The day the page shows: of which home, its videos, and what the server made of it.
#[derive(Clone, Copy)]
pub(crate) struct ShownDay {
    pub(crate) ctx: Ctx,
    pub(crate) recaps: Recaps,
    pub(crate) home: HomeCtx,
    /// as the address writes it
    pub(crate) day: Memo<String>,
    /// its midnight
    pub(crate) ms: Memo<Ms>,
    pub(crate) d: DayVideos,
    pub(crate) only: Signal<Option<String>>,
    /// what the server made of it
    pub(crate) recap: RwSignal<Option<DayRecap>>,
}

impl ShownDay {
    pub(crate) fn new(ctx: Ctx, recaps: Recaps, home: HomeCtx) -> Self {
        let tz = move || home.info.with_untracked(|s| s.tz.clone());
        let day = Memo::new(move |was: Option<&String>| {
            recaps
                .open
                .with(|o| o.as_ref().map(|o| o.1.clone()))
                .or_else(|| was.cloned())
                .unwrap_or_default()
        });
        let ms = Memo::new(move |_| day_ms(&day.get(), &tz()).unwrap_or_else(|| midnight(clock::now_ms(), &tz())));
        let d = DayVideos::follow(ctx, home, ms.get_untracked());
        Effect::new(move |_| {
            let ms = ms.get();
            if d.day.get_untracked() != ms {
                d.day.set(ms);
            }
        });
        Self {
            ctx,
            recaps,
            home,
            day,
            ms,
            d,
            only: recaps.only.into(),
            recap: RwSignal::new(None::<DayRecap>),
        }
    }

    /// The day's title, on the page and on the browser's tab.
    pub(crate) fn titled(self) -> Signal<String> {
        let Self { ctx, home, ms, .. } = self;
        let title = Signal::derive(move || page_day_title(ms.get(), &home.tz(), ctx.now.get()));
        Effect::new(move |_| {
            if let Some(d) = page::window().document() {
                d.set_title(&fill(w().page.title_recap, &[("date", &title.get())]));
            }
        });
        title
    }

    pub(crate) fn follow_recap(self) {
        let Self {
            ctx,
            recaps,
            home,
            day,
            d,
            recap,
            ..
        } = self;
        Effect::new(move |_| {
            ctx.connects.track();
            let (day, home_id) = (day.get(), home.info.with_untracked(|s| s.id.clone()));
            let today = d.is_today();
            if !today && storage::local_get(&seen_key(&home_id)).is_none_or(|was| was < day) {
                storage::local_set(&seen_key(&home_id), &day);
            }
            if recap.with_untracked(|r| r.as_ref().is_none_or(|r| r.day != day)) {
                recap.set(kept_recap(&home_id, &day));
            }
            if today {
                return;
            }
            spawn_local(async move {
                // an older home computer, or none that sums up its days: nothing is said
                let Ok(r) = read_recap(ctx, home_id, day.clone()).await else {
                    return;
                };
                if day
                    == recaps
                        .open
                        .with_untracked(|o| o.as_ref().map(|o| o.1.clone()))
                        .unwrap_or_default()
                    && recap.try_with_untracked(|was| *was != r) == Some(true)
                {
                    recap.set(r);
                }
            });
        });
    }

    /// The person has more than one home.
    pub(crate) fn several(self) -> bool {
        self.ctx.homes.with(|v| v.len() > 1)
    }

    pub(crate) fn go(self, to: Ms) {
        let Self { recaps, home, .. } = self;
        // with one home, today is the first page
        if to >= self.d.today() && !self.several() {
            recaps.back();
        } else {
            recaps.go(
                stamp(to, &home.info.with_untracked(|s| s.tz.clone()), false),
                recaps.only.get_untracked(),
            );
            focus_soon(".week [aria-current]");
        }
    }

    /// Whose videos these are, and how many.
    pub(crate) fn head(self) -> impl IntoView {
        let Self { d, only, .. } = self;
        let n = d.all.with(|v| {
            v.iter()
                .filter(|v| only.with(|c| c.as_ref().is_none_or(|c| *c == v.p.camera)))
                .count()
        });
        let who = only
            .get()
            .map_or_else(|| w().recap.all_cameras.to_string(), |c| d.name_of(&c));
        view! { <div class="sec-head"><h2 translate="no">{who}</h2><span class="hint">{(d.state.get() == Load::Ready && n > 0).then(|| videos(n, false))}</span></div> }
    }
}
