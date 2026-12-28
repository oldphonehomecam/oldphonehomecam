//! What the bar of hours says, and how a finger or the keyboard moves on it.

use crate::actions::wording::times::hour_label;
use crate::actions::wording::videos::videos;
use crate::adapters::page::focus_soon;
use crate::components::day::hours::HourBar;
use crate::locales::{fill, w};
use leptos::prelude::*;
use wasm_bindgen::JsCast;

impl HourBar {
    pub(crate) fn value(self) -> usize {
        self.held
            .get()
            .or_else(|| self.at.get())
            .or_else(|| self.last.get())
            .unwrap_or(0)
    }

    pub(crate) fn words(self, h: usize) -> String {
        let n = self.counts.with(|c| c[h]);
        let what = if n == 0 && (self.off.get().is_some_and(|o| h >= o) || self.off_hours.with(|o| o.contains(&h))) {
            w().day.camera_off.into()
        } else {
            videos(n, true)
        };
        fill(w().day.hour_status, &[("time", &hour_label(h)), ("status", &what)])
    }

    pub(crate) fn cols(self) -> impl IntoView {
        let Self {
            off_hours, held, at, ..
        } = self;
        let (c, now, off) = (self.counts.get(), self.now.get(), self.off.get());
        let max = c.iter().copied().max().unwrap_or(1).max(1);
        (0..24)
            .map(|h| {
                let class = if c[h] > 0 {
                    "hb has"
                } else if now.is_some_and(|m| h > m / 60) {
                    "hb later"
                } else if off.is_some_and(|o| h >= o) || off_hours.with(|o| o.contains(&h)) {
                    "hb off"
                } else {
                    "hb none"
                };
                view! { <i class=class class:in=move || held.get().or_else(|| at.get()) == Some(h)><b style=format!("--h:{:.2}", c[h] as f64 / max as f64)></b></i> }
            })
            .collect_view()
    }

    pub(crate) fn go(self, h: usize) {
        let Self { d, .. } = self;
        let to = d.jump(h, self.camera.get_untracked().as_deref());
        self.at.set(to);
        if let Some(to) = to {
            let n = self.counts.with_untracked(|c| c[to]);
            let template = if to == h {
                w().day.hour_selected
            } else {
                w().day.hour_nearest
            };
            d.ctx.frame.say(
                fill(template, &[("time", &hour_label(to)), ("videos", &videos(n, true))]),
                false,
            );
        }
    }

    pub(crate) fn hour_at(e: &leptos::ev::PointerEvent) -> usize {
        let Some(el) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else {
            return 0;
        };
        let r = el.get_bounding_client_rect();
        ((e.client_x() - r.left()) / r.width().max(1.0) * 24.0)
            .floor()
            .clamp(0.0, 23.0) as usize
    }

    pub(crate) fn down(self, e: &leptos::ev::PointerEvent) {
        if e.button() == 0 {
            if let Some(el) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                let _ = el.set_pointer_capture(e.pointer_id());
            }
            self.held.set(Some(Self::hour_at(e)));
        }
    }

    pub(crate) fn moved(self, e: &leptos::ev::PointerEvent) {
        if self.held.with_untracked(Option::is_some) {
            self.held.set(Some(Self::hour_at(e)));
        }
    }

    pub(crate) fn up(self) {
        if let Some(h) = self.held.get_untracked() {
            self.held.set(None);
            self.go(h);
        }
    }

    pub(crate) fn key(self, e: &leptos::ev::KeyboardEvent) {
        let c = self.counts.get_untracked();
        let v = self.value();
        let to = match e.key().as_str() {
            "ArrowLeft" | "ArrowDown" => (0..v).rev().find(|h| c[*h] > 0),
            "ArrowRight" | "ArrowUp" => (v + 1..24).find(|h| c[*h] > 0),
            "Home" => (0..24).find(|h| c[*h] > 0),
            "End" => (0..24).rev().find(|h| c[*h] > 0),
            "Enter" | " " => {
                e.prevent_default();
                self.go(v);
                focus_soon(format!("#hour-{v} .vid"));
                return;
            }
            _ => return,
        };
        e.prevent_default();
        if to.is_some() {
            self.at.set(to);
        }
    }
}
