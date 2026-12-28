//! How a home's computer, cloud and cameras are doing.

use crate::models::time::Ms;
use serde::{Deserialize, Serialize};

/// How a home is doing, as the home computer measures it (a server answers with the home computer's last report,
/// plus its own disk).
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct Health {
    /// when the home computer measured this, UTC ms
    pub at: Ms,
    /// the home computer is running (a server: linked to it now)
    pub computer_online: bool,
    /// when the home computer started, UTC ms
    pub computer_started: Ms,
    /// the home computer's store
    pub disk: Disk,
    /// the server's store (only in a server's answer)
    #[serde(default)]
    pub cloud_disk: Option<Disk>,
    /// the home computer's link to the server: up or down; none when it has no server
    #[serde(default)]
    pub cloud_linked: Option<bool>,
    /// pieces the home computer has not sent to the server yet
    pub unsent: u64,
    pub cameras: Vec<CameraHealth>,
    /// the home computer's own pages on the home network (`http://<lan ip>:port`, `https://…`): where
    /// browsers at home watch and record
    #[serde(default)]
    pub lan: Vec<String>,
    /// the home's computers, the main one first; none while it has one
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub computers: Vec<ComputerHealth>,
}

/// One of a home's computers.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct ComputerHealth {
    pub id: String,
    pub name: String,
    /// in charge whenever it's on
    pub main: bool,
    /// in charge now
    pub in_charge: bool,
    pub online: bool,
    /// asks to join: the owner compares this code with the one it shows
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// last heard of, UTC ms
    pub seen: Ms,
    /// recordings the one in charge still has to copy to it
    #[serde(default)]
    pub behind: u64,
    #[serde(default)]
    pub disk: Disk,
    /// its pages on the home network
    #[serde(default)]
    pub urls: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct Disk {
    pub total: u64,
    pub free: u64,
    /// free space the store keeps: below it, the oldest video goes
    pub floor: u64,
    /// the oldest video kept, UTC ms
    #[serde(default)]
    pub oldest_video: Option<Ms>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct CameraHealth {
    pub id: String,
    pub name: String,
    pub online: bool,
    pub pending: bool,
    /// the owner retired it ([`CameraSettings::retired`])
    #[serde(default)]
    pub retired: bool,
    /// last time it was connected, UTC ms
    pub seen: Ms,
    /// start of its newest recording, UTC ms
    #[serde(default)]
    pub last_recording: Option<Ms>,
    /// its newest picture between recordings, UTC ms
    #[serde(default)]
    pub last_still: Option<Ms>,
    /// the camera's battery and heat, as it last said (phones)
    #[serde(default)]
    pub power: Option<Power>,
}

/// A phone camera's battery and heat, sent when it changes. On battery or when hot it records
/// at lower quality (`saver`).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Power {
    /// percent, if the device tells
    #[serde(default)]
    pub battery: Option<u8>,
    #[serde(default)]
    pub charging: Option<bool>,
    /// the device says it is under heat or load pressure
    #[serde(default)]
    pub hot: bool,
    /// recording at lower quality to save battery or cool down
    #[serde(default)]
    pub saver: bool,
}

impl Power {
    /// Low and not charging.
    pub fn low(&self) -> bool {
        self.battery.is_some_and(|b| b < 20) && self.charging != Some(true)
    }
}
