//! Changes the account's password, or adds one.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::homes::ctx::Ctx;
use crate::actions::login::new_password::{MAX_PASSWORD, MIN_PASSWORD};
use crate::actions::wording::account_answers::logged_out;
use crate::adapters::page::focus_soon;
use crate::adapters::server_request::request;
use crate::locales::{fill, w};
use leptos::prelude::*;
use leptos::task::spawn_local;

/// The account's password, being changed (or added).
#[derive(Clone, Copy)]
pub(crate) struct PasswordChange {
    pub(crate) ctx: Ctx,
    pub(crate) now: RwSignal<String>,
    pub(crate) new: RwSignal<String>,
    pub(crate) shown: RwSignal<bool>,
    pub(crate) open: RwSignal<bool>,
    /// what was done, in the row
    pub(crate) done: RwSignal<String>,
    /// which field is wrong, and why
    pub(crate) bad: RwSignal<Option<(&'static str, String)>>,
    pub(crate) busy: RwSignal<bool>,
}

impl PasswordChange {
    pub(crate) fn new(ctx: Ctx) -> Self {
        let (now, new, shown) = (
            RwSignal::new(String::new()),
            RwSignal::new(String::new()),
            RwSignal::new(false),
        );
        let (open, done) = (RwSignal::new(false), RwSignal::new(String::new()));
        Self {
            ctx,
            now,
            new,
            shown,
            open,
            done,
            bad: RwSignal::new(None),
            busy: RwSignal::new(false),
        }
    }

    pub(crate) fn fail(self, field: &'static str, why: String) {
        self.bad.set(Some((field, why)));
        focus_soon(format!("#{field}"));
    }

    pub(crate) fn submit(self) {
        let Self { ctx, bad, busy, .. } = self;
        if busy.get_untracked() {
            return;
        }
        let add = !ctx.account.with_untracked(|a| a.has_password);
        let current = if add { String::new() } else { self.now.get_untracked() };
        let next = self.new.get_untracked();
        bad.set(None);
        if !add && current.is_empty() {
            return self.fail("pw-now", w().account.type_the_password_you_use.into());
        }
        match next.chars().count() {
            n if n < MIN_PASSWORD => return self.fail("pw-new", w().account.use_10_characters_or_more.into()),
            n if n > MAX_PASSWORD => {
                return self.fail("pw-new", fill(w().auth.account_use_at_most, &[("max", &MAX_PASSWORD)]));
            }
            _ => {}
        }
        busy.set(true);
        spawn_local(async move {
            let body = serde_json::json!({ "current": current, "new": next });
            let r = request("POST", "/api/me/password", Some(body)).await;
            if busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(body) => self.changed(add, &body),
                // adding one is allowed only for a while after logging in
                Err(e) if add && e.status == 401 => self.fail("pw-submit", w().auth.log_in_again_to_add.into()),
                Err(e) if e.status == 401 && e.body.starts_with("wrong password") => {
                    self.fail("pw-now", w().account.that_isnt_the_password_you.into());
                }
                Err(e) if e.bad_length() => {
                    self.fail("pw-new", fill(w().auth.account_use_at_most, &[("max", &MAX_PASSWORD)]));
                }
                Err(e) => self.fail("pw-submit", e.line().into()),
            }
        });
    }

    pub(crate) fn changed(self, add: bool, body: &str) {
        let Self { ctx, done, .. } = self;
        ctx.account.update(|a| a.has_password = true);
        self.now.set(String::new());
        self.new.set(String::new());
        self.shown.set(false);
        self.open.set(false);
        if add {
            done.set(w().auth.password_added.into());
            ctx.frame.say(w().auth.password_added, false);
        } else {
            done.set(fill(w().account.password_changed, &[("value", &logged_out(body))]));
            ctx.frame.say(w().account.password_changed_2, false);
        }
        // the form closed under the focus: back to its row
        focus_soon("#account-password");
    }
}
