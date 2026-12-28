//! A home's day in a few moments.

use crate::models::time::Ms;
use serde::{Deserialize, Serialize};

/// A home's day, all its cameras, as our server sums it up (its docs/RECAPS.md).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct DayRecap {
    pub home_id: String,
    /// the day in the home's time zone: `2026-12-19`
    pub day: String,
    /// its start and end, UTC ms
    pub start: Ms,
    pub end: Ms,
    /// when it was built; a rebuild (late footage, a delete) is newer
    pub built: Ms,
    /// the best moments across the home, in time order (up to 9)
    pub moments: Vec<Moment>,
    /// each camera's day, by name
    pub cameras: Vec<CameraRecap>,
    /// the day as one short video, once it's made; only a server that keeps the home's video has it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<DayVideo>,
}

/// A day's video (MP4, up to about 45 s): the movement that went from camera to camera first,
/// then the best single moments, in time order.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct DayVideo {
    /// its piece, to fetch
    pub hash: String,
    pub secs: u32,
    /// bytes
    pub size: u64,
    /// hash of a picture to show before it plays
    #[serde(default)]
    pub picture: Option<String>,
}

/// One of a day's best moments: a video and its picture, cropped around what moved.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Moment {
    pub camera: String,
    /// the video's recording id
    pub recording: String,
    /// when the movement started and how long it lasted, UTC ms
    pub start: Ms,
    pub end: Ms,
    /// hash of the recording's picture
    pub picture: String,
    /// the part of the picture to show, 16:9, as fractions of its width and height: x, y, w, h
    pub crop: [f32; 4],
}

/// One camera's day in a [`DayRecap`].
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct CameraRecap {
    pub camera: String,
    pub name: String,
    /// videos with movement
    pub videos: u32,
    /// time with movement, ms
    pub moving_ms: Ms,
    /// time with movement in each hour of the day (local; 23 or 25 on a clock change), ms
    pub hours: Vec<Ms>,
    /// stretches of over 30 minutes with no footage at all, UTC ms
    pub gaps: Vec<[Ms; 2]>,
}

impl DayRecap {
    pub fn videos(&self) -> u32 {
        self.cameras.iter().map(|c| c.videos).sum()
    }

    /// No camera had a gap.
    pub fn complete(&self) -> bool {
        self.cameras.iter().all(|c| c.gaps.is_empty())
    }

    /// Nothing moved and nothing was missed: no email for it.
    pub fn quiet(&self) -> bool {
        self.videos() == 0 && self.complete()
    }

    /// The hour (of the day, from 0) with the most movement across the home, if any moved.
    pub fn busiest_hour(&self) -> Option<usize> {
        let n = self.cameras.iter().map(|c| c.hours.len()).max()?;
        let per = (0..n).map(|h| {
            self.cameras
                .iter()
                .map(|c| c.hours.get(h).copied().unwrap_or(0))
                .sum::<Ms>()
        });
        per.enumerate()
            .filter(|(_, m)| *m > 0)
            .max_by_key(|(h, m)| (*m, std::cmp::Reverse(*h)))
            .map(|(h, _)| h)
    }

    /// The camera with the most movement, when more than one camera moved.
    pub fn most_active(&self) -> Option<&CameraRecap> {
        let moved = self.cameras.iter().filter(|c| c.moving_ms > 0).count();
        (moved > 1)
            .then(|| self.cameras.iter().max_by_key(|c| c.moving_ms))
            .flatten()
    }
}
