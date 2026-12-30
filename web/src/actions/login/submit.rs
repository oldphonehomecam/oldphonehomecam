//! Logs in, and says what went wrong.

use crate::actions::login::fields::{BusyKind, LoginFields};
use crate::actions::login::try_login::try_login;
use crate::adapters::page::focus_soon;
use crate::locales::w;
use crate::models::login_refusal::LoginRefusal;
use crate::services::login_refusals::email_of;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl LoginFields {
    /// `temporary`: receives `(email, current_password)` when a temporary password was used.
    pub(crate) fn submit(self, done: Callback<()>, temporary: Option<Callback<(String, String)>>) {
        if self.busy.get_untracked().is_some() || self.wait.get_untracked() > 0 {
            return;
        }
        let email = self.email.get_untracked();
        let password = self.pw.get_untracked();
        let step2 = self.code_step.get_untracked();
        let code: String = self.code.get_untracked().chars().filter(char::is_ascii_digit).collect();
        if self.at_home.is_none() && !step2 && email_of(&email).is_empty() {
            return self.fail(LoginRefusal::EmailNeeded);
        }
        if password.is_empty() {
            return self.fail(LoginRefusal::Empty);
        }
        if step2 && code.len() != 6 {
            return self.fail(LoginRefusal::BadCode);
        }
        self.err.set(None);
        self.waited.set(false);
        self.shown.set(false);
        self.busy.set(Some(BusyKind::Password));
        spawn_local(async move {
            let r = try_login(
                self.at_home,
                &email,
                &password,
                if step2 { code } else { String::new() },
            )
            .await;
            // the form may have gone meanwhile (the page left)
            if self.busy.try_set(None).is_some() {
                return;
            }
            match r {
                Ok(must_change) => {
                    self.pw.set(String::new());
                    self.code.set(String::new());
                    if let (Some(temporary), Some(who)) = (temporary, must_change) {
                        temporary.run((who, password));
                    } else {
                        done.run(());
                    }
                }
                Err(LoginRefusal::CodeNeeded) => {
                    self.code_step.set(true);
                    self.frame.say(w().login.code_prompt, false);
                    focus_soon("#owner-code");
                }
                Err(LoginRefusal::Wait(s)) => self.start_wait(s),
                Err(e) => self.fail(e),
            }
        });
    }

    /// Say why, and put focus where the fix is.
    pub(crate) fn fail(self, e: LoginRefusal) {
        self.err.set(Some(e));
        match e {
            LoginRefusal::Wrong { code: true, .. } => {
                self.code.set(String::new());
                focus_soon("#owner-code");
            }
            LoginRefusal::BadCode => focus_soon("#owner-code"),
            LoginRefusal::Wrong { .. } => {
                self.pw.set(String::new());
                focus_soon("#owner-pw");
            }
            LoginRefusal::Empty => focus_soon("#owner-pw"),
            LoginRefusal::EmailNeeded => {
                self.code_step.set(false);
                self.code.set(String::new());
                focus_soon("#owner-email");
            }
            LoginRefusal::PasskeyUnknown | LoginRefusal::PasskeyFailed => focus_soon("#passkey-go"),
            _ => focus_soon("#owner-go"),
        }
    }
}
