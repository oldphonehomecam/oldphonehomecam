//! Safe "Log out" escape on the temporary-password replacement screen (A5).

use crate::actions::frame::Frame;
use crate::actions::wording::login_errors::login_failure;
use crate::adapters::http;
use crate::adapters::me::forget_me;
use crate::locales::w;
use leptos::prelude::*;
use leptos::task::spawn_local;

#[component]
pub(crate) fn TempLogout(logging_out: RwSignal<bool>, on_logged_out: Callback<()>) -> impl IntoView {
    let err = RwSignal::new(None::<&'static str>);
    let frame = expect_context::<Frame>();
    let click = move |_| {
        if logging_out.get_untracked() {
            return;
        }
        err.set(None);
        logging_out.set(true);
        spawn_local(async move {
            let r = http::ask("POST", "/api/logout", Some(serde_json::json!({}))).await;
            if logging_out.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(_) => {
                    forget_me();
                    frame.cloud_signed_in.set(false);
                    frame.say(w().watch.logged_out, false);
                    on_logged_out.run(());
                }
                Err(e) => err.set(Some(login_failure(&e))),
            }
        });
    };
    view! {
        <div class="login-foot">
            <p class="field-error" id="pw-logout-err" role="alert">{err}</p>
            <button type="button" class="quiet" id="pw-logout" disabled=logging_out
                aria-busy=move || logging_out.get().to_string() on:click=click>
                {move || if logging_out.get() { w().account.logging_out } else { w().account.log_out }}
            </button>
        </div>
    }
}
