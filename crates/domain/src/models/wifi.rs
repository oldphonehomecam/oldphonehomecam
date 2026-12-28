//! Ready-made Wi-Fi cameras: what the home computer finds, and what went wrong.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Default)]
pub struct WifiLogin {
    pub login_name: String,
    pub password: String,
}

impl std::fmt::Debug for WifiLogin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "WifiLogin({}, …)", self.login_name)
    }
}

/// A camera that answered on the network.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct WifiFound {
    pub address: String,
    /// what it calls itself; empty: nothing
    pub name: String,
    /// the home has it
    pub added: bool,
}

/// Its pictures, or why there are none.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct WifiLook {
    pub views: Vec<WifiView>,
    pub trouble: Option<WifiTrouble>,
}

/// One picture a camera gives (a recorder gives one per camera on it).
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct WifiView {
    /// its video's address, without the login
    pub view: String,
    /// the address of the same pictures, small, when the camera gives them too
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub small: Option<String>,
    pub name: String,
    pub size: (u32, u32),
    /// what it sees now: a JPEG, base64
    pub picture: String,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct WifiCamera {
    pub camera: String,
    pub address: String,
    pub view: String,
    pub size: (u32, u32),
    pub login_name: String,
    pub trouble: Option<WifiTrouble>,
}

/// Why a Wi-Fi camera gives no video.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum WifiTrouble {
    /// the login is wrong
    Login,
    /// nothing answers at its address
    Away,
    /// it answers, and gives no video there
    NoVideo,
}
