//! The login form's state, shared by the page and the panel.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::frame::Frame;
use crate::actions::homes::ctx::Ctx;
use crate::actions::wording::login_errors::wait_line;
use crate::locales::w;
use crate::models::login_refusal::LoginRefusal;
use leptos::prelude::*;

/// The form's state, shared by the page and the panel.
#[derive(Clone, Copy)]
pub(crate) struct LoginFields {
    pub(crate) frame: Frame,
    /// the home computer's own page: it is asked, on the page's connection
    pub(crate) at_home: Option<Ctx>,
    pub(crate) email: RwSignal<String>,
    pub(crate) pw: RwSignal<String>,
    pub(crate) code: RwSignal<String>,
    /// asking for the code (two-step login)
    pub(crate) code_step: RwSignal<bool>,
    pub(crate) err: RwSignal<Option<LoginRefusal>>,
    /// seconds still to wait (0: none)
    pub(crate) wait: RwSignal<u64>,
    /// a wait just ended
    pub(crate) waited: RwSignal<bool>,
    pub(crate) busy: RwSignal<bool>,
    pub(crate) shown: RwSignal<bool>,
    pub(crate) caps: RwSignal<bool>,
    /// a newer wait ends the count of an older one
    pub(crate) wait_gen: StoredValue<u32>,
}

impl LoginFields {
    pub(crate) fn new(at_home: Option<Ctx>) -> Self {
        Self {
            frame: expect_context::<Frame>(),
            at_home,
            email: RwSignal::new(String::new()),
            pw: RwSignal::new(String::new()),
            code: RwSignal::new(String::new()),
            code_step: RwSignal::new(false),
            err: RwSignal::new(None),
            wait: RwSignal::new(0),
            waited: RwSignal::new(false),
            busy: RwSignal::new(false),
            shown: RwSignal::new(false),
            caps: RwSignal::new(false),
            wait_gen: StoredValue::new(0),
        }
    }

    /// The error about the field (read out at once), if any.
    pub(crate) fn error(self) -> String {
        self.err.with(|e| {
            e.filter(|e| !matches!(e, LoginRefusal::Wait(_)))
                .map_or_default(|e| e.line(self.at_home.is_some()))
        })
    }

    /// The wait's counting line, or "You can try again now." once it's over.
    pub(crate) fn wait_text(self) -> String {
        match self.wait.get() {
            0 if self.waited.get() => w().login.you_can_try_again_now.into(),
            0 => String::new(),
            s => wait_line(s),
        }
    }

    /// The email field is what's wrong.
    pub(crate) fn email_invalid(self) -> &'static str {
        if self.err.with(|e| *e == Some(LoginRefusal::EmailNeeded)) {
            "true"
        } else {
            "false"
        }
    }

    pub(crate) fn invalid(self, code: bool) -> &'static str {
        let bad = self.err.with(|e| match e {
            Some(LoginRefusal::Empty) => !code,
            Some(LoginRefusal::BadCode) => code,
            Some(LoginRefusal::Wrong { code: c, .. }) => *c == code,
            _ => false,
        });
        if bad { "true" } else { "false" }
    }

    /// Busy, or waiting out the limit.
    pub(crate) fn held(self) -> bool {
        self.busy.get() || self.wait.get() != 0
    }
}
