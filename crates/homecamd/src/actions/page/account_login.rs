//! "Log in with your account" on a linked home computer (`docs/SIGN-IN.md` step 3).

use std::fmt::Write as _;
use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use protocol::Reason;
use serde::{Deserialize, Serialize};
use shared::clock::unix;
use shared::signing::verify_statement;
use shared::{token, Refusal};

use crate::actions::page::login::new_login;
use crate::actions::state::this_computer::ThisComputer;

const NONCE_TTL_SECS: u64 = 300;
const MAX_NONCES: usize = 64;

#[derive(Deserialize)]
pub(crate) struct StartAccountLoginReq {
    pub(crate) return_url: String,
}

#[derive(Serialize)]
pub(crate) struct StartAccountLoginResp {
    pub(crate) authorize_url: String,
}

#[derive(Deserialize)]
pub(crate) struct FinishAccountLoginReq {
    pub(crate) payload: String,
    pub(crate) signature: String,
}

#[derive(Serialize)]
pub(crate) struct FinishAccountLoginResp {
    pub(crate) token: String,
}

fn enc(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

/// `POST /api/owner/account/start {return_url}`: creates a one-time nonce and returns the cloud
/// `/authorize` URL.
pub(crate) async fn start_account_login(
    State(a): State<Arc<ThisComputer>>,
    Json(req): Json<StartAccountLoginReq>,
) -> Result<Json<StartAccountLoginResp>, Refusal> {
    if !a.cloud.can_account_login() {
        return Err(Reason::PlanNeeded.into());
    }
    let cloud = a.cloud.cloud_url().ok_or(Reason::PlanNeeded)?;
    let ret = req.return_url.trim();
    if !(ret.starts_with("http://") || ret.starts_with("https://")) {
        return Err(Reason::BadRequest.into());
    }
    let nonce = domain::hex(&token::random::<16>());
    let now = unix();
    {
        let mut nonces = a.cloud.auth_nonces.lock().expect("nonces");
        nonces.retain(|_, exp| *exp > now);
        if nonces.len() >= MAX_NONCES {
            nonces.clear();
        }
        nonces.insert(nonce.clone(), now + NONCE_TTL_SECS);
    }
    let authorize_url = format!(
        "{}/authorize?home={}&nonce={nonce}&return={}",
        cloud.trim_end_matches('/'),
        enc(&a.home_id),
        enc(ret)
    );
    Ok(Json(StartAccountLoginResp { authorize_url }))
}

/// `POST /api/owner/account/finish {payload, signature}`: verifies the cloud's Ed25519 signed
/// statement against `CLOUD_SIGNING_KEY` and a one-time nonce, then issues a 30-day home login.
pub(crate) async fn finish_account_login(
    State(a): State<Arc<ThisComputer>>,
    Json(req): Json<FinishAccountLoginReq>,
) -> Result<Json<FinishAccountLoginResp>, Refusal> {
    let pubkey = a.cloud.signing_key.as_deref().ok_or(Reason::PlanNeeded)?;
    let now = unix();
    let nonces: Vec<String> = {
        let mut map = a.cloud.auth_nonces.lock().expect("nonces");
        map.retain(|_, exp| *exp > now);
        map.keys().cloned().collect()
    };
    let matched = nonces
        .into_iter()
        .find(|n| verify_statement(pubkey, &req.payload, &req.signature, &a.home_id, n, now).is_some())
        .ok_or(Reason::LinkExpired)?;
    let removed = a.cloud.auth_nonces.lock().expect("nonces").remove(&matched).is_some();
    if !removed {
        return Err(Reason::LinkExpired.into());
    }
    Ok(Json(FinishAccountLoginResp { token: new_login(&a) }))
}
