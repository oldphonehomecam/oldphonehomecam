//! The panel "Owner log in" opens on the home Wi-Fi.

use crate::actions::login::fields::LoginFields;
use crate::actions::state::ctx::Ctx;
use crate::adapters::me::me;
use crate::adapters::page;
use crate::adapters::page::focus;
use crate::components::login::fields::password_field;
use crate::locales::{rich, w};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::answers::Me;

/// The panel "Owner log in" opens on the home Wi-Fi.
#[component]
pub(crate) fn OwnerPanel(on_done: Callback<()>, on_cancel: Callback<()>) -> impl IntoView {
    // a home without an owner password yet: no form, how to set one (asked once, on open)
    let no_owner = RwSignal::new(None::<bool>);
    // on the home computer itself, it's set right here
    let here = StoredValue::new(false);
    spawn_local(async move {
        let me = me().await;
        here.try_set_value(me.as_ref().is_ok_and(|me| matches!(me, Me::AtHome { setup: true, .. })));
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
                view! { <NoOwner here=here.get_value() keys=Callback::new(keys) on_cancel=on_cancel /> }.into_any()
            } else {
                view! { <OwnerForm keys=Callback::new(keys) on_done=on_done on_cancel=on_cancel /> }.into_any()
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
            <p>{w().login.until_its_set_anyone_on}</p>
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
    keys: Callback<leptos::ev::KeyboardEvent>,
    on_done: Callback<()>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let f = LoginFields::new(Some(expect_context::<Ctx>()));
    view! {
        <form class="panel login" on:submit=move |e| { e.prevent_default(); f.submit(on_done, None); } on:keydown=move |e| keys.run(e) novalidate>
            <h2>{w().page.owner_log_in}</h2>
            <p>{w().login.the_owner_adds_cameras_and}</p>
            {password_field(f)}
            {f.messages()}
            <div class="actions">
                {f.button()}
                <button type="button" class="secondary" on:click=move |_| on_cancel.run(())>{w().shared.cancel}</button>
            </div>
        </form>
    }
}
