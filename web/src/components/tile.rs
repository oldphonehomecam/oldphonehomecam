//! A camera on the first page: its tile, live a tap away.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_videos::DayVideos;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::homes::tile_now::TileNow;
use crate::components::icon;
use crate::locales::w;
use crate::models::tile_picture::Pic;
use leptos::prelude::*;

/// A camera now: its newest picture with its name on it, and only what's out of the ordinary. It opens the
/// camera, live.
#[component]
pub(crate) fn Tile(home: HomeCtx, id: String, today: DayVideos, open: Callback<String>) -> impl IntoView {
    let t = TileNow::new(expect_context::<Ctx>(), home, &id, today);
    let TileNow { camera, pic, off, .. } = t;
    let name = move || camera.with(|c| c.name.clone());
    let url = Memo::new(move |_| {
        pic.with(|p| {
            if let Pic::Shown(u, _) = p {
                Some(u.clone())
            } else {
                None
            }
        })
    });
    view! {
        <button type="button" class="bare tile" class:offline=off data-camera=id.clone() title=name aria-label=move || t.label() on:click=move |_| open.run(id.clone())>
            <span class="pic" class:sk=move || pic.with(|p| *p == Pic::Loading)>
                {move || url.get().map(|u| view! { <img src=u alt="" on:error=move |_| pic.set(Pic::Failed) /> })}
                {move || t.words().map(|w| view! { <span class="none">{w}</span> })}
            </span>
            {move || flag(t)}
            <span class="name" translate="no">{name}</span>
        </button>
    }
}

/// What's out of the ordinary with a camera, on its picture.
pub(crate) fn flag(t: TileNow) -> Option<AnyView> {
    if t.off.get() {
        Some(view! { <span class="flag bad">{icon::offline()}{w().tiles.offline}</span> }.into_any())
    } else if t.joining.get() {
        Some(view! { <span class="flag">{w().tiles.joining_2}</span> }.into_any())
    } else if t.records.get() {
        Some(view! { <span class="flag rec">{w().tiles.recording}</span> }.into_any())
    } else {
        t.age.get().map(|a| view! { <span class="flag">{a}</span> }.into_any())
    }
}
