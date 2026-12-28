//! Pieces: everything a camera makes and a home keeps, named by the SHA-256 of its bytes.

use crate::models::hash::hash;
use crate::models::time::{days_from_civil, utc, Ms};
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

/// What a piece is, without its bytes.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Piece {
    /// SHA-256 of the bytes, lowercase hex
    pub hash: String,
    pub home_id: String,
    pub camera: String,
    pub kind: Kind,
    /// time covered, UTC ms (a picture: t0 == t1)
    pub t0: Ms,
    pub t1: Ms,
    /// the recording it belongs to; `None` for between-recording items
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recording: Option<String>,
    /// order within the recording (init is 0, chunks 1..)
    #[serde(default)]
    pub seq: u32,
    pub size: u64,
    /// the bytes stay on the camera (its video is kept there only): stores list the piece, and
    /// ask the camera for it when someone watches
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub held: bool,
}

impl Piece {
    #[allow(clippy::too_many_arguments)] // one per field of the piece
    pub fn new(home_id: &str, camera: &str, kind: Kind, t0: Ms, t1: Ms, recording: Option<&str>, seq: u32, bytes: &[u8]) -> Self {
        Self { hash: hash(bytes), home_id: home_id.into(), camera: camera.into(), kind, t0, t1, recording: recording.map(Into::into), seq, size: bytes.len() as u64, held: false }
    }

    /// The file name a store keeps it under, inside `<home_id>/<camera>/YYYY/MM/DD/` (UTC):
    /// `HHMMSSmmm_<duration ms>_<kind>_<recording or ->_<seq>_<hash>.<ext>`. Everything but the size
    /// can be read back from the path, so an index can be rebuilt by listing files.
    pub fn file_name(&self) -> String {
        let (_, _, _, h, mi, s, ms) = utc(self.t0);
        format!("{h:02}{mi:02}{s:02}{ms:03}_{}_{}_{}_{}_{}.{}", self.t1 - self.t0, self.kind.name(), self.recording.as_deref().unwrap_or("-"), self.seq, self.hash, self.kind.ext())
    }

    /// `YYYY/MM/DD` of the start, UTC.
    pub fn day_path(&self) -> String {
        let (y, m, d, ..) = utc(self.t0);
        format!("{y:04}/{m:02}/{d:02}")
    }

    /// The inverse of [`file_name`](Self::file_name), given the day (`YYYY/MM/DD`) it was found in.
    pub fn parse_file_name(home_id: &str, camera: &str, day: &str, name: &str, size: u64) -> Option<Self> {
        let mut d = day.split('/').map(|x| x.parse::<i64>().ok());
        let (y, m, dd) = (d.next()??, d.next()??, d.next()??);
        let mut f = name.splitn(6, '_');
        let hms = f.next()?;
        if hms.len() != 9 {
            return None;
        }
        let n = |a: usize, b: usize| hms.get(a..b)?.parse::<i64>().ok();
        let t0 = (days_from_civil(y, m, dd) * 86400 + n(0, 2)? * 3600 + n(2, 4)? * 60 + n(4, 6)?) * 1000 + n(6, 9)?;
        let dur: i64 = f.next()?.parse().ok()?;
        let kind = Kind::parse(f.next()?)?;
        let recording = match f.next()? {
            "-" => None,
            p => Some(p.to_string()),
        };
        let seq = f.next()?.parse().ok()?;
        let rest = f.next()?;
        let hash = rest.strip_suffix(kind.ext())?.strip_suffix('.')?;
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        Some(Self { hash: hash.into(), home_id: home_id.into(), camera: camera.into(), kind, t0, t1: t0 + dur, recording, seq, size, held: false })
    }
}
