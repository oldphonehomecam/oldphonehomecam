//! A Wi-Fi camera in its settings.

use crate::actions::adding::ask_wifi::trouble_words;
use crate::actions::adding::wifi_edit::WifiEdit;
use crate::actions::state::ctx::Ctx;
use crate::adapters::page::focus_soon;
use crate::components::wifi::login::WifiLoginForm;
use crate::locales::{fill, w};
use domain::{Camera, WifiCamera, WifiLogin};
use leptos::prelude::*;

/// In a camera's settings, at home: that it's a Wi-Fi camera, what's wrong with it, and a new login.
#[component]
pub(crate) fn WifiSetting(camera: Memo<Option<Camera>>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let e = WifiEdit {
        ctx,
        camera,
        this: RwSignal::new(None),
        open: RwSignal::new(false),
        saved: RwSignal::new(false),
    };
    let WifiEdit { this, open, saved, .. } = e;
    // again when it comes or goes
    let online = Memo::new(move |_| camera.with(|c| c.as_ref().is_some_and(|c| c.online)));
    Effect::new(move |_| {
        online.track();
        if ctx.lan.get() && ctx.connected.get() {
            e.load();
        }
    });
    let form = move |wifi: WifiCamera| {
        let login_name = wifi.login_name.clone();
        let submit =
            Callback::new(move |(login, answer): (WifiLogin, Callback<String>)| e.change(wifi.clone(), login, answer));
        view! { <WifiLoginForm login_name=login_name label=w().shared.save busy_label=w().wifi.checking submit=submit on_back=Callback::new(move |()| open.set(false)) /> }
    };
    move || {
        this.get().map(|camera| {
            let trouble = camera.trouble;
            view! {
                <section class="panel wifi-setting" aria-labelledby="wifi-set-title">
                    <h2 id="wifi-set-title">{w().wifi.wi_fi_camera}</h2>
                    <p>{fill(w().wifi.at_the_home_computer_records, &[("value", &camera.address)])}</p>
                    {move || trouble.filter(|_| !open.get()).map(|t| view! { <p class="field-error">{fill(w().wifi.error, &[("error", &trouble_words(t))])}</p> })}
                    {move || if open.get() { form(camera.clone()).into_any() } else {
                        view! {
                            <div class="actions">
                                <button type="button" class="secondary" on:click=move |_| { saved.set(false); open.set(true); focus_soon("#wifi-account"); }>{w().wifi.change_its_login}</button>
                                <Show when=move || saved.get()><span class="done" role="status">{w().wifi.saved}</span></Show>
                            </div>
                        }.into_any()
                    }}
                </section>
            }
        })
    }
}
