//! What the cloud says of each home beside its list of cameras (`GET /api/homes`).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A camera just added from another Wi-Fi than its home's: is it in another place?
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlaceAsk {
    pub camera: String,
    pub name: String,
    /// another home on that same Wi-Fi
    #[serde(default)]
    pub like: Option<String>,
}

/// Server-reported home topology metadata from `GET /api/homes`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub(crate) struct HomeMeta {
    pub id: String,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub has_computer: bool,
    #[serde(default)]
    pub computer_connected: bool,
    #[serde(default)]
    pub direct_cameras_online: usize,
    /// where its daily recap is emailed; none when the server sends none
    #[serde(default)]
    pub recap_email: Option<String>,
    #[serde(default)]
    pub recap_email_on: bool,
    #[serde(default)]
    pub place_asks: Vec<PlaceAsk>,
    /// the cameras that may be moved to another home
    #[serde(default)]
    pub movable: Vec<String>,
}

impl HomeMeta {
    pub(crate) fn is_cloud_only(&self) -> bool {
        self.mode == "cloud" && !self.has_computer
    }

    pub(crate) fn is_hybrid_partial_offline(&self) -> bool {
        !self.is_cloud_only() && !self.computer_connected && self.direct_cameras_online > 0
    }
}

/// `GET /api/homes`, by home.
pub(crate) fn home_metas(rows: serde_json::Value) -> HashMap<String, HomeMeta> {
    let rows: Vec<HomeMeta> = serde_json::from_value(rows).unwrap_or_default();
    rows.into_iter().map(|r| (r.id.clone(), r)).collect()
}
