//! Sends a password-reset link or a free account's temporary password by email.

use crate::actions::frame::Frame;
use crate::actions::wording::login_errors::login_failure;
use crate::adapters::http;
use crate::adapters::page::focus_soon;
use crate::locales::{lang, w};
use crate::models::failure::Failure;
use crate::services::login_refusals::email_of;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Reason;

/// Validates `email`, posts to `/api/signup` or `/api/password/forgot`, and updates signals.
pub(crate) fn send_recovery(
    signup: bool,
    email: RwSignal<String>,
    busy: RwSignal<bool>,
    sent: RwSignal<Option<String>>,
    err: RwSignal<Option<(&'static str, bool)>>,
    frame: Frame,
) {
    if busy.get_untracked() {
        return;
    }
    let fail = move |why: &'static str, field: bool| {
        err.set(Some((why, field)));
        focus_soon(if field { "#recovery-email" } else { "#recovery-go" });
    };
    let addr = email_of(&email.get_untracked());
    if addr.is_empty() {
        return fail(w().auth.email_needed, true);
    }
    err.set(None);
    busy.set(true);
    spawn_local(async move {
        let url = if signup { "/api/signup" } else { "/api/password/forgot" };
        let body = serde_json::json!({ "email": addr, "lang": lang().code() });
        let r = http::ask("POST", url, Some(body)).await;
        if busy.try_set(false).is_some() {
            return;
        }
        match r {
            Ok(_) => {
                email.set(addr.clone());
                sent.set(Some(addr));
                frame.say(w().login.check_your_email, false);
                focus_soon("#recovery-sent");
            }
            Err(Failure::Refused(Reason::BadEmail)) => fail(w().auth.email_invalid, true),
            Err(e) => fail(login_failure(&e), false),
        }
    });
}
