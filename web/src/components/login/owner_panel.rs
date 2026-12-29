//! The panel "Owner log in" opens on the home Wi-Fi.

use crate::actions::login::fields::LoginFields;
use crate::actions::state::ctx::Ctx;
use crate::adapters::address::{go, here};
use crate::adapters::http;
use crate::adapters::me::me;
use crate::adapters::page;
use crate::adapters::page::focus;
use crate::components::login::fields::{code_field, password_field};
use crate::locales::{rich, w};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::answers::Me;
use serde::Deserialize;

#[derive(Deserialize)]
struct Started {
    authorize_url: String,
}

/// The panel "Owner log in" opens on the home Wi-Fi.
#[component]
pub(crate) fn OwnerPanel(on_done: Callback<()>, on_cancel: Callback<()>) -> impl IntoView {
    let no_owner = RwSignal::new(None::<bool>);
    let cloud_login = RwSignal::new(false);
    let here_flag = StoredValue::new(false);
    spawn_local(async move {
        let me = me().await;
        here_flag.try_set_value(me.as_ref().is_ok_and(|me| matches!(me, Me::AtHome { setup: true, .. })));
        cloud_login.try_set(
            me.as_ref()
                .is_ok_and(|me| matches!(me, Me::AtHome { cloud_login: true, .. })),
        );
        let none = me.is_ok_and(|me| matches!(me, Me::AtHome { no_owner: true, .. }));
        no_owner.try_set(Some(none));
        request_animation_frame(move || {
            focus(if none { ".panel.login button" } else { "#owner-pw" });
        });
    });
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" {
            e.prevent_default();
            on_cancel.run(());
        }
    };
    move || {
        no_owner.get().map(|none| {
            if none {
                view! { <NoOwner here=here_flag.get_value() keys=Callback::new(keys) on_cancel=on_cancel /> }.into_any()
            } else {
                view! { <OwnerForm cloud_login=cloud_login keys=Callback::new(keys) on_done=on_done on_cancel=on_cancel /> }.into_any()
            }
        })
    }
}

/// No owner password yet: what that means, and where it's set.
#[component]
pub(crate) fn NoOwner(here: bool, keys: Callback<leptos::ev::KeyboardEvent>, on_cancel: Callback<()>) -> impl IntoView {
    let port = page::window().location().port().unwrap_or_default();
    view! {
        <div class="panel login" on:keydown=move |e| keys.run(e)>
            <h2>{w().login.no_owner_password_yet}</h2>
            <p>{w().login.no_owner_password_hint}</p>
            {(!here).then(|| view! { <p>{rich(w().login.set_owner_here, |key| (key == "address").then(|| view! { <code>{format!("http://localhost:{port}")}</code> }.into_any()))}</p> })}
            <div class="actions">
                {here.then(|| view! { <a class="button" href="/">{w().login.set_it_now}</a> })}
                <button type="button" class="secondary" on:click=move |_| on_cancel.run(())>{w().shared.close}</button>
            </div>
        </div>
    }
}

#[component]
pub(crate) fn OwnerForm(
    cloud_login: RwSignal<bool>,
    keys: Callback<leptos::ev::KeyboardEvent>,
    on_done: Callback<()>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let f = LoginFields::new(Some(expect_context::<Ctx>()));
    let via_account = move |_| {
        let body = serde_json::json!({ "return_url": here().split('#').next().unwrap_or_default() });
        spawn_local(async move {
            if let Ok(s) = http::read::<Started>("POST", "/api/owner/account/start", Some(body)).await {
                go(&s.authorize_url);
            }
        });
    };
    view! {
        <form class="panel login" on:submit=move |e| { e.prevent_default(); f.submit(on_done, None); } on:keydown=move |e| keys.run(e) novalidate>
            <h2>{w().page.owner_log_in}</h2>
            <p>{w().login.owner_hint}</p>
            <Show when=move || f.code_step.get() fallback=move || view! { {password_field(f)} }>{code_field(f)}</Show>
            {f.messages()}
            <div class="actions">
                {f.button()}
                <button type="button" class="secondary" on:click=move |_| on_cancel.run(())>{w().shared.cancel}</button>
            </div>
            <Show when=move || cloud_login.get() && !f.code_step.get()>
                <div class="actions"><button type="button" class="quiet" on:click=via_account>{w().auth.log_in_with_account}</button></div>
            </Show>
        </form>
    }
}
