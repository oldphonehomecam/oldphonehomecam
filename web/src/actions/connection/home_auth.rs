//! Finishes "Log in with your account" when the cloud redirects back to the home page with
//! `#home_auth=<payload>.<signature>`.

use crate::actions::connection::owner_login::lan_login_key;
use crate::adapters::address::{hash, path, replace_url};
use crate::adapters::store::client::Client;
use crate::adapters::{http, storage};
use serde::Deserialize;

#[derive(Deserialize)]
struct Finished {
    token: String,
}

/// If the home page hash holds `#home_auth=<payload>.<signature>`, strip it at once, verify it on
/// the home computer, and save the resulting 30-day owner login token.
pub(crate) async fn finish_home_auth(client: &Client) {
    let h = hash();
    let Some(raw) = h.trim_start_matches('#').strip_prefix("home_auth=") else {
        return;
    };
    let clean = path();
    replace_url(if clean.is_empty() { "/" } else { &clean });
    let Some((payload, signature)) = raw.split_once('.') else {
        storage::tab_set("hc_home_auth_err", "1");
        return;
    };
    let body = serde_json::json!({ "payload": payload, "signature": signature });
    match http::read::<Finished>("POST", "/api/owner/account/finish", Some(body)).await {
        Ok(done) => {
            storage::tab_remove("hc_home_auth_err");
            storage::local_set(&lan_login_key(client), &done.token);
        }
        Err(_) => storage::tab_set("hc_home_auth_err", "1"),
    }
}
