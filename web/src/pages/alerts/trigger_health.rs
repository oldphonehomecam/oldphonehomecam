//! Health & tamper trigger sub-condition checkboxes and grace/window inputs.

use leptos::prelude::*;

use crate::locales::w;
use crate::models::alerts_form::RuleFormState;

#[component]
pub(crate) fn HealthFields(f: RwSignal<RuleFormState>) -> impl IntoView {
    let a = &w().alerts;
    view! {
        <div class="alert-checks">
            <label><input type="checkbox" prop:checked=move || f.with(|s| s.h_camera_offline) on:change=move |e| f.update(|s| s.h_camera_offline = event_target_checked(&e)) />{a.h_camera_offline}</label>
            <label><input type="checkbox" prop:checked=move || f.with(|s| s.h_home_offline) on:change=move |e| f.update(|s| s.h_home_offline = event_target_checked(&e)) />{a.h_home_offline}</label>
            <label><input type="checkbox" prop:checked=move || f.with(|s| s.h_tamper) on:change=move |e| f.update(|s| s.h_tamper = event_target_checked(&e)) />{a.h_tamper}</label>
            <label><input type="checkbox" prop:checked=move || f.with(|s| s.h_low_battery) on:change=move |e| f.update(|s| s.h_low_battery = event_target_checked(&e)) />{a.h_low_battery}</label>
            <label><input type="checkbox" prop:checked=move || f.with(|s| s.h_overheating) on:change=move |e| f.update(|s| s.h_overheating = event_target_checked(&e)) />{a.h_overheating}</label>
            <label><input type="checkbox" prop:checked=move || f.with(|s| s.h_recovery) on:change=move |e| f.update(|s| s.h_recovery = event_target_checked(&e)) />{a.h_recovery}</label>
        </div>
        <div class="alert-row-pair">
            <div class="field">
                <label>{a.grace_secs}</label>
                <input type="number" min="60" max="3600" prop:value=move || f.with(|s| s.grace_secs.to_string())
                    on:input=move |e| if let Ok(v) = event_target_value(&e).parse() { f.update(|s| s.grace_secs = v); } />
            </div>
            <div class="field">
                <label>{a.tamper_window_secs}</label>
                <input type="number" min="60" max="300" prop:value=move || f.with(|s| s.tamper_window_secs.to_string())
                    on:input=move |e| if let Ok(v) = event_target_value(&e).parse() { f.update(|s| s.tamper_window_secs = v); } />
            </div>
        </div>
    }
}
