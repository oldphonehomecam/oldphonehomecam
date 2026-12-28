//! Logs in with a passkey.

use crate::actions::login::fields::LoginFields;
use crate::actions::passkeys::browser_answer::PasskeyError;
use crate::actions::passkeys::ceremonies::passkey_login;
use crate::adapters::page::focus_soon;
use crate::models::login_refusal::LoginRefusal;
use crate::services::login_refusals::cloud_refusal;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl LoginFields {
    /// Log in with a passkey the browser offers. Closing the browser's prompt says nothing.
    pub(crate) fn passkey(self, done: Callback<()>) {
        if self.busy.get_untracked() || self.wait.get_untracked() > 0 {
            return;
        }
        self.err.set(None);
        self.waited.set(false);
        self.busy.set(true);
        spawn_local(async move {
            let r = passkey_login().await;
            if self.busy.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(_) => {
                    self.pw.set(String::new());
                    self.code.set(String::new());
                    done.run(());
                }
                Err(PasskeyError::Cancelled) => focus_soon("#passkey-go"),
                Err(PasskeyError::Exists | PasskeyError::Browser) => self.fail(LoginRefusal::PasskeyFailed),
                Err(PasskeyError::Server(e)) => match cloud_refusal(&e, true) {
                    LoginRefusal::Wait(s) => self.start_wait(s),
                    other => self.fail(other),
                },
            }
        });
    }
}
