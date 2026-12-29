//! Home owner security routes: optional 6-digit authenticator code (TOTP) and password change.

use std::sync::Arc;

use axum::extract::State;
use axum::http::{header, HeaderMap};
use axum::Json;
use protocol::{password_fits, Reason};
use serde::{Deserialize, Serialize};
use shared::clock::unix;
use shared::{password, second_factor, token, Refusal};

use crate::actions::page::login::valid_owner_token;
use crate::actions::state::this_computer::ThisComputer;

fn require_owner(a: &ThisComputer, headers: &HeaderMap) -> Result<(), Refusal> {
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(Reason::LoginNeeded)?;
    if !valid_owner_token(a, bearer) {
        return Err(Reason::LoginNeeded.into());
    }
    Ok(())
}

#[derive(Serialize)]
pub(crate) struct TotpStartResp {
    pub(crate) secret: String,
    pub(crate) uri: String,
}

#[derive(Deserialize)]
pub(crate) struct TotpEnableReq {
    pub(crate) code: String,
}

#[derive(Deserialize)]
pub(crate) struct SetPasswordReq {
    pub(crate) new: String,
}

/// `POST /api/owner/totp/start`: creates a pending base32 TOTP secret for this home computer.
pub(crate) async fn totp_start(
    State(a): State<Arc<ThisComputer>>,
    headers: HeaderMap,
) -> Result<Json<TotpStartResp>, Refusal> {
    require_owner(&a, &headers)?;
    let secret = second_factor::base32(&token::random::<20>());
    *a.cloud.pending_totp.lock().expect("totp") = Some(secret.clone());
    let name = a.home_name();
    let uri = format!("otpauth://totp/OldPhoneHomeCam:{name}?secret={secret}&issuer=OldPhoneHomeCam");
    Ok(Json(TotpStartResp { secret, uri }))
}

/// `POST /api/owner/totp/enable {code}`: verifies one 6-digit code and enables home TOTP.
pub(crate) async fn totp_enable(
    State(a): State<Arc<ThisComputer>>,
    headers: HeaderMap,
    Json(req): Json<TotpEnableReq>,
) -> Result<&'static str, Refusal> {
    require_owner(&a, &headers)?;
    let secret = a
        .cloud
        .pending_totp
        .lock()
        .expect("totp")
        .clone()
        .ok_or(Reason::BadRequest)?;
    if !second_factor::verify_totp(&secret, &req.code, unix()) {
        return Err(Reason::WrongCode { left: 1 }.into());
    }
    a.store()
        .settings()
        .set("owner_totp", &secret)
        .map_err(Reason::failed)?;
    *a.cloud.pending_totp.lock().expect("totp") = None;
    Ok("ok")
}

/// `DELETE /api/owner/totp`: disables home TOTP.
pub(crate) async fn totp_disable(
    State(a): State<Arc<ThisComputer>>,
    headers: HeaderMap,
) -> Result<&'static str, Refusal> {
    require_owner(&a, &headers)?;
    a.store().settings().delete("owner_totp").map_err(Reason::failed)?;
    *a.cloud.pending_totp.lock().expect("totp") = None;
    Ok("ok")
}

/// `POST /api/owner/password {new}`: sets a new home password while logged in as owner (including
/// after "Log in with your account").
pub(crate) async fn set_home_password(
    State(a): State<Arc<ThisComputer>>,
    headers: HeaderMap,
    Json(req): Json<SetPasswordReq>,
) -> Result<&'static str, Refusal> {
    require_owner(&a, &headers)?;
    if !password_fits(&req.new) {
        return Err(Reason::PasswordLength.into());
    }
    let hash = password::hash_password(&req.new);
    a.store().settings().set("owner", &hash).map_err(Reason::failed)?;
    Ok("ok")
}
