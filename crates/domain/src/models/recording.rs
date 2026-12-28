//! A recording: one stretch of movement, and what was recognised in it.

use crate::models::time::Ms;
use serde::{Deserialize, Serialize};

/// A recording with movement (or a light change), as stored in a `Kind::Recording` piece.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Recording {
    /// unique per camera: `p<start ms>`
    pub id: String,
    pub home_id: String,
    pub camera: String,
    /// movement start and end, UTC ms (the video adds pre- and post-roll)
    pub start: Ms,
    pub end: Ms,
    /// still recording; a later record with a higher `rev` follows
    pub open: bool,
    pub rev: u32,
    /// "motion", "large" or "light"
    pub kind: String,
    pub peak_pct: f32,
    pub moving_frames: u32,
    /// changed areas at the peak, as fractions of the frame: x0, y0, x1, y1
    pub boxes: Vec<[f32; 4]>,
    /// hash of the picture piece
    #[serde(default)]
    pub picture: Option<String>,
    /// codec string of the video (WebCodecs/RFC 6381 form, e.g. "avc1.640028")
    #[serde(default)]
    pub codec: Option<String>,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    /// Chunks of this recording that start after this (UTC ms) are not part of its video: a camera
    /// sends chunks while the recording is open, before it knows where the recording ends. Stores
    /// delete them when the closed record arrives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_end: Option<Ms>,
    /// what was recognised in its picture; none: nobody looked
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recognition: Option<Recognition>,
}

/// What the home computer recognised in a recording's picture, where something moved
/// ([`CameraSettings::recognise`]).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Recognition {
    /// the model that looked
    pub by: String,
    /// the surest first, one of each kind; empty: nothing it knows
    pub sightings: Vec<Sighting>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Sighting {
    pub subject: Subject,
    /// 0 to 1
    pub sure: f32,
    /// where, as fractions of the frame: x0, y0, x1, y1
    pub area: [f32; 4],
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Subject {
    Person,
    Pet,
    Bird,
    Vehicle,
    /// a kind this version doesn't know
    #[serde(other)]
    Other,
}

impl Subject {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Person => "Person",
            Self::Pet => "Pet",
            Self::Bird => "Bird",
            Self::Vehicle => "Vehicle",
            Self::Other => "Something",
        }
    }
}

impl Recording {
    /// It moved, whatever it was (not only the light).
    pub fn is_movement(&self) -> bool {
        self.kind == "motion" || self.kind == "large"
    }

    /// Someone looked, and what moved isn't anything we know: a curtain, the light.
    pub fn is_nothing(&self) -> bool {
        self.recognition.as_ref().is_some_and(|l| l.sightings.is_empty())
    }

    /// How much of a moment it is, to choose a day's best: how much moved and for how long. When
    /// someone looked, what it was counts too: a cat before a blanket, and light over the whole
    /// picture before nothing.
    pub fn worth(&self) -> f64 {
        const PLENTY: f64 = 60.0;
        let moved = f64::from(self.peak_pct) * (1.0 + f64::from(self.moving_frames).ln_1p());
        match self.recognition.as_ref().map(|l| l.sightings.first()) {
            None => moved,
            Some(None) => moved.min(PLENTY) * 0.2,
            Some(Some(s)) => moved * (1.0 + 2.0 * f64::from(s.sure)),
        }
    }

    pub fn id_for(start: Ms) -> String {
        format!("p{start}")
    }
}
