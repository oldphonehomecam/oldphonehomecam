//! Where a ready-made camera's video is, and how to get in.

use domain::WifiLogin;
use serde::{Deserialize, Serialize};

/// Where a camera's video is, and how to get in.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Source {
    /// `rtsp://host[:port]/path`, without a login
    pub view: String,
    /// the same pictures, small: where movement is looked for
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub small: Option<String>,
    pub size: (u32, u32),
    pub login: WifiLogin,
}
