//! Checkout submission and `/api/me` preload helpers for `/signup`.

use crate::actions::wording::reasons::reason_sentence;
use crate::adapters::address::go;
use crate::adapters::me::me;
use crate::adapters::{http, storage};
use crate::locales::{lang, w};
use crate::models::failure::Failure;
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::Reason;
use serde::Deserialize;

#[derive(Deserialize)]
struct Checkout {
    url: String,
}

pub(crate) fn load_signup_me(cloud: RwSignal<Option<bool>>, email: RwSignal<String>, logged: RwSignal<Option<String>>) {
    spawn_local(async move {
        let ok = match me().await {
            Ok(m) if m.at_home() => false,
            Ok(m) => {
                if let Some(a) = m.account() {
                    let _ = (email.try_set(a.email.clone()), logged.try_set(Some(a.email.clone())));
                }
                true
            }
            Err(_) => true,
        };
        cloud.try_set(Some(ok));
    });
}

pub(crate) fn start_checkout(
    addr: String,
    interval: &'static str,
    mode: &'static str,
    busy: RwSignal<bool>,
    err: RwSignal<Option<String>>,
    on_wait: impl Fn(u64) + Copy + 'static,
) {
    let l = lang().code();
    spawn_local(async move {
        let body = serde_json::json!({ "email": addr, "interval": interval, "mode": mode, "lang": l });
        match http::read::<Checkout>("POST", "/api/billing/checkout", Some(body)).await {
            Ok(c) => {
                storage::tab_set("hc_checkout_email", &addr);
                go(&c.url);
            }
            Err(Failure::Refused(Reason::Wait { seconds })) => {
                on_wait(seconds.max(1));
                let _ = busy.try_set(false);
            }
            Err(Failure::Refused(Reason::Failed { .. })) => {
                let _ = err.try_set(Some(w().billing.checkout_failed.into()));
                let _ = busy.try_set(false);
            }
            Err(e) => {
                let _ = err.try_set(Some(reason_sentence(&e)));
                let _ = busy.try_set(false);
            }
        }
    });
}
