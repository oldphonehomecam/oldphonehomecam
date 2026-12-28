//! Sends a new home's name and password.

use crate::actions::wording::reasons::reason;
use crate::adapters::me::forget_me;
use crate::adapters::page::focus_soon;
use crate::adapters::{http, storage};
use crate::locales::{fill, w};
use crate::pages::start::set_up::{NewHome, SetUpDone};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::MIN_PASSWORD;

impl NewHome {
    pub(crate) fn new(home_id: String) -> Self {
        let (name, password, again) = (
            RwSignal::new(w().setup.home.to_string()),
            RwSignal::new(String::new()),
            RwSignal::new(String::new()),
        );
        let (shown, busy) = (RwSignal::new(false), RwSignal::new(false));
        Self {
            name,
            password,
            again,
            shown,
            busy,
            error: RwSignal::new(None),
            done: RwSignal::new(None),
            home_id: StoredValue::new(home_id),
        }
    }

    /// The first field that is wrong, and why.
    pub(crate) fn wrong(self, n: &str) -> Option<(&'static str, &'static str)> {
        if n.is_empty() {
            Some(("home-name", w().setup.give_your_home_a_name))
        } else if self.password.with_untracked(|p| p.chars().count()) < MIN_PASSWORD {
            Some(("home-pw", w().setup.use_at_least_10_characters))
        } else if self.password.get_untracked() != self.again.get_untracked() {
            Some(("home-pw2", w().setup.the_two_passwords_differ))
        } else {
            None
        }
    }

    pub(crate) fn submit(self) {
        let Self {
            busy,
            error,
            done,
            home_id,
            ..
        } = self;
        if busy.get_untracked() {
            return;
        }
        let n = self.name.with_untracked(|n| n.trim().to_string());
        if let Some((id, why)) = self.wrong(&n) {
            error.set(Some((id, why.into())));
            return focus_soon(format!("#{id}"));
        }
        error.set(None);
        busy.set(true);
        let body = serde_json::json!({ "name": n, "password": self.password.get_untracked() });
        spawn_local(async move {
            let r = http::ask("POST", "/api/setup", Some(body)).await;
            busy.set(false);
            match r.and_then(|t| Ok(serde_json::from_str::<serde_json::Value>(&t)?)) {
                Ok(v) => {
                    storage::local_set(
                        &format!("hc_owner:{}", home_id.get_value()),
                        v["login"].as_str().unwrap_or_default(),
                    );
                    forget_me();
                    // the plain address is short enough to type on a phone
                    let urls = v["urls"].as_array().cloned().unwrap_or_default();
                    done.set(Some(SetUpDone {
                        address: urls
                            .iter()
                            .filter_map(|u| u.as_str())
                            .find(|u| u.starts_with("http://"))
                            .map(String::from),
                    }));
                    focus_soon("#page-title");
                }
                Err(e) => {
                    error.set(Some((
                        "home-go",
                        fill(w().setup.that_didnt_work_try_again, &[("e", &reason(&e))]),
                    )));
                    focus_soon("#home-go");
                }
            }
        });
    }
}
