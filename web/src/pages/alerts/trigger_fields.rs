//! Trigger-specific form fields for Movement, Multi-Camera, Inactivity, and Health rules.

use leptos::prelude::*;

use crate::locales::{fill, w};
use crate::models::alerts::AlertsOverview;
use crate::models::alerts_form::RuleFormState;
use crate::pages::alerts::trigger_health::HealthFields;
use crate::services::alerts_form::toggle_item;

const LABELS: [&str; 4] = ["person", "pet", "bird", "vehicle"];

#[component]
pub(crate) fn TriggerFields(
    f: RwSignal<RuleFormState>,
    cameras: Signal<Vec<(String, String)>>,
    overview: RwSignal<AlertsOverview>,
) -> impl IntoView {
    let a = &w().alerts;
    let kind = move || f.with(|s| s.kind.clone());
    let no_recog_names = move || {
        let has_labels = f.with(|s| !s.labels.is_empty());
        if !has_labels {
            return None;
        }
        let missing = overview.with(|o| o.cameras_without_recognition.clone());
        let selected = f.with(|s| s.cameras.clone());
        let hit: Vec<String> = cameras
            .get()
            .into_iter()
            .filter(|(id, _)| missing.contains(id) && (selected.is_empty() || selected.contains(id)))
            .map(|(_, name)| name)
            .collect();
        (!hit.is_empty()).then(|| fill(a.no_recog_warn, &[("cameras", &hit.join(", "))]))
    };
    view! {
        <Show when=move || kind() == "multi_camera">
            <div class="alert-row-pair">
                <select prop:value=move || f.with(|s| s.multi_mode.clone())
                    on:change=move |e| f.update(|s| s.multi_mode = event_target_value(&e))>
                    <option value="any_k">{a.multi_any_k}</option>
                    <option value="sequence">{a.multi_sequence}</option>
                </select>
                <div class="field">
                    <label>{a.window_secs}</label>
                    <input type="number" min="10" max="600" prop:value=move || f.with(|s| s.window_secs.to_string())
                        on:input=move |e| if let Ok(v) = event_target_value(&e).parse() { f.update(|s| s.window_secs = v); } />
                </div>
                <Show when=move || f.with(|s| s.multi_mode == "any_k")>
                    <div class="field">
                        <label>{a.min_cameras}</label>
                        <input type="number" min="2" max="10" prop:value=move || f.with(|s| s.min_cameras.to_string())
                            on:input=move |e| if let Ok(v) = event_target_value(&e).parse() { f.update(|s| s.min_cameras = v); } />
                    </div>
                </Show>
            </div>
            <Show when=move || f.with(|s| s.multi_mode == "sequence")>
                <p class="hint">{a.from_cameras}</p>
                <div class="alert-checks">{move || cameras.get().into_iter().map(|(id, name)| {
                    let id2 = id.clone();
                    view! { <label><input type="checkbox" prop:checked=move || f.with(|s| s.from_cameras.contains(&id)) on:change=move |_| f.update(|s| toggle_item(&mut s.from_cameras, &id2)) />{name}</label> }
                }).collect_view()}</div>
                <p class="hint">{a.to_cameras}</p>
                <div class="alert-checks">{move || cameras.get().into_iter().map(|(id, name)| {
                    let id2 = id.clone();
                    view! { <label><input type="checkbox" prop:checked=move || f.with(|s| s.to_cameras.contains(&id)) on:change=move |_| f.update(|s| toggle_item(&mut s.to_cameras, &id2)) />{name}</label> }
                }).collect_view()}</div>
            </Show>
        </Show>
        <Show when=move || kind() == "inactivity">
            <div class="alert-row-pair">
                <select prop:value=move || f.with(|s| s.inact_mode.clone())
                    on:change=move |e| f.update(|s| s.inact_mode = event_target_value(&e))>
                    <option value="window_checkin">{a.inact_checkin}</option>
                    <option value="rolling_silence">{a.inact_rolling}</option>
                </select>
                <Show when=move || f.with(|s| s.inact_mode == "rolling_silence")>
                    <div class="field">
                        <label>{a.silence_hours}</label>
                        <input type="number" min="1" max="168" prop:value=move || f.with(|s| s.silence_hours.to_string())
                            on:input=move |e| if let Ok(v) = event_target_value(&e).parse() { f.update(|s| s.silence_hours = v); } />
                    </div>
                </Show>
            </div>
        </Show>
        <Show when=move || kind() == "health"><HealthFields f=f /></Show>
        <Show when=move || !(kind() == "multi_camera" && f.with(|s| s.multi_mode == "sequence"))>
            <p class="hint">{a.cameras_all_hint}</p>
            <div class="alert-checks">{move || cameras.get().into_iter().map(|(id, name)| {
                let id2 = id.clone();
                view! { <label><input type="checkbox" prop:checked=move || f.with(|s| s.cameras.contains(&id)) on:change=move |_| f.update(|s| toggle_item(&mut s.cameras, &id2)) />{name}</label> }
            }).collect_view()}</div>
        </Show>
        <Show when=move || kind() != "health">
            <p class="hint">{a.labels_hint}</p>
            <div class="alert-checks">{LABELS.into_iter().map(|lbl| view! {
                <label><input type="checkbox" prop:checked=move || f.with(|s| s.labels.iter().any(|x| x == lbl)) on:change=move |_| f.update(|s| toggle_item(&mut s.labels, lbl)) />{lbl}</label>
            }).collect_view()}</div>
            {move || no_recog_names().map(|msg| view! { <p class="alert-caveat">{msg}</p> })}
        </Show>
    }
}
