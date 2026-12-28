//! A new home's name and owner password, from a browser on the home computer itself.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{ConnectInfo, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use shared::password;

use crate::actions::home::this_computer::ThisComputer;
use crate::actions::page::login::new_login;
use crate::adapters::http::browser::browser;

/// Only at the home computer, only once: a browser there, on its own address. The address in `Host`
/// keeps out a web page that gave its own name this computer's address.
pub(crate) fn may_set_up(a: &ThisComputer, caller: SocketAddr, headers: &HeaderMap) -> bool {
    let host = headers.get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
    let here = matches!(
        host.rsplit_once(':').map_or(host, |(h, _)| h),
        "localhost" | "127.0.0.1"
    );
    here && browser(a.public.is_some(), caller, headers).ip().is_loopback()
        && a.get("owner").is_none()
        && !a.has_cloud()
}

#[derive(serde::Deserialize)]
pub(crate) struct Setup {
    pub(crate) name: String,
    pub(crate) password: String,
}

/// The home's name and owner password, the first time. (Asked as JSON, which another home's page can't
/// send here.) Answers with the owner's login.
pub(crate) async fn setup(
    State(a): State<Arc<ThisComputer>>,
    ConnectInfo(caller): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    axum::Json(s): axum::Json<Setup>,
) -> Response {
    let no = |code: StatusCode, why: &str| (code, why.to_string()).into_response();
    if !may_set_up(&a, caller, &headers) {
        return no(StatusCode::FORBIDDEN, "this is done once, on the home computer itself");
    }
    let name = s.name.trim();
    if name.is_empty() || name.chars().count() > 60 {
        return no(StatusCode::BAD_REQUEST, "give the home a name of 1 to 60 characters");
    }
    if s.password.chars().count() < 10 {
        return no(StatusCode::BAD_REQUEST, "use at least 10 characters for the password");
    }
    a.set_owner(&password::hash_password(&s.password));
    let _ = a.store.lock().expect("store lock").set("home_name", name);
    a.renamed.notify_one();
    axum::Json(serde_json::json!({ "login": new_login(&a), "urls": a.lan_urls() })).into_response()
}
