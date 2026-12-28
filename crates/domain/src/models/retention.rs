//! Where videos are kept, and for how long.

use crate::models::camera::CameraSettings;
use serde::{Deserialize, Serialize};

/// Where full video is kept (docs/ARCHITECTURE.md, Storage). Recording records,
/// pictures and stills go to every store the home has, whatever is ticked.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct StoragePlaces {
    /// inside the camera device
    pub camera: bool,
    /// the home computer
    pub home: bool,
    /// our cloud (when the home has one)
    pub cloud: bool,
}

impl Default for StoragePlaces {
    fn default() -> Self {
        Self {
            camera: false,
            home: true,
            cloud: true,
        }
    }
}

impl StoragePlaces {
    /// Kept anywhere, in a home that has a server or not.
    pub const fn somewhere(&self, has_cloud: bool) -> bool {
        self.camera || self.home || (self.cloud && has_cloud)
    }
}

/// A home's storage setting: where video is kept, and the days limits (0: only the disk floor).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(default)]
pub struct Retention {
    pub places: StoragePlaces,
    pub camera_days: u32,
    pub home_days: u32,
    pub cloud_days: u32,
    /// the most a camera keeps inside itself, GB
    pub camera_gb: u32,
}

impl Default for Retention {
    fn default() -> Self {
        Self {
            places: StoragePlaces::default(),
            camera_days: 0,
            home_days: 0,
            cloud_days: 0,
            camera_gb: 8,
        }
    }
}

impl Retention {
    /// Where a camera's video is kept: its own choice, else the home's.
    pub fn places_for(&self, s: &CameraSettings) -> StoragePlaces {
        s.places.unwrap_or(self.places)
    }
}

/// How a camera keeps its videos (oldest go first past either limit, or the disk floor).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct CameraRetention {
    /// most GB of kept videos
    pub gb: u32,
    /// days a video is kept; 0 = until the cap or the disk floor
    pub days: u32,
}
