//! What the camera view follows of the page: its title, the tab, the keyboard, leaving.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::adapters::page::visible;
use crate::adapters::{page, video_element};
use crate::components::playbar::gestures::fill_screen;
use crate::locales::{fill, w};
use crate::models::stage::Mode;
use crate::pages::camera_view::nav::Nav;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

pub(crate) fn doc() -> web_sys::Document {
    page::window().document().expect("a document")
}

/// What the view follows of the page: its title, the tab hidden and shown, the keyboard, leaving.
pub(crate) fn follow_page(v: V, nav: Nav) {
    Effect::new(move |_| {
        let t = if nav.settings.get() {
            fill(w().page.title_camera_settings, &[("name", &v.name.get())])
        } else {
            fill(w().page.title_home, &[("name", &v.name.get())])
        };
        doc().set_title(&t);
    });
    // the page hidden (phone locked, another tab): live stops, and comes back with it
    let seen = window_event_listener_untyped("visibilitychange", move |_| {
        if visible() {
            if v.resume.get_value() && !nav.settings.get_untracked() && v.can_live(false) {
                v.resume.set_value(false);
                v.start_live();
            }
        } else if v.mode.get_untracked() == Mode::Live {
            v.stop_live(false);
            v.resume.set_value(true);
        }
    });
    // closing the tab: tell the camera now, not when the connection times out
    let hide = window_event_listener(leptos::ev::pagehide, move |_| v.stop_live(false));
    let keys = window_event_listener(leptos::ev::keydown, move |e| on_key(v, nav, &e));
    on_cleanup(move || {
        for h in [seen, hide, keys] {
            h.remove();
        }
        v.stop_live(false);
        if let Some(u) = v.sum_video.try_get_value().flatten() {
            let _ = web_sys::Url::revoke_object_url(&u);
        }
    });
}

/// The keyboard: arrows, space, F and Escape, unless a control under the focus has its own use for them.
pub(crate) fn on_key(v: V, nav: Nav, e: &leptos::ev::KeyboardEvent) {
    if e.default_prevented()
        || e.ctrl_key()
        || e.alt_key()
        || e.meta_key()
        || nav.settings.get_untracked()
        || v.confirm.is_open_now()
    {
        return;
    }
    // a control with a use of its own for the key keeps it
    let on = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
    let own = |sel: &str| on.as_ref().is_some_and(|e| e.closest(sel).ok().flatten().is_some());
    if own("input, select, textarea, dialog, [role=slider], .vc")
        || (e.key() == " " && own("button, a"))
        || (!e.shift_key() && e.key().starts_with("Arrow") && own(".days"))
    {
        return;
    }
    // as Back; in full screen the browser keeps Escape for leaving it
    if e.key() == "Escape" {
        if doc().fullscreen_element().is_none() {
            e.prevent_default();
            nav.back.run(());
        }
        return;
    }
    let Some(video) = v.video.get_untracked() else { return };
    let past = matches!(v.mode.get_untracked(), Mode::Past(_) | Mode::Summary(_));
    match (e.key().as_str(), e.shift_key()) {
        ("ArrowLeft", true) => v.step(false),
        ("ArrowRight", true) => v.step(true),
        ("ArrowLeft", false) if past => video.set_current_time((video.current_time() - 10.0).max(0.0)),
        ("ArrowRight", false) if past => video.set_current_time(video.current_time() + 10.0),
        (" ", _) => match v.mode.get_untracked() {
            Mode::Still(p) => v.play(p, false),
            _ if past && video.paused() => video_element::play(&video),
            _ if past => {
                let _ = video.pause();
            }
            _ => return,
        },
        ("f" | "F", _) => {
            if let Some(s) = v.stage.get_untracked() {
                fill_screen(&s, &video);
            }
        }
        _ => return,
    }
    e.prevent_default();
}
