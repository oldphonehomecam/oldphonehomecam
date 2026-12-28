//! Logs in, and says what went wrong.

use crate::actions::login::fields::LoginFields;
use crate::actions::login::try_login::try_login;
use crate::adapters::page::focus_soon;
use crate::locales::w;
use crate::models::login_refusal::LoginRefusal;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl LoginFields {
    /// `temporary`: where the password goes when it was a temporary one (the cloud's login page).
    pub(crate) fn submit(self, done: Callback<()>, temporary: Option<Callback<String>>) {
        if self.busy.get_untracked() || self.wait.get_untracked() > 0 {
            return;
        }
        let password = self.pw.get_untracked();
        let step2 = self.code_step.get_untracked();
        let code: String = self.code.get_untracked().chars().filter(char::is_ascii_digit).collect();
        if password.is_empty() {
            return self.fail(LoginRefusal::Empty);
        }
        if step2 && code.len() != 6 {
            return self.fail(LoginRefusal::BadCode);
        }
        self.err.set(None);
        self.waited.set(false);
        self.shown.set(false);
        self.busy.set(true);
        spawn_local(async move {
            let r = try_login(
                self.at_home,
                &self.email.get_untracked(),
                &password,
                if step2 { code } else { String::new() },
            )
            .await;
            // the form may have gone meanwhile (the page left)
            if self.busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(must_change) => {
                    self.pw.set(String::new());
                    self.code.set(String::new());
                    if let Some(temporary) = temporary.filter(|_| must_change) {
                        temporary.run(password);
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
