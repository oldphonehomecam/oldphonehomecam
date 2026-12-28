//! An email with a link, or with a new account's first password.

use crate::actions::wording::login_errors::login_failure;
use crate::adapters::http;
use crate::adapters::page::focus_soon;
use crate::locales::w;
use crate::models::failure::Failure;
use crate::services::login_refusals::email_of;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Reason;

/// What the email line asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum EmailPanelKind {
    /// a link to choose a new password
    Forgot,
    /// a new account, with a temporary password
    Signup,
}

/// One line: the email address and "Send me a link" (or "Send my temporary password"), then what
/// was sent. The server answers the same whether the address has an account or not.
#[component]
pub(crate) fn EmailPanel(kind: EmailPanelKind, email: String) -> impl IntoView {
    let signup = kind == EmailPanelKind::Signup;
    let typed = RwSignal::new(email);
    let (busy, sent) = (RwSignal::new(false), RwSignal::new(false));
    // the error, and whether it is about the address
    let err = RwSignal::new(None::<(&'static str, bool)>);
    let fail = move |why: &'static str, field: bool| {
        err.set(Some((why, field)));
        focus_soon(if field { "#recovery-email" } else { "#recovery-go" });
    };
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        let email = email_of(&typed.get_untracked());
        if email.is_empty() {
            return fail(w().auth.email_needed, true);
        }
        err.set(None);
        busy.set(true);
        spawn_local(async move {
            let url = if signup { "/api/signup" } else { "/api/password/forgot" };
            let body = serde_json::json!({ "email": email, "lang": crate::locales::lang().code() });
            let r = http::ask("POST", url, Some(body)).await;
            if busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(_) => {
                    sent.set(true);
                    focus_soon("#recovery-sent");
                }
                Err(Failure::Refused(Reason::BadEmail)) => fail(w().auth.email_invalid, true),
                Err(e) => fail(login_failure(&e), false),
            }
        });
    };
    move || {
        if sent.get() {
            view! { <p class="hint" id="recovery-sent" tabindex="-1" role="status">{if signup { w().auth.signup_sent } else { w().auth.reset_sent }}</p> }.into_any()
        } else {
            view! {
                <form class="login-form" novalidate on:submit=submit>
                    <div class="field">
                        <label for="recovery-email">{w().auth.email}</label>
                        <input id="recovery-email" type="email" name="email" autocomplete="email" autocapitalize="none" spellcheck="false"
                            readonly=busy aria-describedby="recovery-err" aria-invalid=move || err.with(|e| e.is_some_and(|e| e.1)).to_string()
                            prop:value=move || typed.get() on:input=move |e| typed.set(event_target_value(&e)) />
                    </div>
                    <p class="field-error" id="recovery-err" role="alert">{move || err.get().map(|e| e.0)}</p>
                    <div class="actions">
                        <button type="submit" id="recovery-go" disabled=busy aria-busy=move || busy.get().to_string()>
                            {move || if busy.get() { w().auth.sending } else if signup { w().auth.send_temporary } else { w().auth.send_link }}
                        </button>
                    </div>
                </form>
            }
            .into_any()
        }
    }
}
