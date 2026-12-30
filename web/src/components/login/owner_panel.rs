//! The panel "Owner log in" opens on the home Wi-Fi (B1).

use crate::actions::state::ctx::Ctx;
use crate::adapters::me::me;
use crate::adapters::page::{self, focus};
use crate::components::login::auth_shell::auth_skeleton;
use crate::components::login::owner_form::OwnerForm;
use crate::locales::{rich, w};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::answers::Me;

pub(crate) fn home_badge(home_name: Memo<String>) -> impl IntoView {
    view! {
        <Show when=move || !home_name.with(String::is_empty)>
            <p class="home-badge" translate="no" title=move || home_name.get()>{home_name}</p>
        </Show>
    }
}

pub(crate) fn card_title(page: bool, text: Signal<&'static str>) -> AnyView {
    if page {
        view! { <h1 class="auth-title">{text}</h1> }.into_any()
    } else {
        view! { <h2 class="auth-title">{text}</h2> }.into_any()
    }
}

/// The panel "Owner log in" opens on the home Wi-Fi.
#[component]
pub(crate) fn OwnerPanel(
    #[prop(optional)] page: bool,
    on_done: Callback<()>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let no_owner = RwSignal::new(None::<bool>);
    let cloud_login = RwSignal::new(false);
    let here_flag = StoredValue::new(false);
    let home_name = Memo::new(move |_| ctx.homes.with(|v| v.first().map_or_default(|h| h.name.clone())));
    spawn_local(async move {
        let me = me().await;
        here_flag.try_set_value(me.as_ref().is_ok_and(|m| matches!(m, Me::AtHome { setup: true, .. })));
        cloud_login.try_set(
            me.as_ref()
                .is_ok_and(|m| matches!(m, Me::AtHome { cloud_login: true, .. })),
        );
        let none = me.is_ok_and(|m| matches!(m, Me::AtHome { no_owner: true, .. }));
        no_owner.try_set(Some(none));
        request_animation_frame(move || {
            focus(if none {
                ".login-box a, .login-box button"
            } else {
                "#owner-pw"
            });
        });
    });
    let keys = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Escape" {
            e.prevent_default();
            on_cancel.run(());
        }
    };
    view! {
        <div class="login-page" class:owner-overlay=!page on:keydown=keys>
            {page.then(|| view! {
                <button type="button" class="auth-back" on:click=move |_| on_cancel.run(())>"‹ "{w().shared.your_cameras}</button>
            })}
            <div class="login-box">
                {move || match no_owner.get() {
                    None => auth_skeleton(),
                    Some(true) => view! {
                        <NoOwner page=page here=here_flag.get_value() home_name=home_name on_cancel=on_cancel />
                    }.into_any(),
                    Some(false) => view! {
                        <OwnerForm page=page cloud_login=cloud_login home_name=home_name on_done=on_done on_cancel=on_cancel />
                    }.into_any(),
                }}
            </div>
        </div>
    }
}

/// No owner password yet: what that means, and where it's set.
#[component]
fn NoOwner(page: bool, here: bool, home_name: Memo<String>, on_cancel: Callback<()>) -> impl IntoView {
    let port = page::window().location().port().unwrap_or_default();
    view! {
        {home_badge(home_name)}
        {card_title(page, Signal::stored(w().login.no_owner_password_yet))}
        <p class="lead">{w().login.no_owner_password_hint}</p>
        {(!here).then(|| view! {
            <div class="auth-notice"><p>{rich(w().login.set_owner_here, |key| (key == "address").then(|| view! { <code>{format!("http://localhost:{port}")}</code> }.into_any()))}</p></div>
        })}
        {here.then(|| view! { <a class="button auth-full" href="/">{w().login.set_it_now}</a> })}
        {(!page).then(|| view! { <div class="auth-foot-center"><button type="button" class="quiet auth-full-quiet" on:click=move |_| on_cancel.run(())>{w().shared.close}</button></div> })}
    }
}
