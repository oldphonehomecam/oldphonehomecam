//! Home armed mode (`Scheduled` | `Away`) and quick snooze controls.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::actions::alerts_api;
use crate::locales::w;
use crate::models::alerts::AlertsOverview;

#[component]
pub(crate) fn ModeBar(
    home_id: Signal<String>,
    overview: RwSignal<AlertsOverview>,
    now_secs: u64,
    err: RwSignal<Option<String>>,
    reload: Callback<()>,
) -> impl IntoView {
    let busy = RwSignal::new(false);
    let set_mode = move |mode: &'static str| {
        if busy.get_untracked() {
            return;
        }
        let hid = home_id.get_untracked();
        busy.set(true);
        spawn_local(async move {
            let res = alerts_api::set_mode(&hid, mode).await;
            busy.set(false);
            if res.is_err() {
                err.set(Some(w().alerts.save_failed.into()));
            } else {
                reload.run(());
            }
        });
    };
    let snooze = move |scope: &'static str, secs: u64| {
        if busy.get_untracked() {
            return;
        }
        let hid = home_id.get_untracked();
        busy.set(true);
        spawn_local(async move {
            let res = alerts_api::set_snooze(&hid, scope, None, secs).await;
            busy.set(false);
            if res.is_err() {
                err.set(Some(w().alerts.save_failed.into()));
            } else {
                reload.run(());
            }
        });
    };
    let a = &w().alerts;
    let is_owner = move || overview.with(|o| o.is_owner && !o.read_only);
    let mode_away = move || overview.with(|o| o.mode == "away");
    let home_snoozed = move || overview.with(|o| o.snoozed_until > now_secs);
    let me_snoozed = move || overview.with(|o| o.my_prefs.muted_until > now_secs);

    view! {
        <div class="alerts-bar">
            <Show when=is_owner>
                <div class="alerts-seg" role="group">
                    <button type="button" class:on=move || !mode_away() disabled=busy on:click=move |_| set_mode("scheduled")>{a.mode_scheduled}</button>
                    <button type="button" class:on=mode_away disabled=busy on:click=move |_| set_mode("away")>{a.mode_away}</button>
                </div>
            </Show>
            <div class="actions" style="margin-top:0">
                <Show when=home_snoozed>
                    <span class="alert-pill warn">{a.snoozed_home}</span>
                    <Show when=is_owner>
                        <button type="button" class="secondary" disabled=busy on:click=move |_| snooze("home", 0)>{a.snooze_resume}</button>
                    </Show>
                </Show>
                <Show when=me_snoozed>
                    <span class="alert-pill warn">{a.snoozed_me}</span>
                    <button type="button" class="secondary" disabled=busy on:click=move |_| snooze("personal", 0)>{a.snooze_resume}</button>
                </Show>
                <Show when=move || !home_snoozed() && !me_snoozed()>
                    {move || {
                        let scope = if overview.with(|o| o.is_owner) { "home" } else { "personal" };
                        view! {
                            <button type="button" class="secondary" disabled=busy on:click=move |_| snooze(scope, 1800)>{a.snooze_30m}</button>
                            <button type="button" class="secondary" disabled=busy on:click=move |_| snooze(scope, 7200)>{a.snooze_2h}</button>
                        }
                    }}
                </Show>
            </div>
        </div>
    }
}
