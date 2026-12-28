//! Counts down the wait after too many wrong tries.

use crate::actions::login::fields::LoginFields;
use crate::actions::wording::login_errors::wait_line;
use crate::adapters::page::focus;
use crate::adapters::{clock, page};
use crate::locales::w;
use crate::models::login_refusal::LoginRefusal;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl LoginFields {
    /// Count a wait down, then say it's over.
    pub(crate) fn start_wait(self, s: u64) {
        self.err.set(Some(LoginRefusal::Wait(s)));
        self.wait.set(s);
        self.frame.say(wait_line(s), true);
        self.wait_gen.update_value(|g| *g += 1);
        let mine = self.wait_gen.get_value();
        spawn_local(async move {
            loop {
                clock::sleep(1000).await;
                if self.wait_gen.try_get_value() != Some(mine) {
                    return;
                }
                let left = self.wait.get_untracked().saturating_sub(1);
                self.wait.set(left);
                if left == 0 {
                    break;
                }
            }
            self.err.set(None);
            self.waited.set(true);
            self.frame.say(w().login.you_can_try_again_now, false);
            // the disabled button let go of the focus: back to the field
            let lost = page::window()
                .document()
                .and_then(|d| d.active_element())
                .is_none_or(|a| a.tag_name() == "BODY" || a.id() == "owner-go");
            if lost {
                focus(if self.code_step.get_untracked() {
                    "#owner-code"
                } else {
                    "#owner-pw"
                });
            }
        });
    }
}
