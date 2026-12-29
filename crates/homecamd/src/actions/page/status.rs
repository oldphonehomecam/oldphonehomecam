//! What this computer says of itself and its home.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{ConnectInfo, State};
use axum::http::HeaderMap;
use axum::Json;
use protocol::answers::{Computers, Found, HomeStatus, Joining, Me};

use crate::actions::page::set_up::may_set_up;
use crate::actions::state::this_computer::ThisComputer;

/// The home in a few numbers, for the sign on the home computer's bar (`homecamd tray`).
pub(crate) async fn status(State(a): State<Arc<ThisComputer>>) -> Json<HomeStatus> {
    let home = a.home_info();
    let live = home.cameras.iter().filter(|c| !c.pending && !c.settings.retired);
    Json(HomeStatus {
        cameras: live.clone().count(),
        online: live.filter(|c| c.online).count(),
        waiting: home.cameras.iter().filter(|c| c.pending).count(),
        in_charge: a.in_charge(),
        joining: a.joining().map(|j| j.map_or_else(Joining::Why, Joining::Code)),
        name: home.name,
    })
}

/// Where the home's cameras may send.
pub(crate) async fn computers(State(a): State<Arc<ThisComputer>>) -> Json<Computers> {
    Json(Computers {
        in_charge: a.in_charge(),
        urls: a.all_urls(),
    })
}

/// The one home this page can open.
pub(crate) async fn discover(State(a): State<Arc<ThisComputer>>) -> Json<[Found; 1]> {
    Json([Found {
        id: a.home_id.clone(),
        name: a.home_name(),
        secure: a.secure_url(),
        secure_ip: a.reach.serves.1.map(|s| a.url("https", s)),
        here: true,
    }])
}

pub(crate) async fn me(
    State(a): State<Arc<ThisComputer>>,
    ConnectInfo(caller): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Json<Me> {
    Json(Me::AtHome {
        no_owner: a.get("owner").is_none(),
        setup: may_set_up(&a, caller, &headers),
        cloud_login: a.cloud.can_account_login(),
        has_totp: a.get("owner_totp").is_some(),
    })
}
