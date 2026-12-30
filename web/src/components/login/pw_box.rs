//! Unified inline-reveal `.pw-box` input for new-password setup forms.

use crate::locales::w;
use leptos::prelude::*;

/// Label + full-width `.pw-box` with its own inline Show / Hide toggle.
pub(crate) fn new_pw_field(
    id: &'static str,
    label: &'static str,
    value: RwSignal<String>,
    shown: RwSignal<bool>,
    busy: RwSignal<bool>,
    invalid: Signal<bool>,
    described: &'static str,
) -> impl IntoView {
    view! {
        <label for=id>{label}</label>
        <div class="pw-box">
            <input id=id type=move || if shown.get() { "text" } else { "password" }
                autocomplete="new-password" autocapitalize="none" spellcheck="false" readonly=busy
                aria-describedby=described aria-invalid=move || invalid.get().to_string()
                prop:value=move || value.get() on:input=move |e| value.set(event_target_value(&e)) />
            <button type="button" class="pw-toggle" aria-pressed=move || shown.get().to_string()
                aria-controls=id on:click=move |_| shown.update(|s| *s = !*s)>
                {move || if shown.get() { w().login.hide } else { w().login.show }}
            </button>
        </div>
    }
}
