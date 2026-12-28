//! Saves a password the person chose: after a temporary one, or from the emailed link.

use crate::adapters::page::focus_soon;
use crate::adapters::server_request::request;
use crate::locales::{fill, w};
use crate::models::refusal::Refusal;
use crate::services::account_answers::logged_in;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::json;

/// The server's limits on a password's length, in characters.
pub(crate) const MIN_PASSWORD: usize = 10;

pub(crate) const MAX_PASSWORD: usize = 256;

/// What the new password replaces.
#[derive(Clone)]
pub(crate) enum NewPassword {
    /// the temporary password just used to log in, kept in memory from the form
    Temporary(String),
    /// the token of the emailed link
    Reset(String),
}

/// The new password as it is typed, twice.
#[derive(Clone, Copy)]
pub(crate) struct PasswordChoice {
    pub(crate) kind: StoredValue<NewPassword>,
    /// from an emailed link
    pub(crate) reset: bool,
    pub(crate) next: RwSignal<String>,
    pub(crate) again: RwSignal<String>,
    pub(crate) shown: RwSignal<bool>,
    pub(crate) busy: RwSignal<bool>,
    /// the link is no good: say so, and offer a new one
    pub(crate) expired: RwSignal<bool>,
    /// which field is wrong (or the button, when it's not about a field), and why
    pub(crate) bad: RwSignal<Option<(&'static str, String)>>,
    pub(crate) on_done: Callback<()>,
    pub(crate) on_log_in: Option<Callback<()>>,
}

impl PasswordChoice {
    pub(crate) fn new(kind: NewPassword, on_done: Callback<()>, on_log_in: Option<Callback<()>>) -> Self {
        let reset = matches!(kind, NewPassword::Reset(_));
        let kind = StoredValue::new(kind);
        Self {
            kind,
            reset,
            next: RwSignal::new(String::new()),
            again: RwSignal::new(String::new()),
            shown: RwSignal::new(false),
            busy: RwSignal::new(false),
            expired: RwSignal::new(kind.with_value(|k| matches!(k, NewPassword::Reset(t) if t.is_empty()))),
            bad: RwSignal::new(None::<(&'static str, String)>),
            on_done,
            on_log_in,
        }
    }

    pub(crate) fn fail(self, at: &'static str, why: String) {
        self.bad.set(Some((at, why)));
        focus_soon(format!("#{at}"));
    }

    pub(crate) fn submit(self) {
        if self.busy.get_untracked() {
            return;
        }
        let password = self.next.get_untracked();
        let n = password.chars().count();
        if n < MIN_PASSWORD {
            return self.fail("pw-choose", w().setup.use_at_least_10_characters.into());
        }
        if n > MAX_PASSWORD {
            return self.fail("pw-choose", fill(w().auth.password_too_long, &[("max", &MAX_PASSWORD)]));
        }
        if password != self.again.get_untracked() {
            return self.fail("pw-again", w().setup.the_two_passwords_differ.into());
        }
        self.bad.set(None);
        self.shown.set(false);
        self.busy.set(true);
        let (url, body) = self.kind.with_value(|k| match k {
            NewPassword::Temporary(current) => ("/api/me/password", json!({ "current": current, "new": password })),
            NewPassword::Reset(token) => ("/api/password/reset", json!({ "token": token, "password": password })),
        });
        spawn_local(async move {
            let r = request("POST", url, Some(body)).await;
            // the page may have gone meanwhile
            if self.busy.try_set(false).is_some() {
                return;
            }
            self.answered(r);
        });
    }

    pub(crate) fn answered(self, r: Result<String, Refusal>) {
        let Self {
            reset,
            expired,
            on_done,
            on_log_in,
            ..
        } = self;
        match r {
            Ok(body) => {
                self.next.set(String::new());
                self.again.set(String::new());
                match on_log_in {
                    Some(log_in) if !logged_in(&body) => log_in.run(()),
                    _ => on_done.run(()),
                }
            }
            Err(e) if e.bad_length() => {
                self.fail("pw-choose", fill(w().auth.password_too_long, &[("max", &MAX_PASSWORD)]));
            }
            Err(e) if reset && e.status == 400 => {
                expired.set(true);
                focus_soon("#pw-expired");
            }
            Err(e) => self.fail("pw-save", e.line().into()),
        }
    }
}
