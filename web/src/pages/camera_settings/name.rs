//! A camera's picture and its name.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::settings::camera_set::{CameraSet, NAME};
use crate::adapters::page::focus_soon;
use crate::locales::w;
use crate::pages::camera_settings::layout::CameraForm;
use leptos::prelude::*;

/// Its picture and its name, which saves on Done, on leaving the field, and on leaving the page.
#[component]
pub(crate) fn NameField(f: CameraForm) -> impl IntoView {
    let s = f.s;
    let stored = s.get(|v| v.0.clone());
    let typed = RwSignal::new(None::<String>);
    let save = move || {
        // empty: the old one returns
        if let Some(t) = typed
            .try_update(Option::take)
            .flatten()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
        {
            s.choose(CameraSet::Name(t));
        }
    };
    // leaving the page: the saver's own leaving ran already, so what was typed goes at once
    on_cleanup(move || {
        save();
        s.leave();
    });
    // the tab closes: no time to leave the field
    let hide = window_event_listener(leptos::ev::pagehide, move |_| save());
    on_cleanup(move || hide.remove());
    let done = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Enter" {
            e.prevent_default();
            save();
            focus_soon("#cs-title");
        }
    };
    let pic = move || {
        f.ctx
            .pics
            .latest
            .with(|m| f.id.with_value(|id| m.get(id).map(|p| p.0.clone())))
    };
    view! {
        <div class="cs-top">
            <span class="pic" aria-hidden="true">{move || pic().map(|u| view! { <img src=u alt="" /> })}</span>
            <div class="field">
                <label for="cs-name">{w().camera_settings.name}</label>
                <input id="cs-name" type="text" maxlength="60" enterkeyhint="done" autocomplete="off" disabled=f.off prop:value=move || typed.get().unwrap_or_else(|| stored.get())
                    on:input=move |e| typed.set(Some(event_target_value(&e))) on:blur=move |_| save() on:keydown=done />
            </div>
        </div>
        {s.note(NAME)}
    }
}
