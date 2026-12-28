//! A day's videos, by hour.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_videos::DayVideos;
use crate::actions::wording::videos::videos;
use crate::adapters::page;
use crate::locales::{fill, w};
use crate::models::day_list::{Group, Load, Vid};
use crate::services::day_groups::{NEWEST, groups};
use leptos::prelude::*;

/// The day's videos, by hour. `place`: with the camera's name under each.
#[component]
pub(crate) fn Videos(
    d: DayVideos,
    camera: Signal<Option<String>>,
    playing: Signal<Option<(String, String)>>,
    open: Callback<Vid>,
    all: Callback<()>,
    /// the page says above who is offline
    #[prop(optional)]
    said: bool,
) -> impl IntoView {
    let place = Signal::derive(move || {
        camera.with(Option::is_none)
            && d.home
                .info
                .with(|s| s.cameras.iter().filter(|c| !c.pending).count() > 1)
    });
    let list = Memo::new(move |_| {
        let v = camera.with(|c| d.of(c.as_deref()));
        d.whole.with(|w| groups(&v, w, if d.is_today() { NEWEST } else { 0 }))
    });
    let hours = Memo::new(move |_| list.with(|g| g.iter().map(|g| g.hour).collect::<Vec<_>>()));
    let news = Memo::new(move |_| camera.with(|c| d.news(c.as_deref())));
    let l = VideoList {
        d,
        camera,
        playing,
        open,
        all,
        said,
        place,
        list,
    };
    let shapes = || {
        (0..6).map(|_| view! { <div class="vid"><span class="pic sk"></span><span class="cap"><i class="sk"></i></span></div> }).collect_view()
    };
    view! {
        {move || (news.get() > 0).then(|| {
            let n = news.get();
            let template = if crate::locales::lang().one(n as i64) { w().day.new_one } else { w().day.new_other };
            view! { <button class="secondary news" on:click=move |_| { d.show_news(); page::window().scroll_to_with_x_and_y(0.0, 0.0); }>{fill(template, &[("value", &videos(n, false))])}</button> }
        })}
        {move || l.missing().into_iter().map(|w| view! { <p class="listnote">{w}</p> }).collect_view()}
        {move || l.failed()}
        {move || match d.state.get() {
            Load::Loading => view! { <div class="vids" aria-hidden="true">{shapes()}</div> }.into_any(),
            Load::Lost => view! { <div class="empty"><h3>{w().day.not_connected}</h3><p>{w().day.the_videos_show_when_the}</p></div> }.into_any(),
            Load::Failed(e) => view! {
                <div class="empty"><h3>{w().day.the_videos_didnt_load}</h3><p>{e}</p><button class="secondary" on:click=move |_| d.read(true)>{w().shared.try_again}</button></div>
            }.into_any(),
            Load::Ready => view! {
                {move || hours.with(Vec::is_empty).then(|| l.empty())}
                <For each=move || hours.get() key=|h| *h let:h>{l.group(h)}</For>
            }.into_any(),
        }}
    }
}

/// What the parts of a day's list share.
#[derive(Clone, Copy)]
pub(crate) struct VideoList {
    pub(crate) d: DayVideos,
    pub(crate) camera: Signal<Option<String>>,
    pub(crate) playing: Signal<Option<(String, String)>>,
    pub(crate) open: Callback<Vid>,
    pub(crate) all: Callback<()>,
    pub(crate) said: bool,
    pub(crate) place: Signal<bool>,
    pub(crate) list: Memo<Vec<Group>>,
}
