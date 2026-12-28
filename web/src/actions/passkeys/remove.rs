//! Takes a passkey off the account.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::wording::account_answers::refused;
use crate::adapters::page::focus_soon;
use crate::adapters::server_request::request;
use crate::locales::w;
use crate::models::passkey::Passkey;
use crate::models::refusal::Refusal;
use crate::services::account_answers::login_too_old;
use leptos::prelude::*;
use leptos::task::spawn_local;

/// Take a passkey off the account.
pub(crate) fn remove_passkey(
    ctx: Ctx,
    list: RwSignal<Vec<Passkey>>,
    asked: RwSignal<Option<String>>,
    id: String,
    busy: RwSignal<bool>,
    err: RwSignal<String>,
) {
    if busy.get_untracked() {
        return;
    }
    busy.set(true);
    err.set(String::new());
    spawn_local(async move {
        let r = request(
            "DELETE",
            &format!("/api/passkeys/{}", js_sys::encode_uri_component(&id)),
            None,
        )
        .await;
        if busy.try_set(false).is_some() {
            return;
        }
        match r {
            // already gone counts as removed
            Ok(_) | Err(Refusal { status: 404, .. }) => {
                asked.set(None);
                list.update(|l| l.retain(|k| k.id != id));
                ctx.frame.say(w().auth.passkey_removed, false);
                focus_soon("#account-passkeys");
            }
            Err(e) => {
                err.set(
                    if e.status == 409 {
                        w().auth.passkey_only_way
                    } else if login_too_old(&e) {
                        w().auth.passkey_log_in_again_to_remove
                    } else {
                        refused(&e, w().auth.passkey_remove_failed)
                    }
                    .into(),
                );
                focus_soon(".askbox .keep");
            }
        }
    });
}
