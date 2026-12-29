//! What is answered about homes.

use serde::{Deserialize, Serialize};

/// Where a home's cameras send.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum HomeMode {
    /// to its own computer
    #[default]
    Linked,
    /// to the cloud: it has no computer
    Cloud,
}

impl HomeMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Linked => "linked",
            Self::Cloud => "cloud",
        }
    }
}

/// `POST /api/discover`: a home this browser may open.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Found {
    pub id: String,
    pub name: String,
    /// the home computer's HTTPS address, where a browser may use the camera: by the home's name (a
    /// real certificate) when it has one
    pub secure: Option<String>,
    /// the same by its address (self-signed: browsers warn once), for when the name doesn't resolve
    /// (a router that blocks public names pointing to home addresses)
    pub secure_ip: Option<String>,
    /// one of its devices is on this device's network now (the cloud says so)
    pub here: bool,
}

/// `GET /api/homes`: a home of the account, beside its list of cameras.
#[allow(clippy::struct_excessive_bools, reason = "each says one thing of the home")]
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct HomeRow {
    pub id: String,
    pub name: String,
    pub tz: String,
    pub mode: HomeMode,
    /// its computer's addresses on the home network
    pub lan: Vec<String>,
    /// it had a computer once
    pub has_computer: bool,
    pub computer_connected: bool,
    pub direct_cameras_online: usize,
    /// where its day recaps are emailed; none when this server sends none, or has no address
    pub recap_email: Option<String>,
    pub recap_email_on: bool,
    pub place_asks: Vec<PlaceAsk>,
    /// the cameras that may be moved to another home
    pub movable: Vec<String>,
    /// true when this account is an invited family viewer, not the home's owner
    #[serde(default)]
    pub family: bool,
}

impl HomeRow {
    pub const fn cloud_only(&self) -> bool {
        matches!(self.mode, HomeMode::Cloud) && !self.has_computer
    }

    /// Its computer is off, but cameras that send to the cloud are there.
    pub const fn without_its_computer(&self) -> bool {
        !self.cloud_only() && !self.computer_connected && self.direct_cameras_online > 0
    }
}

/// A camera just added from another Wi-Fi than its home's: is it in another place?
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct PlaceAsk {
    pub camera: String,
    pub name: String,
    /// another home of the owner's on that same network
    pub like: Option<String>,
}

/// `POST /api/homes`.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct CreatedHome {
    pub id: String,
    pub name: String,
    pub tz: String,
    pub mode: HomeMode,
    pub computer_token: String,
}

/// `POST /api/homes/{home_id}/token`: what a home computer connects with.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct ComputerToken {
    pub id: String,
    pub computer_token: String,
}

/// `POST /api/homes/{home_id}/cameras/{camera}/place`: the home the camera is in now.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Placed {
    pub id: String,
    pub name: String,
}

/// `POST /api/homes/{home_id}/pair`: the code an old phone reads to join a home.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct PairingCode {
    pub home_id: String,
    pub home_name: String,
    /// unix seconds
    pub expires_at: u64,
    pub uri: String,
    /// squares on a side
    pub qr_size: usize,
    /// "1" is dark
    pub qr_rows: Vec<String>,
}

/// `POST /api/pair`: the home a phone joined (Android reads it, `CloudServer.kt`).
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Paired {
    pub home_id: String,
    pub home_name: String,
    /// where it connects on this server
    pub ws_path: String,
    /// the home computer's addresses on the home network
    pub lan: Vec<String>,
}
