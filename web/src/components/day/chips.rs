//! The cameras to choose a day's videos from.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_videos::DayVideos;
use crate::locales::w;
use crate::models::day_list::Load;
use leptos::prelude::*;

/// The cameras to choose from, with how many videos each has that day; nothing with one camera.
#[component]
pub(crate) fn Chips(d: DayVideos, camera: Signal<Option<String>>, pick: Callback<Option<String>>) -> impl IntoView {
    let cameras = Memo::new(move |_| d.cameras());
    let count = move |c: Option<&str>| {
        (d.state.get() == Load::Ready).then(|| {
            d.all
                .with(|v| v.iter().filter(|v| c.is_none_or(|c| c == v.p.camera)).count())
        })
    };
    let chip = move |id: Option<String>, name: String| {
        let on = {
            let id = id.clone();
            Memo::new(move |_| camera.get() == id)
        };
        let n = {
            let id = id.clone();
            Memo::new(move |_| count(id.as_deref()))
        };
        let el = NodeRef::<leptos::html::Button>::new();
        Effect::new(move |_| {
            if !on.get() {
                return;
            }
            request_animation_frame(move || {
                if let Some(b) = el.try_get_untracked().flatten()
                    && let Some(row) = b.parent_element()
                {
                    row.set_scroll_left(f64::from(b.offset_left() - (row.client_width() - b.offset_width()) / 2) as _);
                }
            });
        });
        view! {
            <button class="chip" node_ref=el aria-pressed=move || on.get().to_string() translate="no" on:click=move |_| pick.run(id.clone())>
                {name}{move || n.get().filter(|n| *n > 0).map(|n| view! { " "<small>{n}</small> })}
            </button>
        }
    };
    move || {
        let v = cameras.get();
        (v.len() > 1).then(|| {
            view! {
                <div class="chips" role="group" aria-label=w().shared.cameras>
                    {chip(None, w().day.all.into())}
                    {v.into_iter().map(|(id, name)| chip(Some(id), name)).collect_view()}
                </div>
            }
        })
    }
}
