//! One video of a day's list.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::ask_day::is_recording;
use crate::actions::day::day_times::video_secs;
use crate::actions::day::day_videos::DayVideos;
use crate::actions::wording::lengths::length;
use crate::actions::wording::videos::seen_words;
use crate::components::day::video_picture::VidPic;
use crate::components::icon;
use crate::locales::{fill, w};
use crate::models::day_list::Vid;
use crate::services::day_words::minutes;
use leptos::prelude::*;

/// One video of the list: its picture, its length, when, where and what.
#[component]
pub(crate) fn VidCard(
    d: DayVideos,
    v: Vid,
    place: Signal<bool>,
    playing: Signal<Option<(String, String)>>,
    open: Callback<Vid>,
) -> impl IntoView {
    let p = v.p.clone();
    let secs = video_secs(d, &p);
    let name = {
        let c = p.camera.clone();
        Memo::new(move |_| d.name_of(&c))
    };
    let on = {
        let key = (p.camera.clone(), p.id.clone());
        Memo::new(move |_| playing.with(|x| x.as_ref() == Some(&key)))
    };
    let live = {
        let p = p.clone();
        Memo::new(move |_| p.open && is_recording(d, &p))
    };
    let (seen, is_open, time, hour) = (seen_words(&p, false), p.open, v.time.clone(), v.hour);
    let label = {
        let (seen, time) = (seen_words(&p, true), time.clone());
        move || {
            let what = if !is_open {
                length(secs, true)
            } else if live.get() {
                w().day.recording_now.into()
            } else {
                w().day.the_end_is_missing.into()
            };
            let template = if seen.is_empty() {
                w().day.video_label
            } else {
                w().day.video_seen
            };
            let video = fill(
                template,
                &[
                    ("time", &time),
                    ("name", &name.get()),
                    ("seen", &seen),
                    ("status", &what),
                ],
            );
            if on.get() {
                fill(w().day.video_playing, &[("video", &video)])
            } else {
                video
            }
        }
    };
    let pic = p.clone();
    view! {
        <button class="bare vid" data-camera=p.camera.clone() data-id=p.id data-hour=hour aria-current=move || on.get().then_some("true") aria-label=label on:click=move |_| open.run(v.clone())>
            <span class="pic">
                <VidPic ctx=d.ctx p=pic />
                {move || is_open.then(|| if live.get() { view! { <span class="flag rec">{w().day.recording}</span> } } else { view! { <span class="flag">{w().day.end_missing}</span> } })}
                <span class="go">{icon::play()}</span>
            </span>
            <span class="cap">
                <span class="when"><b>{time}</b>{(!is_open).then(|| view! { <span class="len">{minutes(secs)}</span> })}</span>
                <Show when=move || place.get()><span translate="no">{name}</span></Show>
                {(!seen.is_empty()).then(|| view! { <span>{seen}</span> })}
            </span>
        </button>
    }
}
