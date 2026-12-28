//! The home in a few numbers, and who asks.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{ConnectInfo, State};
use axum::http::HeaderMap;

use crate::actions::home::this_computer::ThisComputer;
use crate::actions::page::set_up::may_set_up;

/// The home in a few numbers, for the sign on the home computer's bar (`homecamd tray`).
pub(crate) fn status(a: &ThisComputer) -> serde_json::Value {
    let s = a.home_info();
    let joining = a.joining().map(|j| match j {
        Ok(code) => serde_json::json!({ "code": code }),
        Err(why) => serde_json::json!({ "why": why }),
    });
    let live = s.cameras.iter().filter(|c| !c.pending && !c.settings.retired);
    serde_json::json!({
        "name": s.name,
        "cameras": live.clone().count(),
        "online": live.filter(|c| c.online).count(),
        "waiting": s.cameras.iter().filter(|c| c.pending).count(),
        "in_charge": a.in_charge(),
        "joining": joining,
    })
}

/// Who asks: `setup` says that this browser is on the home computer itself, and the home has no owner
/// yet, so it may make one.
pub(crate) async fn me(
    State(a): State<Arc<ThisComputer>>,
    ConnectInfo(caller): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> axum::Json<serde_json::Value> {
    let setup = may_set_up(&a, caller, &headers);
    axum::Json(serde_json::json!({ "owner": false, "lan": true, "no_owner": a.get("owner").is_none(), "setup": setup }))
}
