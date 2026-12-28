//! A Wi-Fi camera's own login.

use crate::locales::w;
use domain::WifiLogin;
use leptos::prelude::*;

/// The camera's own login. `submit` gets it, and how to say what went wrong.
#[component]
pub(crate) fn WifiLoginForm(
    login_name: String,
    label: &'static str,
    busy_label: &'static str,
    submit: Callback<(WifiLogin, Callback<String>)>,
    on_back: Callback<()>,
) -> impl IntoView {
    let login_name = RwSignal::new(login_name);
    let password = RwSignal::new(String::new());
    let (shown, busy, error) = (RwSignal::new(false), RwSignal::new(false), RwSignal::new(String::new()));
    let send = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(String::new());
        let answer = Callback::new(move |why: String| {
            busy.try_set(false);
            error.try_set(why);
        });
        submit.run((
            WifiLogin {
                login_name: login_name.with_untracked(|u| u.trim().to_string()),
                password: password.get_untracked(),
            },
            answer,
        ));
    };
    view! {
        <form novalidate on:submit=send>
            <div class="field">
                <label for="wifi-account">{w().wifi.account_name}</label>
                <input id="wifi-account" type="text" autocomplete="off" autocapitalize="none" spellcheck="false" aria-describedby="wifi-login-hint" prop:value=move || login_name.get() on:input=move |e| login_name.set(event_target_value(&e)) />
            </div>
            <div class="field">
                <label for="wifi-password">{w().shared.password}</label>
                // not one the browser should offer to keep: it's the camera's
                <input id="wifi-password" type=move || if shown.get() { "text" } else { "password" } autocomplete="new-password" aria-describedby="wifi-login-hint" prop:value=move || password.get() on:input=move |e| password.set(event_target_value(&e)) />
                <p class="hint" id="wifi-login-hint">{w().wifi.the_cameras_own_not_your}</p>
            </div>
            <label class="check"><input type="checkbox" prop:checked=move || shown.get() on:change=move |e| shown.set(event_target_checked(&e)) />{w().wifi.show_password}</label>
            <p class="field-error" role="alert">{error}</p>
            <div class="actions">
                <button type="submit" disabled=busy aria-busy=move || busy.get().to_string()>{move || if busy.get() { busy_label } else { label }}</button>
                <button type="button" class="quiet" on:click=move |_| on_back.run(())>{w().wifi.back}</button>
            </div>
        </form>
    }
}
