//! While another computer is in charge of the home, its pages are there.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{header, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};

use crate::actions::home::this_computer::ThisComputer;
use crate::adapters::http::waiting_page::WAIT;

/// While another computer is in charge of the home, this one's pages are there: browsers are sent
/// on, and cameras are turned away, so that they try the next address they know.
pub(crate) async fn elsewhere(State(computer): State<Arc<ThisComputer>>, r: Request, next: Next) -> Response {
    let path = r.uri().path();
    if computer.in_charge()
        || matches!(
            path,
            "/ws/computer" | "/api/computers" | "/api/status" | "/api/discover"
        )
    {
        return next.run(r).await;
    }
    let port = r
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.rsplit_once(':'))
        .and_then(|(_, p)| p.parse::<u16>().ok());
    let https = computer.serves.1.is_some_and(|a| Some(a.port()) == port);
    let Some(there) = computer.boss_url(https) else {
        // the one in charge just went, and this one takes over; or this one just started
        let text = if path.starts_with("/api/") || path.starts_with("/ws/") {
            "no computer of the home is in charge yet"
        } else {
            WAIT
        };
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            [
                (header::CONTENT_TYPE, "text/html; charset=utf-8"),
                (header::REFRESH, "3"),
            ],
            text,
        )
            .into_response();
    };
    if path == "/api/me" {
        // a page that is open already goes there by itself
        return (
            StatusCode::MISDIRECTED_REQUEST,
            axum::Json(serde_json::json!({ "moved": there })),
        )
            .into_response();
    }
    if path.starts_with("/api/") || path.starts_with("/ws/") {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "another computer of the home is in charge",
        )
            .into_response();
    }
    let rest = r.uri().path_and_query().map_or("/", |p| p.as_str());
    Redirect::temporary(&format!("{there}{rest}")).into_response()
}
