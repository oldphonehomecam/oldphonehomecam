//! A new password from the emailed link (`/reset#t=…`). Cloud only: a home computer has no email.

use crate::actions::frame::Frame;
use crate::actions::login::replaced_password::NewPassword;
use crate::adapters::address::replace_url;
use crate::adapters::me::me;
use crate::adapters::page;
use crate::components::login::choose_password::ChoosePassword;
use crate::components::login::whole_page::LoginPage;
use crate::locales::w;
use crate::services::account_answers::link_token;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::{NavigateOptions, hooks::use_navigate};

/// `/reset#t=…`, the emailed link: a new password, then logged in and on to `/watch`; or, for an
/// account with a 6-digit code, the login page with a word that the password is saved.
#[component]
pub(crate) fn ResetPage() -> impl IntoView {
    let token = link_token(&page::window().location().hash().unwrap_or_default()).unwrap_or_default();
    // the token is for this visit only: out of the address bar, the history and any screenshot
    replace_url("/reset");
    let frame = expect_context::<Frame>();
    let navigate = StoredValue::new(use_navigate());
    let cloud = RwSignal::new(None::<bool>);
    spawn_local(async move {
        let lan = me().await.is_ok_and(|me| me.at_home());
        cloud.try_set(Some(!lan));
    });
    let done = Callback::new(move |()| {
        frame.cloud_signed_in.set(true);
        frame.say(w().shared.logged_in, false);
        navigate.with_value(|go| {
            go(
                "/watch",
                NavigateOptions {
                    replace: true,
                    ..NavigateOptions::default()
                },
            );
        });
    });
    let log_in = RwSignal::new(false);
    let to_log_in = Callback::new(move |()| {
        replace_url("/watch");
        log_in.set(true);
        frame.say(w().auth.reset_log_in_with_code, false);
    });
    move || {
        match (cloud.get(), log_in.get()) {
        (Some(true), true) => {
            view! { <LoginPage why=Signal::stored(Some(w().auth.reset_log_in_with_code)) on_done=done /> }.into_any()
        }
        (Some(true), false) => view! {
            <div class="login-page">
                <a class="mark" href="/"><img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam"</a>
                <div class="login-box">
                    <ChoosePassword kind=NewPassword::Reset(token.clone()) page=true on_done=done on_log_in=to_log_in />
                </div>
            </div>
        }
        .into_any(),
        (Some(false), _) => w().page.route_not_found.into_any(),
        (None, _) => view! {
            <div class="login-page">
                <a class="mark" href="/"><img src="/icons/icon.svg" alt="" width="28" height="28" />"Old Phone Home Cam"</a>
                <div class="login-box auth-skeleton" aria-busy="true">
                    <div class="sk sk-h1"></div>
                    <div class="sk sk-lead"></div>
                    <div class="sk sk-field"></div>
                    <div class="sk sk-field"></div>
                    <div class="sk sk-btn"></div>
                </div>
            </div>
        }
        .into_any(),
    }
    }
}
