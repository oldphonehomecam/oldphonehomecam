//! The kinds of pieces.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// MP4 initialization segment (ftyp + moov) of a video
    Init,
    /// one fragment (moof + mdat) of a video, starting with a keyframe
    Chunk,
    /// the picture of a recording (clean; boxes are in the recording record)
    Picture,
    /// a picture taken between recordings
    Still,
    /// a recording record, JSON ([`Recording`]); a newer `rev` replaces an older one
    Recording,
    /// a day's recap picture (JPEG), t0..t1 the day; a higher `seq` (a rebuild) replaces it
    Recap,
    /// a day's recap video (MP4, about 10 s), as [`Kind::Recap`]
    RecapVideo,
}

impl Kind {
    /// Video, which goes only where the storage setting keeps it (the rest goes everywhere).
    pub const fn is_video(self) -> bool {
        matches!(self, Self::Init | Self::Chunk | Self::RecapVideo)
    }
}

impl Kind {
    pub const fn ext(self) -> &'static str {
        match self {
            Self::Init => "init.mp4",
            Self::Chunk => "m4s",
            Self::Picture | Self::Still => "jpg",
            Self::Recording => "json",
            Self::Recap => "recap.jpg",
            Self::RecapVideo => "recap.mp4",
        }
    }
    pub const fn name(self) -> &'static str {
        match self {
            Self::Init => "init",
            Self::Chunk => "chunk",
            Self::Picture => "picture",
            Self::Still => "still",
            Self::Recording => "recording",
            Self::Recap => "recap",
            Self::RecapVideo => "recap_video",
        }
    }

    /// Made by the home computer from a day's footage (never by a camera).
    pub const fn is_recap(self) -> bool {
        matches!(self, Self::Recap | Self::RecapVideo)
    }
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "init" => Self::Init,
            "chunk" => Self::Chunk,
            "picture" => Self::Picture,
            "still" => Self::Still,
            "recording" => Self::Recording,
            "recap" => Self::Recap,
            "recap_video" => Self::RecapVideo,
            _ => return None,
        })
    }
}
