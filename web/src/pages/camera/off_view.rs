//! The camera page while the camera is off.

use crate::actions::filming::this_camera::ThisCamera;
use crate::actions::wording::this_camera::name_ideas;
use crate::locales::w;
use leptos::prelude::*;

impl ThisCamera {
    /// Off: the name, and what helps.
    pub(crate) fn off_view(self) -> impl IntoView {
        view! {
            <form id="camera-form" novalidate on:submit=move |e: leptos::ev::SubmitEvent| { e.prevent_default(); self.start(true) }>
                <div class="field">
                    <label for="camera-name">{w().camera_page.name}</label>
                    <p class="hint" id="camera-name-hint">{w().camera_page.where_it_is}</p>
                    <input id="camera-name" maxlength="60" autocomplete="off" enterkeyhint="done" aria-describedby="camera-name-hint camera-name-err" aria-invalid=move || self.name_err.get().is_some().to_string()
                        prop:value=move || self.name.get() on:input=move |e| { self.name.set(event_target_value(&e)); self.name_err.set(None); } />
                    <p class="field-error" id="camera-name-err" role="alert">{move || self.name_err.get()}</p>
                </div>
                <div class="names" role="group" aria-label=w().camera_page.names_to_tap>
                    {name_ideas().map(|n| view! {
                        <button type="button" class="chip" aria-pressed=move || self.name.with(|x| x.trim() == n).to_string() on:click=move |_| { self.name.set(n.into()); self.name_err.set(None); }>{n}</button>
                    }).collect_view()}
                </div>
            </form>
            <p>{w().camera_trouble.plug_it_in_and_keep}</p>
            <p><b>{w().camera_page.people_here_will_be_filmed}</b></p>
        }
    }

    /// The one button, always in view: "Start camera" or "Stop camera".
    pub(crate) fn bar(self) -> impl IntoView {
        view! {
            <div class="camera-bar">
                <Show when=move || self.on.get() fallback=move || view! {
                    <p class="field-error" role="alert">{move || self.start_err.get()}</p>
                    <button type="submit" form="camera-form" id="camera-start" disabled=move || self.viewfinder.blocked() || self.starting.get() aria-busy=move || self.starting.get().to_string()
                        aria-describedby=move || if self.viewfinder.blocked() { "camera-msg" } else { "" }>
                        {move || if self.starting.get() { w().camera_page.starting } else { w().camera_page.start_camera }}
                    </button>
                }>
                    <button id="camera-stop" class="secondary" on:click=move |_| self.stop()>{w().camera_page.stop_camera}</button>
                </Show>
            </div>
        }
    }
}
