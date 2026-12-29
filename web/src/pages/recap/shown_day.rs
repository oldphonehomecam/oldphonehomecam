//! The day the page shows: of which home, its videos, and what the server made of it.

use crate::actions::day::day_times::day_ms;
use crate::actions::day::day_videos::DayVideos;
use crate::actions::recap::recaps::Recaps;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::days::page_day_title;
use crate::actions::wording::videos::videos;
use crate::adapters::home_clock::{midnight, stamp};
use crate::adapters::page::focus_soon;
use crate::adapters::{clock, page};
use crate::locales::{fill, w};
use crate::models::day_list::Load;
use domain::{DayRecap, Ms};
use leptos::prelude::*;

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
