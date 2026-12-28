//! A time zone, chosen.

use crate::actions::wording::zones::zone_words;
use crate::adapters::time_zones::zones;
use crate::locales::w;
use leptos::prelude::*;

#[component]
pub(crate) fn Zones(#[prop(into)] id: String, value: RwSignal<String>) -> impl IntoView {
    let now = value.get_untracked();
    view! {
        <div class="field">
            <label for=id.clone()>{w().settings_page.timezone}</label>
            <select id=id on:change=move |e| value.set(event_target_value(&e))>
                {zones(&now).into_iter().map(|z| view! { <option value=z.clone() selected=z == now>{zone_words(&z)}</option> }).collect_view()}
            </select>
        </div>
    }
}
