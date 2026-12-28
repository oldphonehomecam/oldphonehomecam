//! The home's video files as they are on disk (`/files/`): a read-only listing of the home's
//! folder (`<store>/<home_id>/`: cameras, then days, then pieces), each file opened or downloaded
//! as it is. For anyone on the home network, as watching is. Never the store's root: it holds
//! the home computer's keys and the home name's secret.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use tower::ServiceExt;

use crate::actions::home::this_computer::ThisComputer;
use crate::adapters::files::folder_page::listing;
use crate::adapters::files::video_folder::{inside, parts};
use crate::adapters::network::same_network;

/// `/files` and `/files/<path>`.
pub(crate) async fn files(
    State(computer): State<Arc<ThisComputer>>,
    ConnectInfo(caller): ConnectInfo<SocketAddr>,
    req: Request,
) -> Response {
    if !(caller.ip().is_loopback() || same_network(computer.lan_ip(), caller.ip())) {
        return (StatusCode::FORBIDDEN, "The video files open only on the home network.").into_response();
    }
    let path = req.uri().path().to_string();
    let Some(rel) = path.strip_prefix("/files") else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if rel.is_empty() {
        return Redirect::permanent("/files/").into_response();
    }
    let Some(parts) = parts(rel) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let base = computer
        .store
        .lock()
        .expect("store lock")
        .root()
        .join(&computer.home_id);
    let Some(full) = inside(&base, &parts) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if full.is_dir() {
        if !rel.ends_with('/') {
            return Redirect::permanent(&format!("{path}/")).into_response();
        }
        let names = camera_names(&computer);
        return match listing(&full, &parts, &names) {
            Ok(html) => (
                [
                    (header::CONTENT_TYPE, "text/html; charset=utf-8"),
                    (header::CACHE_CONTROL, "no-cache"),
                ],
                html,
            )
                .into_response(),
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
        };
    }
    // its error type is Infallible
    let Ok(r) = tower_http::services::ServeFile::new(&full).oneshot(req).await;
    r.into_response()
}

pub(crate) fn camera_names(computer: &ThisComputer) -> Vec<(String, String)> {
    computer
        .home_info()
        .cameras
        .into_iter()
        .map(|c| (c.id, c.name))
        .collect()
}
