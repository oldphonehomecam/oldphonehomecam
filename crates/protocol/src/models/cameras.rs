//! What a home computer tells the cloud about its cameras.

use domain::{Camera, Retention};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Cameras {
    pub cameras: Vec<Camera>,
    /// what the home's viewers can decode
    pub codecs: Vec<String>,
    #[serde(default)]
    pub retention: Retention,
}
