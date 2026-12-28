//! A camera and its settings.

use crate::models::retention::StoragePlaces;
use crate::models::time::Ms;
use serde::{Deserialize, Serialize};

/// What a camera keeps between recordings.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub enum Between {
    Nothing,
    /// one picture every `every_s` seconds
    Pictures {
        every_s: u32,
    },
    /// low-resolution continuous video
    Video {
        height: u32,
        fps: u32,
    },
}

/// Per-camera settings; the home computer holds them and sends them to the camera.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct CameraSettings {
    pub between: Between,
    /// resolution cap (the camera's own resolution if lower)
    pub max_height: u32,
    pub fps: u32,
    pub audio: bool,
    pub pre_roll_s: u32,
    pub post_roll_s: u32,
    /// where this camera's video is kept, if not where the home's setting says
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub places: Option<StoragePlaces>,
    /// the owner retired it (replaced, or moved away): its recordings stay, and the health page
    /// does not count it as offline
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retired: bool,
    /// how the owner says it stands, which fixes how its picture is turned; none: the picture
    /// turns with the device (the Android app; a browser camera turns with its screen)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation: Option<Orientation>,
    /// how loud the owner's voice plays on it, percent; none: [`voice::VOLUME`]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<u8>,
    /// the home computer says what moved: a person, a pet, a bird or a vehicle ([`Recognition`])
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub recognise: bool,
}

/// How a camera stands, seen from behind it: up as made, or lying on a side.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Orientation {
    Up,
    /// lying on its left side (its top to the left)
    Left,
    /// lying on its right side (its top to the right)
    Right,
    Down,
}

impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            between: Between::Pictures { every_s: 60 },
            max_height: 1080,
            fps: 15,
            audio: false,
            pre_roll_s: 10,
            post_roll_s: 5,
            places: None,
            retired: false,
            orientation: None,
            voice: None,
            recognise: false,
        }
    }
}

/// A camera as the home computer knows it.
#[allow(clippy::struct_excessive_bools, reason = "each is a field of the message")]
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct Camera {
    pub id: String,
    pub name: String,
    pub settings: CameraSettings,
    /// last time it was connected, UTC ms
    #[serde(default)]
    pub seen: Ms,
    #[serde(default)]
    pub online: bool,
    /// a new camera waiting for the owner's approval
    #[serde(default)]
    pub pending: bool,
    /// it is online and can play what the owner says
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub talks: bool,
    /// its home computer can recognise what moves ([`CameraSettings::recognise`])
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub recognises: bool,
}
