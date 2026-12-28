//! The line to go anywhere in a recording.

use crate::components::playbar::bar::Bar;
use crate::locales::{fill, w};
use crate::services::play_time::play_time;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// The share of the line (0 to 1) under the pointer.
pub(crate) fn share_at(e: &leptos::ev::PointerEvent) -> Option<f64> {
    let r = e
        .current_target()?
        .dyn_into::<web_sys::Element>()
        .ok()?
        .get_bounding_client_rect();
    Some(((e.client_x() - r.left()) / r.width().max(1.0)).clamp(0.0, 1.0))
}

/// The line to go anywhere in the video.
#[derive(Clone, Copy)]
pub(crate) struct PlayLine {
    pub(crate) b: Bar,
    /// how long the video is, s
    pub(crate) total: Memo<f64>,
}

impl PlayLine {
    pub(crate) fn at(self) -> f64 {
        let b = self.b;
        b.held.get().unwrap_or_else(|| b.now.with(|n| n.at))
    }

    pub(crate) fn pct(self, t: f64) -> f64 {
        let total = self.total;
        if total.get() > 0.0 {
            (t / total.get()).clamp(0.0, 1.0) * 100.0
        } else {
            0.0
        }
    }

    pub(crate) fn words(self) -> String {
        fill(
            w().playback.position,
            &[
                ("elapsed", &play_time(self.at())),
                ("total", &play_time(self.total.get())),
            ],
        )
    }

    pub(crate) fn down(self, e: &leptos::ev::PointerEvent) {
        let Self { b, total } = self;
        if e.button() != 0 {
            return;
        }
        if let Some(el) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
            let _ = el.set_pointer_capture(e.pointer_id());
        }
        b.poke();
        b.held.set(share_at(e).map(|x| x * total.get_untracked()));
    }

    pub(crate) fn moved(self, e: &leptos::ev::PointerEvent) {
        let Self { b, total } = self;
        if b.held.with_untracked(Option::is_none) {
            return;
        }
        let Some(t) = share_at(e).map(|x| x * total.get_untracked()) else {
            return;
        };
        b.held.set(Some(t));
        // the picture follows the finger through what is here
        if b.now.with_untracked(|n| n.here.iter().any(|h| h.0 <= t && t < h.1))
            && let Some(v) = b.video.get_untracked()
            && !v.seeking()
        {
            v.set_current_time(t);
        }
    }

    pub(crate) fn up(self) {
        let b = self.b;
        if let Some(t) = b.held.get_untracked() {
            b.seek(t);
            b.held.set(None);
        }
    }

    pub(crate) fn line(self) -> impl IntoView {
        let Self { b, total } = self;
        view! {
            <div class="vc-line" class:held=move || b.held.with(Option::is_some) role="slider" tabindex="0" aria-label=w().playback.where_in_the_video aria-valuemin="0"
                aria-valuemax=move || total.get().round() aria-valuenow=move || self.at().round() aria-valuetext=move || self.words()
                on:pointerdown=move |e| self.down(&e) on:pointermove=move |e| self.moved(&e) on:pointerup=move |_| self.up() on:pointercancel=move |_| b.held.set(None)>
                <span class="track">
                    {move || b.now.with(|n| n.here.clone()).into_iter().map(|(f, t)| view! { <i class="here" style=format!("left:{:.2}%;width:{:.2}%", self.pct(f), self.pct(t) - self.pct(f))></i> }).collect_view()}
                    <i class="done" style:width=move || format!("{:.2}%", self.pct(self.at()))></i>
                </span>
                <i class="knob" style:left=move || format!("{:.2}%", self.pct(self.at()))></i>
            </div>
        }
    }
}
