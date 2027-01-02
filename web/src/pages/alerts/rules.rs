//! Rules tab: owner CRUD list + rule form, family read-only view with personal mute, and My notifications.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::actions::alerts_api;
use crate::locales::w;
use crate::models::alerts::AlertsOverview;
use crate::models::alerts_form::RuleFormState;
use crate::pages::alerts::my_prefs::MyPrefsBox;
use crate::pages::alerts::rule_form::RuleForm;
use crate::services::alerts_form::{fmt_hhmm, from_rule};

#[component]
pub(crate) fn RulesTab(
    home_id: Signal<String>,
    overview: RwSignal<AlertsOverview>,
    cameras: Signal<Vec<(String, String)>>,
    err: RwSignal<Option<String>>,
    reload: Callback<()>,
) -> impl IntoView {
    let form = RwSignal::new(Option::<RuleFormState>::None);
    let can_edit = move || overview.with(|o| o.is_owner && !o.read_only);
    let at_cap = move || overview.with(|o| o.rules.len() >= 20);
    let remove = move |rid: String| {
        let hid = home_id.get_untracked();
        spawn_local(async move {
            if alerts_api::delete_rule(&hid, &rid).await.is_err() {
                err.set(Some(w().alerts.save_failed.into()));
            } else {
                reload.run(());
            }
        });
    };
    let mute_1h = move |rid: String| {
        let hid = home_id.get_untracked();
        spawn_local(async move {
            if alerts_api::set_snooze(&hid, "personal", Some(&rid), 3600)
                .await
                .is_err()
            {
                err.set(Some(w().alerts.save_failed.into()));
            } else {
                reload.run(());
            }
        });
    };
    let a = &w().alerts;
    view! {
        <Show when=move || can_edit() && form.with(Option::is_none)>
            <div class="actions" style="margin-bottom:12px">
                <button type="button" disabled=at_cap on:click=move |_| form.set(Some(RuleFormState::default()))>{a.new_rule}</button>
                <Show when=at_cap><span class="hint">{a.limit_reached}</span></Show>
            </div>
        </Show>
        {move || form.get().map(|initial| view! {
            <RuleForm home_id=home_id initial=initial cameras=cameras overview=overview err=err
                on_done=Callback::new(move |()| { form.set(None); reload.run(()); })
                on_cancel=Callback::new(move |()| form.set(None)) />
        })}
        <Show when=move || overview.with(|o| o.rules.is_empty())>
            <p class="hint">{a.empty_rules}</p>
        </Show>
        <For each=move || overview.with(|o| o.rules.clone()) key=|r| (r.id.clone(), r.enabled, r.name.clone()) let:rule>
            {move || {
                let kind_lbl = match rule.trigger.get("kind").and_then(|v| v.as_str()) {
                    Some("multi_camera") => a.kind_multi_camera,
                    Some("inactivity") => a.kind_inactivity,
                    Some("health") => a.kind_health,
                    _ => a.kind_movement,
                };
                let sched = rule.schedule.as_ref().map_or_else(
                    || a.schedule_always.to_string(),
                    |s| format!("{}–{}", fmt_hhmm(s.start_min), fmt_hhmm(s.end_min)),
                );
                let (is_urgent, removed) = (
                    rule.urgency == "urgent",
                    rule.disabled_reason.as_deref() == Some("camera_removed"),
                );
                let (r_edit, r_id) = (StoredValue::new(rule.clone()), StoredValue::new(rule.id.clone()));
                view! {
                    <article class="alert-card">
                        <div class="alert-card-head">
                            <strong>{rule.name.clone()}</strong>
                            <span class="alert-pill" class:urgent=is_urgent>
                                {if is_urgent { a.urgency_urgent } else { a.urgency_normal }}
                            </span>
                        </div>
                        <p class="hint">{format!("{kind_lbl} · {sched}")}</p>
                        {removed.then(|| view! { <p class="alert-pill warn">{a.camera_removed_badge}</p> })}
                        <div class="actions">
                            <Show when=can_edit>
                                <button type="button" class="secondary" on:click=move |_| form.set(Some(from_rule(&r_edit.get_value())))>{a.edit_rule}</button>
                                <button type="button" class="danger-secondary" on:click=move |_| remove(r_id.get_value())>{a.delete_rule}</button>
                            </Show>
                            <button type="button" class="quiet" on:click=move |_| mute_1h(r_id.get_value())>{a.mute_rule_1h}</button>
                        </div>
                    </article>
                }
            }}
        </For>
        <MyPrefsBox home_id=home_id overview=overview err=err reload=reload />
    }
}
