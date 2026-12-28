//! The stage: the video, or a picture, with what is on it.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::wording::times::hm;
use crate::adapters::clock;
use crate::components::icon;
use crate::components::playbar::controls::PlayBar;
use crate::components::playbar::gestures::fill_screen;
use crate::locales::{fill, w};
use crate::models::stage::Mode;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// The stage: the video, or a picture, with what it is on it.
pub(crate) fn stage(v: V) -> impl IntoView {
    let msg = Memo::new(move |_| v.message());
    let is_past = move || v.mode.with(|m| matches!(m, Mode::Past(_) | Mode::Summary(_)));
    let of_a_day = move || {
        v.mode
            .with(|m| matches!(m, Mode::Still(_) | Mode::Past(_) | Mode::Summary(_)))
    };
    let poster = move || {
        if of_a_day() {
            v.poster.get()
        } else {
            v.ctx.pics.latest.with(|m| m.get(&v.id.get()).map(|p| p.0.clone()))
        }
    };
    let dim = move || msg.with(|m| m.as_ref().is_some_and(|m| m.1));
    let off = move || msg.with(Option::is_some) && v.mode.with(|m| *m == Mode::Idle);
    let live = Memo::new(move |_| v.mode.with(|m| *m == Mode::Live) && v.frame.get() && msg.with(Option::is_none));
    let playing = move |_| {
        if v.frame.get_untracked() {
            return;
        }
        v.frame.set(true);
        match v.mode.get_untracked() {
            Mode::Live => v
                .ctx
                .frame
                .say(fill(w().view.ann_live, &[("name", &v.name.get_untracked())]), false),
            Mode::Past(p) => v.ctx.frame.say(
                fill(
                    w().view.ann_playing,
                    &[("time", &hm(p.start, &v.tz())), ("name", &v.name.get_untracked())],
                ),
                false,
            ),
            _ => {}
        }
    };
    let ended = move |_| v.ended.set(v.mode.with_untracked(|m| matches!(m, Mode::Past(_))));
    let full = move |_| {
        if let (Some(s), Some(x)) = (v.stage.get_untracked(), v.video.get_untracked()) {
            fill_screen(&s, &x);
        }
    };
    // over the live picture: "Stop watching", for a while after a touch
    let shown = RwSignal::new(false);
    let touch = StoredValue::new(0u32);
    let show = move |_| {
        if !live.get_untracked() {
            return;
        }
        shown.update(|s| *s = !*s);
        touch.update_value(|t| *t += 1);
        let mine = touch.get_value();
        spawn_local(async move {
            clock::sleep(8_000).await;
            if touch.try_get_value() == Some(mine) {
                shown.try_set(false);
            }
        });
    };
    view! {
        <div class="stage" class:off=off node_ref=v.stage>
            <video node_ref=v.video playsinline muted on:playing=playing on:ended=ended on:seeking=move |_| v.ended.set(false)></video>
            {move || (!v.frame.get()).then(|| poster().map(|u| view! { <img class="poster" src=u alt="" /> }))}
            <div class="dim" class:on=dim></div>
            <Show when=move || is_past() && v.frame.get()>
                <PlayBar video=v.video whole=v.stage len=Signal::derive(move || v.len.get().map(|s| s as f64)) quiet=Signal::derive(move || msg.with(Option::is_some)) />
            </Show>
            {move || v.mode.with(|m| if let Mode::Still(p) = m { Some(p.clone()) } else { None }).map(|p| view! {
                <button class="bare bigplay" aria-label=w().view.play on:click=move |_| v.play(p.clone(), false)>{icon::play()}</button>
            })}
            {move || msg.get().map(|(n, _)| view! {
                <div class="msg">
                    <p class="t">{off().then(icon::offline)}<span>{n.title}</span></p>
                    {(!n.line.is_empty()).then(|| view! { <p>{n.line}</p> })}
                    {n.retry.then(|| view! { <button class="onpic" on:click=move |_| v.retry()>{w().shared.try_again}</button> })}
                </div>
            })}
            <Show when=move || live.get()>
                <div class="livebar" class:on=shown on:click=show>
                    <button class="onpic stopwatch" on:click=move |_| v.stop_live(true)>{w().view.stop_watching}</button>
                    <button class="bare fs" aria-label=w().view.full_screen title=w().view.full_screen on:click=full>{icon::full_screen()}</button>
                </div>
            </Show>
        </div>
    }
}
