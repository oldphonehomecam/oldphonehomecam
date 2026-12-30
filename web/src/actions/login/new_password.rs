//! Saves a password the person chose: after a temporary one, or from the emailed link.

use crate::actions::login::replaced_password::NewPassword;
use crate::actions::wording::login_errors::login_failure;
use crate::adapters::page::focus_soon;
use crate::locales::{fill, w};
use crate::models::failure::Failure;
use crate::models::res::Res;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::{MAX_PASSWORD, MIN_PASSWORD, Reason};

/// The new password as it is typed, twice.
#[derive(Clone, Copy)]
pub(crate) struct PasswordChoice {
    pub(crate) kind: StoredValue<NewPassword>,
    pub(crate) reset: bool,
    pub(crate) next: RwSignal<String>,
    pub(crate) again: RwSignal<String>,
    pub(crate) shown: [RwSignal<bool>; 2],
    pub(crate) busy: RwSignal<bool>,
    pub(crate) expired: RwSignal<bool>,
    pub(crate) bad: RwSignal<Option<(&'static str, String)>>,
    pub(crate) on_done: Callback<()>,
    pub(crate) on_log_in: Option<Callback<()>>,
}

impl PasswordChoice {
    pub(crate) fn new(kind: NewPassword, on_done: Callback<()>, on_log_in: Option<Callback<()>>) -> Self {
        let reset = matches!(kind, NewPassword::Reset(_));
        let expired = RwSignal::new(matches!(&kind, NewPassword::Reset(t) if t.is_empty()));
        Self {
            kind: StoredValue::new(kind),
            reset,
            next: RwSignal::new(String::new()),
            again: RwSignal::new(String::new()),
            shown: [RwSignal::new(false), RwSignal::new(false)],
            busy: RwSignal::new(false),
            expired,
            bad: RwSignal::new(None),
            on_done,
            on_log_in,
        }
    }

    pub(crate) fn len_ok(self) -> bool {
        self.next
            .with(|p| (MIN_PASSWORD..=MAX_PASSWORD).contains(&p.chars().count()))
    }

    pub(crate) fn match_ok(self) -> bool {
        self.len_ok() && self.again.with(|a| !a.is_empty() && self.next.with(|n| a == n))
    }

    pub(crate) fn has_error(self, at: &'static str) -> bool {
        self.bad.with(|b| b.as_ref().is_some_and(|b| b.0 == at))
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
        self.shown.iter().for_each(|s| s.set(false));
        self.busy.set(true);
        let kind = self.kind.get_value();
        spawn_local(async move {
            let r = kind.save(password).await;
            if self.busy.try_set(false).is_none() {
                self.answered(r);
            }
        });
    }

    pub(crate) fn answered(self, r: Res<bool>) {
        match r {
            Ok(logged_in) => {
                self.next.set(String::new());
                self.again.set(String::new());
                self.on_log_in.filter(|_| !logged_in).unwrap_or(self.on_done).run(());
            }
            Err(Failure::Refused(Reason::PasswordLength)) => {
                self.fail("pw-choose", fill(w().auth.password_too_long, &[("max", &MAX_PASSWORD)]));
            }
            Err(Failure::Refused(Reason::LinkExpired)) => {
                self.expired.set(true);
                focus_soon("#recovery-email");
            }
            Err(e) => self.fail("pw-save", login_failure(&e).into()),
        }
    }
}
