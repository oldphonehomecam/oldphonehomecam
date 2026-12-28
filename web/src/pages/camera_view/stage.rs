//! The stage: the video, or a picture, with what is on it.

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
    let st = v.stage;
    let msg = Memo::new(move |_| v.message());
    let is_past = move || st.mode.with(|m| matches!(m, Mode::Past(_) | Mode::Summary(_)));
    let of_a_day = move || {
        st.mode
            .with(|m| matches!(m, Mode::Still(_) | Mode::Past(_) | Mode::Summary(_)))
    };
    let poster = move || {
        if of_a_day() {
            st.poster.get()
        } else {
            v.ctx.pics.latest.with(|m| m.get(&v.id.get()).map(|p| p.0.clone()))
        }
    };
    let dim = move || msg.with(|m| m.as_ref().is_some_and(|m| m.1));
    let off = move || msg.with(Option::is_some) && st.mode.with(|m| *m == Mode::Idle);
    let live = Memo::new(move |_| st.mode.with(|m| *m == Mode::Live) && st.frame.get() && msg.with(Option::is_none));
    let playing = move |_| {
        if st.frame.get_untracked() {
            return;
        }
        st.frame.set(true);
        let name = v.name.get_untracked();
        match st.mode.get_untracked() {
            Mode::Live => v.ctx.frame.say(fill(w().view.ann_live, &[("name", &name)]), false),
            Mode::Past(p) => {
                let time = hm(p.start, &v.tz());
                v.ctx
                    .frame
                    .say(fill(w().view.ann_playing, &[("time", &time), ("name", &name)]), false);
            }
            _ => {}
        }
    };
    let ended = move |_| st.ended.set(st.mode.with_untracked(|m| matches!(m, Mode::Past(_))));
    let full = move |_| {
        if let (Some(s), Some(x)) = (st.area.get_untracked(), st.video.get_untracked()) {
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
        <div class="stage" class:off=off node_ref=st.area>
            <video node_ref=st.video playsinline muted on:playing=playing on:ended=ended on:seeking=move |_| st.ended.set(false)></video>
            {move || (!st.frame.get()).then(|| poster().map(|u| view! { <img class="poster" src=u alt="" /> }))}
            <div class="dim" class:on=dim></div>
            <Show when=move || is_past() && st.frame.get()>
                <PlayBar video=st.video whole=st.area len=Signal::derive(move || st.len.get().map(|s| s as f64)) quiet=Signal::derive(move || msg.with(Option::is_some)) />
            </Show>
            {move || st.mode.with(|m| if let Mode::Still(p) = m { Some(p.clone()) } else { None }).map(|p| view! {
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
