//! Ready-made Wi-Fi cameras (docs/design/01-home.md, Add a Wi-Fi camera): found on the network or by their
//! address, their login, what they see, a name. At home only: the login goes to the home computer, and stays
//! there.

use crate::actions::adding::ask_wifi::look_at;
use crate::actions::state::ctx::Ctx;
use crate::adapters::page::focus_soon;
use crate::components::wifi::login::WifiLoginForm;
use crate::components::wifi::names::NameWifi;
use crate::components::wifi::pick::PickWifi;
use crate::locales::{fill, w};
use crate::models::wifi_step::WifiStep;
use domain::WifiLogin;
use leptos::prelude::*;

/// The steps, in the "Add a camera" window. `on_close` gets the new camera's id.
#[component]
pub(crate) fn AddWifi(on_close: Callback<Option<String>>, on_back: Callback<()>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let step = RwSignal::new(WifiStep::Pick);
    let go = Callback::new(move |s: WifiStep| {
        step.set(s);
        focus_soon("#wifi-title");
    });
    move || {
        match step.get() {
        WifiStep::Pick => view! { <PickWifi go=go on_back=on_back /> }.into_any(),
        WifiStep::Login { address, name } => view! {
            <h3 id="wifi-title" tabindex="-1">{if name.is_empty() { address.clone() } else { name.clone() }}</h3>
            <WifiLoginForm login_name=String::new() label=w().wifi.connect busy_label=w().wifi.connecting on_back=Callback::new(move |()| go.run(WifiStep::Pick))
                submit=Callback::new(move |(login, answer): (WifiLogin, Callback<String>)| look_at(ctx, go, address.clone(), name.clone(), login, answer)) />
        }
        .into_any(),
        WifiStep::Name { views, login } => view! { <NameWifi views=views login=login go=go /> }.into_any(),
        WifiStep::Done { id, names } => view! {
            <div class="qr-paired" role="status">
                <p class="paired-head" id="wifi-title" tabindex="-1"><i class="dot ok" aria-hidden="true"></i>{fill(w().wifi.added, &[("name", &names.join(w().shared.list_separator))])}</p>
                <p class="hint">{if names.len() > 1 {
                    w().wifi.the_home_computer_records_them
                } else {
                    w().wifi.the_home_computer_records_it
                }}</p>
                <div class="actions"><button type="button" on:click=move |_| on_close.run(Some(id.clone()))>{w().wifi.done}</button></div>
            </div>
        }
        .into_any(),
    }
    }
}
