//! Pairing link redemption on `/camera`: when opened from a pairing QR code (`#pair=<token>`),
//! redeem the single-use token with this browser's P-256 camera key so the device can start
//! recording without signing in to the owner's account.

use crate::actions::wording::reasons::reason_sentence;
use crate::adapters::address::{hash, param, path, replace_url, uri_part};
use crate::adapters::device_key::device_key;
use crate::adapters::{http, storage};
use leptos::prelude::*;
use leptos::task::spawn_local;
use protocol::answers::{Found, Paired};
use serde_json::json;

/// Remembers the home id this browser's key was paired with, so a reload before starting doesn't ask for a login.
pub(crate) const PAIRED_HOME: &str = "hc_paired_home";

#[derive(Clone, Copy)]
pub(crate) struct PairLink {
    pub(crate) paired: RwSignal<Option<Found>>,
    pub(crate) pairing: RwSignal<bool>,
    pub(crate) err: RwSignal<Option<String>>,
}

/// If the address holds `#pair=<token>`, strip it at once and redeem it for this browser's key.
pub(crate) fn redeem_pair_link() -> PairLink {
    let paired = RwSignal::new(None);
    let pairing = RwSignal::new(false);
    let err = RwSignal::new(None);
    let Some(token) = take_pair_token() else {
        return PairLink { paired, pairing, err };
    };
    let clean = match param("home_id") {
        Some(id) => format!("{}?home_id={}", path(), uri_part(&id)),
        None => path(),
    };
    replace_url(&clean);
    pairing.set(true);
    spawn_local(async move {
        let key = match device_key().await {
            Ok(k) => k,
            Err(e) => {
                err.set(Some(reason_sentence(&e)));
                pairing.set(false);
                return;
            }
        };
        let body = json!({ "token": token, "camera": key.id });
        match http::read::<Paired>("POST", "/api/pair", Some(body)).await {
            Ok(p) => {
                storage::local_set(&format!("hc_home:{}", p.home_id), &p.home_name);
                storage::local_set(PAIRED_HOME, &p.home_id);
                replace_url(&format!("/camera?home_id={}", uri_part(&p.home_id)));
                paired.set(Some(Found {
                    id: p.home_id,
                    name: p.home_name,
                    secure: None,
                    secure_ip: None,
                    here: false,
                }));
            }
            Err(e) => err.set(Some(reason_sentence(&e))),
        }
        pairing.set(false);
    });
    PairLink { paired, pairing, err }
}

fn take_pair_token() -> Option<String> {
    let h = hash();
    for part in h.trim_start_matches('#').split('&') {
        if let Some(("pair" | "t", v)) = part.split_once('=')
            && !v.trim().is_empty()
        {
            return Some(v.trim().to_string());
        }
    }
    None
}
