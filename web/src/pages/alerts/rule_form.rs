//! Composable alert rule create/edit form (presets strip, name, urgency, trigger, schedule, channels).

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::actions::alerts_api;
use crate::locales::w;
use crate::models::alerts::AlertsOverview;
use crate::models::alerts_form::RuleFormState;
use crate::pages::alerts::{presets::PresetStrip, schedule_fields::ScheduleFields, trigger_fields::TriggerFields};
use crate::services::alerts_form::to_payload;

#[component]
pub(crate) fn RuleForm(
    home_id: Signal<String>,
    initial: RuleFormState,
    cameras: Signal<Vec<(String, String)>>,
    overview: RwSignal<AlertsOverview>,
    err: RwSignal<Option<String>>,
    on_done: Callback<()>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let is_new = initial.editing_id.is_none();
    let (f, busy) = (RwSignal::new(initial), RwSignal::new(false));
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let cur = f.get_untracked();
        let Some(payload) = to_payload(&cur) else {
            return err.set(Some(w().alerts.save_failed.into()));
        };
        let hid = home_id.get_untracked();
        busy.set(true);
        err.set(None);
        spawn_local(async move {
            let ok = alerts_api::save_rule(&hid, cur.editing_id.as_deref(), payload)
                .await
                .is_ok();
            busy.set(false);
            if ok {
                on_done.run(());
            } else {
                err.set(Some(w().alerts.save_failed.into()));
            }
        });
    };
    let a = &w().alerts;
    view! {
        <form class="alert-form" on:submit=submit>
            {is_new.then(|| view! { <PresetStrip cameras=cameras overview=overview on_pick=Callback::new(move |s| f.set(s)) /> })}
            <div class="alert-row-pair">
                <div class="field">
                    <label>{a.rule_name}</label>
                    <input type="text" maxlength="80" required placeholder=a.rule_name_placeholder
                        prop:value=move || f.with(|s| s.name.clone())
                        on:input=move |e| f.update(|s| s.name = event_target_value(&e)) />
                </div>
                <div class="field">
                    <label>{a.trigger_label}</label>
                    <select prop:value=move || f.with(|s| s.kind.clone()) on:change=move |e| f.update(|s| s.kind = event_target_value(&e))>
                        <option value="movement">{a.kind_movement}</option>
                        <option value="multi_camera">{a.kind_multi_camera}</option>
                        <option value="inactivity">{a.kind_inactivity}</option>
                        <option value="health">{a.kind_health}</option>
                    </select>
                </div>
            </div>
            <TriggerFields f=f cameras=cameras overview=overview />
            <ScheduleFields f=f />
            <div class="alert-row-pair">
                <select prop:value=move || f.with(|s| s.urgency.clone()) on:change=move |e| f.update(|s| s.urgency = event_target_value(&e))>
                    <option value="normal">{a.urgency_normal}</option>
                    <option value="urgent">{a.urgency_urgent}</option>
                </select>
                <select prop:value=move || f.with(|s| s.recipients.clone()) on:change=move |e| f.update(|s| s.recipients = event_target_value(&e))>
                    <option value="all">{a.recipients_all}</option>
                    <option value="owner">{a.recipients_owner}</option>
                </select>
                <div class="field">
                    <label>{a.cooldown_secs}</label>
                    <input type="number" min="60" max="3600" prop:value=move || f.with(|s| s.cooldown_secs.to_string())
                        on:input=move |e| if let Ok(v) = event_target_value(&e).parse() { f.update(|s| s.cooldown_secs = v); } />
                </div>
            </div>
            <div class="alert-checks">
                <Show when=move || f.with(|s| !s.only_when_away && s.use_schedule)>
                    <label><input type="checkbox" prop:checked=move || f.with(|s| s.active_when_away) on:change=move |e| f.update(|s| s.active_when_away = event_target_checked(&e)) />{a.active_when_away}</label>
                </Show>
                <label><input type="checkbox" prop:checked=move || f.with(|s| s.channel_push) on:change=move |e| f.update(|s| s.channel_push = event_target_checked(&e)) />{a.ch_push}</label>
                <label><input type="checkbox" prop:checked=move || f.with(|s| s.channel_email) on:change=move |e| f.update(|s| s.channel_email = event_target_checked(&e)) />{a.ch_email}</label>
            </div>
            <div class="actions">
                <button type="submit" disabled=busy>{a.save_rule}</button>
                <button type="button" class="secondary" on:click=move |_| on_cancel.run(())>{a.cancel}</button>
            </div>
        </form>
    }
}
