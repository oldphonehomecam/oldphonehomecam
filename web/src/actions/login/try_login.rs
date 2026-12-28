//! One try to log in.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::connection::owner_login::lan_login_key;
use crate::actions::homes::ctx::Ctx;
use crate::adapters::server_request::request;
use crate::adapters::storage;
use crate::models::login_refusal::LoginRefusal;
use crate::services::account_answers::must_change;
use crate::services::login_refusals::{cloud_refusal, email_of};
use leptos::prelude::*;
use protocol::Action;

/// One try: the server's `/api/login` from outside, or the home computer's login on its own page.
/// Ok: in; true when the temporary password was used and the person must choose their own.
pub(crate) async fn try_login(
    at_home: Option<Ctx>,
    email: &str,
    password: &str,
    code: String,
) -> Result<bool, LoginRefusal> {
    if let Some(ctx) = at_home {
        let c = ctx.client.get_untracked().ok_or(LoginRefusal::Unreachable)?;
        let token = c
            .act_for(Action::Login {
                password: password.into(),
            })
            .await
            .map_err(|e| {
                leptos::logging::log!("owner login: {e}");
                LoginRefusal::of(&e)
            })?;
        if let Some(t) = token.as_str() {
            storage::local_set(&lan_login_key(&c), t);
        }
        return Ok(false);
    }
    let body = serde_json::json!({ "email": email_of(email), "password": password, "code": code });
    let me = request("POST", "/api/login", Some(body))
        .await
        .map_err(|e| cloud_refusal(&e, false))?;
    Ok(serde_json::from_str(&me).is_ok_and(|me| must_change(&me)))
}
