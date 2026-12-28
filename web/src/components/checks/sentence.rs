//! Is everything all right? In a sentence, under the home's name.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::checks::open_checks::Checks;
use crate::actions::checks::sentence::sentence;
use crate::actions::day::day_videos::DayVideos;
use crate::actions::homes::ctx::Ctx;
use crate::components::icon;
use crate::components::sign::sign;
use crate::locales::{fill, w};
use leptos::prelude::*;

/// The sentence under the home's name: is everything all right? It opens Things to check. When all is
/// fine, beside it, when something last moved: that opens the video.
#[component]
pub(crate) fn Sentence(
    n: Checks,
    /// the home's name before it, with several
    named: Signal<bool>,
    /// today's videos, and what opens one
    #[prop(optional)]
    last: Option<(DayVideos, Callback<crate::models::day_list::Vid>)>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let what = Memo::new(move |_| n.list.with(|l| sentence(ctx, n.home, l)));
    let moved = Memo::new(move |_| {
        let (day, _) = last?;
        (what.with(|w| w.0 == "ok") && day.state.get() == crate::models::day_list::Load::Ready)
            .then(|| day.all.with(|v| v.first().cloned()))
            .flatten()
    });
    view! {
        <div class="status-row" class:hidden-all=move || what.with(|w| w.0 == "none")>
            <button type="button" class=move || format!("bare status {}", what.with(|w| w.0)) aria-haspopup="dialog" on:click=move |_| n.show(ctx)>
                <span class="ico">{move || sign(what.with(|w| w.0))}</span>
                <span class="t">
                    <Show when=move || named.get()><b translate="no">{move || n.home.info.with(|s| s.name.clone())}": "</b></Show>
                    <b>{move || what.with(|w| w.1.clone())}</b>
                    {move || what.with(|w| (!w.2.is_empty()).then(|| view! { <span>" · "{w.2.clone()}</span> }))}
                </span>
                <span class="go">{icon::next()}</span>
            </button>
            {move || moved.get().map(|v| {
                let open = last.map(|l| l.1);
                let words = fill(w().camera_health.last_movement, &[("value", &v.time)]);
                view! { <button type="button" class="quiet moved" on:click=move |_| { if let Some(f) = open { f.run(v.clone()); } }>{words}</button> }
            })}
        </div>
    }
}
