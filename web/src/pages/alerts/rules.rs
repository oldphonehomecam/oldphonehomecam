//! Rules tab: starter presets when empty, owner CRUD list + rule form, family mute, and My notifications.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::actions::alerts_api;
use crate::locales::w;
use crate::models::alerts::AlertsOverview;
use crate::models::alerts_form::RuleFormState;
use crate::pages::alerts::my_prefs::MyPrefsBox;
use crate::pages::alerts::presets::{PresetGrid, rule_subtitle};
use crate::pages::alerts::rule_form::RuleForm;
use crate::services::alerts_form::from_rule;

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
    let empty = move || overview.with(|o| o.rules.is_empty());
    let run_op = move |delete: bool, rid: String| {
        let hid = home_id.get_untracked();
        spawn_local(async move {
            let res = if delete {
                alerts_api::delete_rule(&hid, &rid).await
            } else {
                alerts_api::set_snooze(&hid, "personal", Some(&rid), 3600).await
            };
            if res.is_err() {
                err.set(Some(w().alerts.save_failed.into()));
            } else {
                reload.run(());
            }
        });
    };
    let a = &w().alerts;
    view! {
        <Show when=move || can_edit() && empty() && form.with(Option::is_none)>
            <PresetGrid cameras=cameras overview=overview on_pick=Callback::new(move |s| form.set(Some(s))) />
        </Show>
        <Show when=move || can_edit() && form.with(Option::is_none)>
            <div class="actions" style="margin-bottom:12px">
                <button type="button" disabled=at_cap on:click=move |_| form.set(Some(RuleFormState::default()))>
                    {move || if empty() { a.custom_rule } else { a.new_rule }}
                </button>
                <Show when=at_cap><span class="hint">{a.limit_reached}</span></Show>
            </div>
        </Show>
        {move || form.get().map(|initial| view! {
            <RuleForm home_id=home_id initial=initial cameras=cameras overview=overview err=err
                on_done=Callback::new(move |()| { form.set(None); reload.run(()); })
                on_cancel=Callback::new(move |()| form.set(None)) />
        })}
        <Show when=move || empty() && !can_edit()><p class="hint">{a.empty_rules}</p></Show>
        <For each=move || overview.with(|o| o.rules.clone()) key=|r| (r.id.clone(), r.enabled, r.name.clone()) let:rule>
            {move || {
                let (is_urgent, removed) = (rule.urgency == "urgent", rule.disabled_reason.as_deref() == Some("camera_removed"));
                let (r_edit, r_id, sub) = (StoredValue::new(rule.clone()), StoredValue::new(rule.id.clone()), rule_subtitle(&rule, a));
                view! {
                    <article class="alert-card">
                        <div class="alert-card-head">
                            <strong>{rule.name.clone()}</strong>
                            <span class="alert-pill" class:urgent=is_urgent>
                                {if is_urgent { a.urgency_urgent } else { a.urgency_normal }}
                            </span>
                        </div>
                        <p class="hint">{sub}</p>
                        {removed.then(|| view! { <p class="alert-pill warn">{a.camera_removed_badge}</p> })}
                        <div class="actions">
                            <Show when=can_edit>
                                <button type="button" class="secondary" on:click=move |_| form.set(Some(from_rule(&r_edit.get_value())))>{a.edit_rule}</button>
                                <button type="button" class="danger-secondary" on:click=move |_| run_op(true, r_id.get_value())>{a.delete_rule}</button>
                            </Show>
                            <button type="button" class="quiet" on:click=move |_| run_op(false, r_id.get_value())>{a.mute_rule_1h}</button>
                        </div>
                    </article>
                }
            }}
        </For>
        <MyPrefsBox home_id=home_id overview=overview err=err reload=reload />
    }
}
