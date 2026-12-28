//! The line about a home's yesterday, on the first page.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::recap::read_recap::{kept_recap, read_recap, seen_key};
use crate::actions::recap::recap_words::film_seconds;
use crate::actions::recap::recaps::Recaps;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::videos::videos;
use crate::adapters::home_clock::{DAY, midnight, stamp};
use crate::adapters::{clock, storage};
use crate::components::icon;
use crate::components::recap::pictures::Collage;
use crate::locales::{fill, w};
use domain::DayRecap;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// The home's yesterday, summed up, when our server did: one line, until it was opened here. It also
/// opens the day page an address asks for, once its home shows.
#[component]
pub(crate) fn RecapLine(home: HomeCtx) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let recaps = expect_context::<Recaps>();
    let home_id = move || home.info.with(|s| s.id.clone());
    let yesterday = Memo::new(move |_| {
        let tz = home.tz();
        stamp(midnight(midnight(ctx.now.get(), &tz) - DAY / 2, &tz), &tz, false)
    });
    let recap = read_yesterday(ctx, home, yesterday);
    // the day page the address asked for
    Effect::new(move |_| {
        let Some((want, day, only)) = recaps.wanted.get() else {
            return;
        };
        if want.as_ref().is_none_or(|w| *w == home_id()) {
            recaps.wanted.set(None);
            recaps.only.set(only);
            recaps.open.set(Some((home, day)));
        }
    });
    let opened = Memo::new(move |_| {
        recaps.open.track();
        storage::local_get(&seen_key(&home_id())).is_some_and(|d| d >= yesterday.get())
    });
    move || {
        let r = recap.get().filter(|_| !opened.get())?;
        let day = r.day.clone();
        let (film, n) = (r.video, r.cameras.iter().map(|c| c.videos as usize).sum::<usize>());
        let has_film = film.is_some() && !ctx.quota_hit.get();
        let words = film.as_ref().filter(|_| has_film).map_or_else(
            || fill(w().recap.yesterday, &[("value", &videos(n, true))]),
            |f| {
                film_seconds(
                    f.secs,
                    w().recap.yesterday_seconds_one,
                    w().recap.yesterday_seconds_other,
                )
            },
        );
        let picture = film
            .and_then(|f| f.picture)
            .or_else(|| r.moments.first().map(|m| m.picture.clone()));
        Some(view! {
            <button type="button" class="bare recapline" on:click=move |_| recaps.show(home, day.clone(), has_film)>
                <span class="pic">{picture.map(|h| view! { <Collage hash=h /> })}{has_film.then(|| view! { <span class="go">{icon::play()}</span> })}</span>
                <span class="t">{words}</span>
                <span class="go">{icon::next()}</span>
            </button>
        })
    }
}

/// What the server made of the home's yesterday: as this browser saw it last, then as it is now.
pub(crate) fn read_yesterday(ctx: Ctx, home: HomeCtx, yesterday: Memo<String>) -> RwSignal<Option<DayRecap>> {
    let recap = RwSignal::new(None::<DayRecap>);
    let since = clock::now_ms();
    Effect::new(move |_| {
        let (day, home_id) = (yesterday.get(), home.info.with(|s| s.id.clone()));
        if recap.with_untracked(|r| r.as_ref().is_none_or(|r| r.day != day)) {
            recap.set(kept_recap(&home_id, &day));
        }
        if !ctx.connected.get() {
            return;
        }
        ctx.connects.track();
        spawn_local(async move {
            let Ok(r) = read_recap(ctx, home_id, day).await else {
                return;
            };
            // one that comes late would move what is being read: it's there the next time
            let had = recap.try_with_untracked(Option::is_some) == Some(true);
            if (had || clock::now_ms() - since < 2_500) && recap.try_with_untracked(|was| *was != r) == Some(true) {
                recap.set(r);
            }
        });
    });
    recap
}
