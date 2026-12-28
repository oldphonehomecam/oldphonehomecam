//! What a tap, a key and a jump do to a recording that plays.

use crate::adapters::{clock, js, page};
use crate::components::playbar::bar::Bar;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};

/// the buttons at the sides, and a double tap
pub(crate) const JUMP: f64 = 10.0;

/// an arrow key
pub(crate) const STEP: f64 = 5.0;

pub(crate) const DOUBLE_MS: i64 = 300;

/// `whole` over the whole screen, or only its video where a page can't do that (iPhones).
pub(crate) fn fill_screen(whole: &web_sys::HtmlDivElement, video: &web_sys::HtmlVideoElement) {
    if !js::call(whole, "requestFullscreen", &JsValue::UNDEFINED) {
        js::call(video, "webkitEnterFullscreen", &JsValue::UNDEFINED);
    }
}

impl Bar {
    pub(crate) fn jump(self, by: f64) {
        if let Some(v) = self.video.get_untracked() {
            self.seek(v.current_time() + by);
        }
    }

    /// A jump that says so at its side.
    pub(crate) fn jump_side(self, on: bool) {
        self.jump(if on { JUMP } else { -JUMP });
        self.jumped.set(Some(on));
        let mine = self.touched.get_value();
        set_timeout(
            move || {
                if self.touched.try_get_value() == Some(mine) {
                    self.jumped.try_set(None);
                }
            },
            std::time::Duration::from_millis(600),
        );
    }

    /// A tap on the picture: a mouse plays and pauses, a finger shows and hides the controls,
    /// and twice at a side jumps.
    pub(crate) fn picture(self, e: &leptos::ev::MouseEvent) {
        let Some(el) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else {
            return;
        };
        if js::get(e, "pointerType").as_string().as_deref() == Some("mouse") {
            return self.toggle();
        }
        let r = el.get_bounding_client_rect();
        let x = (e.client_x() - r.left()) / r.width().max(1.0);
        let (now, right) = (clock::now_ms(), x > 0.5);
        let (was, side) = self.tap.get_value();
        self.tap.set_value((now, right));
        if now - was < DOUBLE_MS && side == right && !(0.35..=0.65).contains(&x) {
            self.jump_side(right);
        } else if self.shown.get_untracked() && !self.now.with_untracked(|n| n.paused || n.waits) {
            self.shown.set(false);
        } else {
            self.poke();
        }
    }

    pub(crate) fn full(self) {
        self.poke();
        let (Some(whole), Some(video)) = (self.whole.get_untracked(), self.video.get_untracked()) else {
            return;
        };
        let doc = page::window().document().expect("a document");
        if js::get(&doc, "fullscreenElement").is_object() {
            js::call(&doc, "exitFullscreen", &JsValue::UNDEFINED);
        } else {
            fill_screen(&whole, &video);
        }
    }

    pub(crate) fn key(self, e: &leptos::ev::KeyboardEvent) {
        if e.ctrl_key() || e.meta_key() || e.alt_key() {
            return;
        }
        let on_button = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|t| t.tag_name() == "BUTTON");
        match e.key().as_str() {
            " " if on_button => return,
            " " | "k" => self.toggle(),
            "ArrowLeft" => self.jump(-STEP),
            "ArrowRight" => self.jump(STEP),
            "j" => self.jump(-JUMP),
            "l" => self.jump(JUMP),
            "Home" => self.seek(0.0),
            "End" => self.seek(f64::MAX),
            "f" => self.full(),
            _ => return,
        }
        e.prevent_default();
        e.stop_propagation();
    }
}
