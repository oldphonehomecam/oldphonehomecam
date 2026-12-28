//! Saves the account's changed password.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::login::password_change::PasswordChange;
use crate::actions::wording::account_answers::logged_out;
use crate::actions::wording::login_errors::login_failure;
use crate::adapters::http;
use crate::adapters::page::focus_soon;
use crate::locales::{fill, w};
use crate::models::failure::Failure;
use crate::services::account_answers::login_too_old;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::answers::LoginsEnded;
use protocol::{MAX_PASSWORD, MIN_PASSWORD, Reason};

impl PasswordChange {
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
            let r = http::read("POST", "/api/me/password", Some(body)).await;
            if busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(ended) => self.changed(add, ended),
                // adding one is allowed only for a while after logging in
                Err(e) if add && login_too_old(&e) => self.fail("pw-submit", w().auth.log_in_again_to_add.into()),
                Err(Failure::Refused(Reason::WrongPassword { .. })) => {
                    self.fail("pw-now", w().account.that_isnt_the_password_you.into());
                }
                Err(Failure::Refused(Reason::PasswordLength)) => {
                    self.fail("pw-new", fill(w().auth.account_use_at_most, &[("max", &MAX_PASSWORD)]));
                }
                Err(e) => self.fail("pw-submit", login_failure(&e).into()),
            }
        });
    }

    pub(crate) fn changed(self, add: bool, ended: LoginsEnded) {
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
            done.set(fill(w().account.password_changed, &[("value", &logged_out(ended))]));
            ctx.frame.say(w().account.password_changed_2, false);
        }
        // the form closed under the focus: back to its row
        focus_soon("#account-password");
    }
}
