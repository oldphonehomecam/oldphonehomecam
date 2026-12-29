//! The routes of the home computer's own page.

use std::path::PathBuf;
use std::sync::Arc;

use axum::routing::{delete, get, post};
use axum::Router;

use crate::actions::page::account_login::{finish_account_login, start_account_login};
use crate::actions::page::elsewhere::elsewhere;
use crate::actions::page::owner_security::{set_home_password, totp_disable, totp_enable, totp_start};
use crate::actions::page::set_up::setup;
use crate::actions::page::status::{computers, discover, me, status};
use crate::actions::page::view::view;
use crate::actions::state::this_computer::ThisComputer;

/// The web app as the home computer serves it, and `/ws/view` bridged into a connection (viewers, and
/// cameras when served over HTTPS).
pub(crate) fn app(computer: Arc<ThisComputer>, web: Option<PathBuf>) -> Router {
    let mut app = Router::new()
        .route("/ws/view", get(view))
        .route("/files", get(crate::actions::page::files::files))
        .route("/files/", get(crate::actions::page::files::files))
        .route("/files/{*path}", get(crate::actions::page::files::files))
        .route("/ws/computer", get(crate::actions::computers::answer::answer))
        .route("/api/computers", get(computers))
        .route("/api/me", get(me))
        .route("/api/setup", post(setup))
        .route("/api/owner/account/start", post(start_account_login))
        .route("/api/owner/account/finish", post(finish_account_login))
        .route("/api/owner/totp/start", post(totp_start))
        .route("/api/owner/totp/enable", post(totp_enable))
        .route("/api/owner/totp", delete(totp_disable))
        .route("/api/owner/password", post(set_home_password))
        .route("/api/status", get(status))
        .route("/api/discover", post(discover));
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
