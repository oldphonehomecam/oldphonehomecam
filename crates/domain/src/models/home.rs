//! A home, as its pages show it.

use crate::models::camera::Camera;
use crate::models::retention::Retention;
use serde::{Deserialize, Serialize};

/// One home with its cameras, as listed by [`Query::Homes`].
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct HomeInfo {
    pub id: String,
    pub name: String,
    pub tz: String,
    pub cameras: Vec<Camera>,
    /// codecs every viewer of the home has said it can decode
    #[serde(default)]
    pub codecs: Vec<String>,
    #[serde(default)]
    pub retention: Retention,
    /// whether the home has a server (without one, video is kept on the cameras or at home)
    #[serde(default)]
    pub cloud: bool,
    /// times as "2:05 PM", not "14:05": the account's choice
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hour12: bool,
}
