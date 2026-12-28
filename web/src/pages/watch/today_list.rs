//! Today's videos on the first page.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_videos::DayVideos;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::videos::videos;
use crate::adapters::home_clock::{DAY, midnight};
use crate::components::day::hours::Hours;
use crate::components::day::strip::DayStrip;
use crate::components::day::video_card::VidCard;
use crate::components::day::videos::Videos;
use crate::locales::{fill, w};
use crate::models::day_list::{Load, Vid};
use domain::Ms;
use leptos::prelude::*;

/// Today's videos on the first page, going on into yesterday when there are few. With several homes,
/// each one's newest, and its days.
#[component]
pub(crate) fn TodayList(
    home: HomeCtx,
    today: DayVideos,
    several: Memo<bool>,
    open: Callback<Vid>,
    open_day: Callback<Ms>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let none = Signal::stored(None::<String>);
    let playing = Signal::stored(None::<(String, String)>);
    let nothing = Callback::new(|()| ());
    let n = Memo::new(move |_| today.all.with(Vec::len));
    let ready = Memo::new(move |_| today.state.get() == Load::Ready);
    let head = move || {
        view! {
            <div class="sec-head"><h2>{w().dates.date_today}</h2><span class="hint">{move || (ready.get() && n.get() > 0).then(|| videos(n.get(), false))}</span></div>
            <DayStrip d=today go=Callback::new(move |d: Ms| if several.get_untracked() || d != today.day.get_untracked() { open_day.run(d) }) />
        }
    };
    // few today: some of yesterday's, so that midnight doesn't cut the evening off
    let few = Memo::new(move |_| ready.get() && n.get() < 6);
    let yesterday = move || {
        let tz = home.info.with_untracked(|s| s.tz.clone());
        let before = DayVideos::follow(ctx, home, midnight(today.day.get_untracked() - DAY / 2, &tz));
        let some = Memo::new(move |_| {
            before.all.with(|v| {
                v.iter()
                    .take(6usize.saturating_sub(n.get()))
                    .cloned()
                    .collect::<Vec<_>>()
            })
        });
        view! {
            <Show when=move || !some.with(Vec::is_empty)>
                <section class="hour">
                    <h3><span>{w().dates.date_yesterday}</span><button class="quiet" on:click=move |_| open_day.run(before.day.get_untracked())>{w().watch.all_of_yesterday}</button></h3>
                    <div class="vids">
                        <For each=move || some.get() key=|v| (v.p.camera.clone(), v.p.id.clone(), v.p.rev) let:v><VidCard d=before v=v place=Signal::stored(true) playing=playing open=open /></For>
                    </div>
                </section>
            </Show>
        }
    };
    move || {
        if several.get() {
            let newest = Memo::new(move |_| today.all.with(|v| v.iter().take(3).cloned().collect::<Vec<_>>()));
            view! {
                {head()}
                <div class="vids"><For each=move || newest.get() key=|v| (v.p.camera.clone(), v.p.id.clone(), v.p.rev, v.p.open) let:v><VidCard d=today v=v place=Signal::stored(true) playing=playing open=open /></For></div>
                <Show when=move || ready.get() && n.get() == 0><p class="hint">{w().watch.no_videos_yet_today}</p></Show>
                <Show when=move || { n.get() > 3 }><button class="quiet" on:click=move |_| open_day.run(today.day.get_untracked())>{move || fill(w().watch.all_today, &[("count", &n.get())])}</button></Show>
            }
            .into_any()
        } else {
            view! {
                <div class="daybox">{head()}<Hours d=today camera=none /></div>
                <Videos d=today camera=none playing=playing open=open all=nothing said=true />
                <Show when=move || few.get()>{yesterday}</Show>
            }
            .into_any()
        }
    }
}
