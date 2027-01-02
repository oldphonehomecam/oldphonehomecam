//! Per-person notification channel toggles (Android push and Email) on the Alerts page.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::actions::alerts_api;
use crate::locales::w;
use crate::models::alerts::AlertsOverview;

#[component]
pub(crate) fn MyPrefsBox(
    home_id: Signal<String>,
    overview: RwSignal<AlertsOverview>,
    err: RwSignal<Option<String>>,
    reload: Callback<()>,
) -> impl IntoView {
    let busy = RwSignal::new(false);
    let save = move |push: bool, email: bool| {
        let hid = home_id.get_untracked();
        busy.set(true);
        spawn_local(async move {
            let res = alerts_api::set_my_prefs(&hid, push, email).await;
            busy.set(false);
            if res.is_err() {
                err.set(Some(w().alerts.save_failed.into()));
            } else {
                reload.run(());
            }
        });
    };
    let a = &w().alerts;
    view! {
        <section class="alert-card">
            <h3>{a.my_prefs_title}</h3>
            <div class="alert-checks">
                <label>
                    <input type="checkbox" disabled=busy
                        prop:checked=move || overview.with(|o| o.my_prefs.push_on)
                        on:change=move |e| save(event_target_checked(&e), overview.with_untracked(|o| o.my_prefs.email_on)) />
                    {a.ch_push}
                </label>
                <label>
                    <input type="checkbox" disabled=busy
                        prop:checked=move || overview.with(|o| o.my_prefs.email_on)
                        on:change=move |e| save(overview.with_untracked(|o| o.my_prefs.push_on), event_target_checked(&e)) />
                    {a.ch_email}
                </label>
            </div>
        </section>
    }
}
