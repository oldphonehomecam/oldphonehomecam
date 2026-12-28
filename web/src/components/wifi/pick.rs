//! Finds a Wi-Fi camera on the network, or by its address.

use crate::actions::adding::ask_wifi::ask_wifi;
use crate::actions::homes::ctx::Ctx;
use crate::actions::wording::reasons::reason;
use crate::adapters::page::focus_soon;
use crate::locales::{fill, w};
use crate::models::res::Res;
use crate::models::wifi_step::WifiStep;
use domain::WifiFound;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::WifiAct;

/// The ones that answer on the network, or an address typed.
#[component]
pub(crate) fn PickWifi(go: Callback<WifiStep>, on_back: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let found = RwSignal::new(None::<Res<Vec<WifiFound>>>);
    let address = RwSignal::new(String::new());
    let error = RwSignal::new("");
    let find = move || {
        found.set(None);
        spawn_local(async move {
            let f = ask_wifi(ctx, WifiAct::Find).await;
            found.try_set(Some(f));
        });
    };
    find();
    let next = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let a = address.with_untracked(|a| a.trim().to_string());
        if a.is_empty() {
            error.set(w().wifi.type_the_cameras_address);
            return focus_soon("#wifi-address");
        }
        go.run(WifiStep::Login {
            address: a,
            name: String::new(),
        });
    };
    view! {
        <h3 id="wifi-title" tabindex="-1">{w().wifi.wi_fi_cameras_at_home}</h3>
        <div role="status">
            {move || match found.get() {
                None => view! { <p class="hint">{w().wifi.looking_for_cameras_on_your}</p> }.into_any(),
                Some(Err(e)) => view! { <p class="field-error">{fill(w().wifi.couldnt_look_for_them, &[("value", &reason(&e))])}</p> }.into_any(),
                Some(Ok(v)) if v.is_empty() => view! { <p class="hint">{w().wifi.no_camera_answered_some_dont}</p> }.into_any(),
                Some(Ok(v)) => view! {
                    <ul class="wifi-found">
                        {v.into_iter().map(|f| {
                            let name = if f.name.is_empty() { w().wifi.camera.to_string() } else { f.name.clone() };
                            let (address, called) = (f.address.clone(), f.name.clone());
                            view! {
                                <li><button type="button" class="secondary" disabled=f.added on:click=move |_| go.run(WifiStep::Login { address: address.clone(), name: called.clone() })>
                                    <span class="name">{name}</span>
                                    <span class="hint">{if f.added { w().wifi.added_already.to_string() } else { f.address }}</span>
                                </button></li>
                            }
                        }).collect_view()}
                    </ul>
                }.into_any(),
            }}
        </div>
        <Show when=move || found.with(Option::is_some)>
            <button type="button" class="quiet" on:click=move |_| find()>{w().wifi.look_again}</button>
        </Show>
        <form novalidate on:submit=next>
            <div class="field">
                <label for="wifi-address">{w().wifi.camera_address}</label>
                <input id="wifi-address" type="text" autocomplete="off" autocapitalize="none" spellcheck="false" placeholder="192.168.1.30" aria-describedby="wifi-address-hint wifi-address-err" aria-invalid=move || (!error.get().is_empty()).to_string()
                    prop:value=move || address.get() on:input=move |e| { address.set(event_target_value(&e)); error.set(""); } />
                <p class="hint" id="wifi-address-hint">{w().wifi.its_own_app_shows_it}</p>
                <p class="field-error" id="wifi-address-err" role="alert">{error}</p>
            </div>
            <div class="actions">
                <button type="submit">{w().wifi.next}</button>
                <button type="button" class="quiet" on:click=move |_| on_back.run(())>{w().wifi.back}</button>
            </div>
        </form>
    }
}
