//! The pictures of a day: the best moments, in one or one by one.

use crate::actions::state::ctx::Ctx;
use crate::actions::wording::lengths::length;
use crate::components::icon;
use crate::locales::{fill, w};
use crate::models::want::Want;
use crate::services::crop::crop_style;
use domain::Moment;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// A picture's address, once it's here: empty when there is none.
pub(crate) fn picture(hash: String) -> RwSignal<Option<String>> {
    let ctx = expect_context::<Ctx>();
    let src = RwSignal::new(hash.is_empty().then(String::new));
    // the page may show before it's connected: then once it is
    Effect::new(move |_| {
        ctx.connects.track();
        let Some(c) = ctx
            .client
            .get_untracked()
            .filter(|_| src.with_untracked(Option::is_none))
        else {
            return;
        };
        let hash = hash.clone();
        spawn_local(async move {
            let u = ctx.pics.url(&c, &hash).await;
            src.try_set(Some(u.unwrap_or_default()));
        });
    });
    src
}

/// It pulses until the picture is here.
pub(crate) fn shown(src: RwSignal<Option<String>>) -> Option<String> {
    src.get().filter(|u| !u.is_empty())
}

/// One of the day's moments: its picture, cropped around what moved, its time and camera; it plays that
/// video.
#[component]
pub(crate) fn MomentPic(m: Moment, name: String, time: String, open: Callback<Want>, day: String) -> impl IntoView {
    let src = picture(m.picture.clone());
    let style = crop_style(m.crop.map(f64::from));
    let secs = ((m.end - m.start) / 1000).max(1);
    let label = fill(
        w().recap.moment_label,
        &[("time", &time), ("name", &name), ("duration", &length(secs, true))],
    );
    let (camera, recording) = (m.camera.clone(), m.recording.clone());
    let click = move |_| {
        open.run(Want {
            camera: camera.clone(),
            day: Some(day.clone()),
            video: Some(recording.clone()),
            all: true,
            settings: false,
            play: true,
        });
    };
    view! {
        <button class="bare vid" data-camera=m.camera data-id=m.recording on:click=click aria-label=label>
            <span class="pic"><span class="shot" class:sk=move || src.with(Option::is_none)>{move || shown(src).map(|u| view! { <img src=u alt="" style=style.clone() /> })}</span><span class="go">{icon::play()}</span></span>
            <span class="cap"><span class="when"><b>{time}</b></span><span translate="no">{name}</span></span>
        </button>
    }
}

/// The day's best moments in one picture.
#[component]
pub(crate) fn Collage(hash: String) -> impl IntoView {
    let src = picture(hash);
    view! {
        <span class="collage" class:sk=move || src.with(Option::is_none)>{move || shown(src).map(|u| view! { <img src=u alt="" /> })}</span>
    }
}
