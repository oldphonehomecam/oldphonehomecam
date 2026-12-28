//! The routes of the home computer's own page.

use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::State;
use axum::routing::{get, post};
use axum::Router;

use crate::actions::home::this_computer::ThisComputer;
use crate::actions::page::elsewhere::elsewhere;
use crate::actions::page::set_up::setup;
use crate::actions::page::status::{me, status};
use crate::actions::page::view::view;

/// The web app as the home computer serves it, and `/ws/view` bridged into a connection (viewers, and
/// cameras when served over HTTPS).
pub(crate) fn app(computer: Arc<ThisComputer>, web: Option<PathBuf>) -> Router {
    let mut app = Router::new()
        .route("/ws/view", get(view))
        .route("/files", get(crate::actions::page::files::files))
        .route("/files/", get(crate::actions::page::files::files))
        .route("/files/{*path}", get(crate::actions::page::files::files))
        // no_owner: no owner password yet (set on the home computer), so any camera here joins
        .route("/ws/computer", get(crate::actions::computers::answer::answer))
        // where the home's cameras may send, the computer in charge first
        .route("/api/computers", get(|State(a): State<Arc<ThisComputer>>| async move { axum::Json(serde_json::json!({ "in_charge": a.in_charge(), "urls": a.all_urls() })) }))
        .route("/api/me", get(me))
        .route("/api/setup", post(setup))
        .route("/api/status", get(|State(a): State<Arc<ThisComputer>>| async move { axum::Json(status(&a)) }))
        .route(
            "/api/discover",
            post(|State(a): State<Arc<ThisComputer>>| async move {
                axum::Json(serde_json::json!([{ "id": a.home_id, "name": a.home_name(), "secure": a.secure_url(), "secure_ip": a.serves.1.map(|s| a.url("https", s)) }]))
            }),
        );
    if let Some(dir) = web.filter(|d| d.is_dir()) {
        app = app.fallback_service(shared::web_app::web_app(&dir));
    } else {
        #[cfg(feature = "embed-web")]
        {
            app = app.fallback(crate::adapters::http::embedded_web::serve::serve);
        }
    }
    app.layer(axum::middleware::from_fn_with_state(computer.clone(), elsewhere))
        .with_state(computer)
}
