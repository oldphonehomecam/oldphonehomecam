//! Submitting a link code and handling errors and rate-limit waits (`/link`).

use crate::actions::frame::Frame;
use crate::actions::wording::{login_errors::wait_line, reasons::reason_sentence};
use crate::adapters::page::focus_soon;
use crate::adapters::{android, clock, http};
use crate::locales::{fill, w};
use crate::models::failure::Failure;
use crate::services::code_format::{format_link_code, link_code_len};
use leptos::{prelude::*, task::spawn_local};
use protocol::Reason;
use serde::Deserialize;

#[derive(Deserialize)]
struct Linked {
    home_name: String,
}

#[derive(Clone, Copy)]
pub(crate) struct LinkState {
    pub(crate) code: RwSignal<String>,
    pub(crate) busy: RwSignal<bool>,
    pub(crate) err: RwSignal<Option<String>>,
    pub(crate) plan_web: RwSignal<bool>,
    pub(crate) wait: RwSignal<u64>,
    wait_gen: StoredValue<u32>,
}

impl LinkState {
    pub(crate) fn new(code: RwSignal<String>) -> Self {
        Self {
            code,
            busy: RwSignal::new(false),
            err: RwSignal::new(None),
            plan_web: RwSignal::new(false),
            wait: RwSignal::new(0),
            wait_gen: StoredValue::new(0),
        }
    }

    fn start_wait(self, s: u64) {
        let mut left = s.max(1);
        self.wait_gen.update_value(|g| *g = g.wrapping_add(1));
        let mine = self.wait_gen.get_value();
        let _ = (self.wait.try_set(left), self.err.try_set(Some(wait_line(left))));
        spawn_local(async move {
            while left > 0 {
                clock::sleep(1000).await;
                if self.wait_gen.try_get_value() != Some(mine) {
                    return;
                }
                left -= 1;
                let _ = (
                    self.wait.try_set(left),
                    self.err.try_set((left > 0).then(|| wait_line(left))),
                );
            }
            focus_soon("#link-code");
        });
    }

    fn fail(self, e: &Failure) {
        let msg = match e {
            Failure::Refused(Reason::Wait { seconds }) => return self.start_wait(*seconds),
            Failure::Refused(Reason::LinkExpired) => w().link.code_expired.into(),
            Failure::Refused(Reason::PlanNeeded) if !android::in_app() => {
                let _ = self.plan_web.try_set(true);
                w().link.plan_limit_web.into()
            }
            Failure::Refused(Reason::PlanNeeded) => w().link.plan_limit.into(),
            _ => format!("⚠ {}", reason_sentence(e)),
        };
        let _ = self.err.try_set(Some(msg));
        focus_soon("#link-code");
    }

    pub(crate) fn submit(self, frame: Frame, on_linked: Callback<String>) {
        if self.busy.get_untracked() || self.wait.get_untracked() > 0 {
            return;
        }
        let raw = format_link_code(&self.code.get_untracked());
        self.code.set(raw.clone());
        let len = link_code_len(&raw);
        if len < 8 {
            let msg = if len == 0 {
                w().link.enter_code
            } else {
                w().link.code_too_short
            };
            self.err.set(Some(msg.into()));
            return focus_soon("#link-code");
        }
        self.err.set(None);
        self.plan_web.set(false);
        self.busy.set(true);
        spawn_local(async move {
            let body = serde_json::json!({ "code": raw });
            match http::read::<Linked>("POST", "/api/link/approve", Some(body)).await {
                Ok(r) => {
                    frame.say(fill(w().link.linked_title, &[("home", &r.home_name)]), false);
                    on_linked.run(r.home_name);
                }
                Err(e) => self.fail(&e),
            }
            let _ = self.busy.try_set(false);
        });
    }
}
