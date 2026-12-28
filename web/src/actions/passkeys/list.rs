//! The account's passkeys: read, added, removed.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::passkeys::browser_answer::PasskeyError;
use crate::actions::passkeys::ceremonies::add_passkey;
use crate::actions::wording::account_answers::refused;
use crate::adapters::page::focus_soon;
use crate::adapters::server_request::request;
use crate::locales::w;
use crate::models::passkey::Passkey;
use crate::services::account_answers::login_too_old;
use leptos::prelude::*;
use leptos::task::spawn_local;

pub(crate) async fn load_passkeys() -> Result<Vec<Passkey>, &'static str> {
    let body = request("GET", "/api/passkeys", None)
        .await
        .map_err(|e| refused(&e, w().auth.passkey_list_failed))?;
    serde_json::from_str(&body).map_err(|e| {
        leptos::logging::log!("passkeys: {e}");
        w().auth.passkey_list_failed
    })
}

/// The account's passkeys, as the server lists them.
#[derive(Clone, Copy)]
pub(crate) struct PasskeyList {
    pub(crate) ctx: Ctx,
    pub(crate) open: RwSignal<bool>,
    pub(crate) busy: RwSignal<bool>,
    pub(crate) list: RwSignal<Vec<Passkey>>,
    /// the one whose Remove was asked
    pub(crate) asked: RwSignal<Option<String>>,
    pub(crate) err: RwSignal<&'static str>,
}

impl PasskeyList {
    pub(crate) fn new(ctx: Ctx) -> Self {
        let (open, busy) = (RwSignal::new(false), RwSignal::new(false));
        Self {
            ctx,
            open,
            busy,
            list: RwSignal::new(vec![]),
            asked: RwSignal::new(None),
            err: RwSignal::new(""),
        }
    }

    pub(crate) fn load(self) {
        let Self { busy, list, err, .. } = self;
        busy.set(true);
        spawn_local(async move {
            let r = load_passkeys().await;
            if busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(keys) => list.set(keys),
                Err(why) => err.set(why),
            }
        });
    }

    pub(crate) fn add(self) {
        let Self {
            ctx, busy, asked, err, ..
        } = self;
        if busy.get_untracked() {
            return;
        }
        asked.set(None);
        err.set("");
        busy.set(true);
        spawn_local(async move {
            let r = add_passkey().await;
            if busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(()) => {
                    ctx.frame.say(w().auth.passkey_added, false);
                    self.load();
                }
                Err(PasskeyError::Cancelled) => {}
                Err(PasskeyError::Exists) => err.set(w().auth.passkey_exists),
                Err(PasskeyError::Browser) => err.set(w().auth.passkey_add_failed),
                Err(PasskeyError::Server(e)) if login_too_old(&e) => err.set(w().auth.passkey_log_in_again_to_add),
                Err(PasskeyError::Server(e)) => err.set(refused(&e, w().auth.passkey_add_failed)),
            }
            focus_soon("#passkey-add");
        });
    }
}
