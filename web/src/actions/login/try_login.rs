//! One try to log in.

use crate::actions::connection::owner_login::lan_login_key;
use crate::actions::state::ctx::Ctx;
use crate::adapters::http;
use crate::adapters::storage;
use crate::models::login_refusal::LoginRefusal;
use crate::services::login_refusals::email_of;
use leptos::prelude::*;
use protocol::Action;
use protocol::answers::Me;

/// One try: the server's `/api/login` from outside, or the home computer's login on its own page.
/// Ok: `Some(email)` when the temporary password was used and the person must choose their own.
pub(crate) async fn try_login(
    at_home: Option<Ctx>,
    email: &str,
    password: &str,
    code: String,
) -> Result<Option<String>, LoginRefusal> {
    if let Some(ctx) = at_home {
        let c = ctx.client.get_untracked().ok_or(LoginRefusal::Unreachable)?;
        let token = c
            .act_for(Action::Login {
                password: password.into(),
                code,
            })
            .await
            .map_err(|e| {
                leptos::logging::log!("owner login: {e:?}");
                LoginRefusal::from(&e)
            })?;
        if let Some(t) = token.as_str() {
            storage::local_set(&lan_login_key(&c), t);
        }
        return Ok(None);
    }
    let clean = email_of(email);
    let body = serde_json::json!({ "email": clean, "password": password, "code": code });
    let me: Me = http::read("POST", "/api/login", Some(body))
        .await
        .map_err(|e| LoginRefusal::from(&e))?;
    if me.must_change_password() {
        let who = me.account().map_or(clean, |a| a.email.clone());
        Ok(Some(who))
    } else {
        Ok(None)
    }
}
