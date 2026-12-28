//! The homecam wire format, shared by browser cameras and viewers (wasm), the home computer and the
//! server (native).
//!
//! Everything that moves is a **piece**: an MP4 init segment, a 2-second chunk of a video, a
//! picture, a between-recording still, or a recording record (JSON). Pieces are named by the SHA-256
//! of their bytes, so sending one twice is harmless and every hop can ask "which do you lack?".
//!
//! Control messages are JSON text frames ([`Msg`]). Piece bytes and live video travel in binary
//! frames ([`encode_bin`]) small enough for a WebRTC data channel.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub mod computer;
pub mod voice;

/// Protocol version, sent in [`Msg::Hello`]. Programs of different ones don't talk ([`other_version`]).
pub const VERSION: u32 = 3;
/// What one of another version is told.
pub const OTHER_VERSION: &str = "this app is out of date for its home, or the home for it: update both (in a browser: reload the page)";
/// Largest binary frame payload: safe for data channels in every browser.
pub const FRAME_PAYLOAD: usize = 60 * 1024;

/// UTC milliseconds since the Unix epoch.
pub type Ms = i64;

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

    /// The record of a recording the grouper closed; `utc` turns its times into UTC ms. Picture and
    /// video details are filled in by the caller.
    pub fn from_closed<S>(home_id: &str, camera: &str, closed: &detect::Closed<S>, utc: impl Fn(f64) -> Ms) -> Self {
        let (p, kind) = match closed {
            detect::Closed::Motion(p) => (p, p.kind()),
            detect::Closed::Light(p) => (p, "light"),
        };
        let start = utc(p.start);
        let mut rec = Self {
            id: Self::id_for(start),
            home_id: home_id.into(),
            camera: camera.into(),
            start,
            end: utc(p.end),
            open: false,
            rev: 0,
            kind: kind.into(),
            peak_pct: p.max_frac * 100.0,
            moving_frames: p.moving,
            boxes: vec![],
            picture: None,
            codec: None,
            width: 0,
            height: 0,
            video_end: None,
            recognition: None,
        };
        if let (detect::Closed::Motion(_), Some(peak)) = (closed, &p.peak) {
            rec.peak_pct = peak.frac * 100.0;
            rec.boxes = peak.boxes.iter().map(detect::box_fraction).map(|[x, y, w, h]| [x as f32, y as f32, (x + w) as f32, (y + h) as f32]).collect();
        }
        rec
    }
}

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
        Self { camera: false, home: true, cloud: true }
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
        Self { places: StoragePlaces::default(), camera_days: 0, home_days: 0, cloud_days: 0, camera_gb: 8 }
    }
}

impl Retention {
    /// Where a camera's video is kept: its own choice, else the home's.
    pub fn places_for(&self, s: &CameraSettings) -> StoragePlaces {
        s.places.unwrap_or(self.places)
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

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Camera,
    Viewer,
    Computer,
}

/// Questions a viewer asks a store; answered with [`Msg::Reply`].
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "q", rename_all = "snake_case")]
pub enum Query {
    /// homes this store has (a server: all; a home computer: its own) with their cameras
    Homes,
    /// recording records of a camera in a time range
    Recordings { home_id: String, camera: String, from: Ms, to: Ms },
    /// between-recording stills of a camera in a time range
    Stills { home_id: String, camera: String, from: Ms, to: Ms },
    /// day recaps of a camera (picture and video pieces) whose day starts in a time range
    Recaps { home_id: String, camera: String, from: Ms, to: Ms },
    /// all pieces of one recording (init and chunks in order)
    RecordingPieces { home_id: String, camera: String, recording: String },
    /// how the home is doing: disks, cameras, the link to the server ([`Health`])
    Health { home_id: String },
    /// the bytes of a piece, sent as binary frames with the hash as id
    Fetch { hash: String },
    /// a home's day as our server sums it up, for a day in the home's time zone (`2026-12-19`):
    /// a [`DayRecap`], or null when there is none. Only a server answers it.
    DayRecap { home_id: String, day: String },
}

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
        let per = (0..n).map(|h| self.cameras.iter().map(|c| c.hours.get(h).copied().unwrap_or(0)).sum::<Ms>());
        per.enumerate().filter(|(_, m)| *m > 0).max_by_key(|(h, m)| (*m, std::cmp::Reverse(*h))).map(|(h, _)| h)
    }

    /// The camera with the most movement, when more than one camera moved.
    pub fn most_active(&self) -> Option<&CameraRecap> {
        let moved = self.cameras.iter().filter(|c| c.moving_ms > 0).count();
        (moved > 1).then(|| self.cameras.iter().max_by_key(|c| c.moving_ms)).flatten()
    }
}

/// How a home is doing, as the home computer measures it (a server answers with the home computer's last report,
/// plus its own disk).
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct Health {
    /// when the home computer measured this, UTC ms
    pub at: Ms,
    /// the home computer is running (a server: linked to it now)
    pub computer_online: bool,
    /// when the home computer started, UTC ms
    pub computer_started: Ms,
    /// the home computer's store
    pub disk: Disk,
    /// the server's store (only in a server's answer)
    #[serde(default)]
    pub cloud_disk: Option<Disk>,
    /// the home computer's link to the server: up or down; none when it has no server
    #[serde(default)]
    pub cloud_linked: Option<bool>,
    /// pieces the home computer has not sent to the server yet
    pub unsent: u64,
    pub cameras: Vec<CameraHealth>,
    /// the home computer's own pages on the home network (`http://<lan ip>:port`, `https://…`): where
    /// browsers at home watch and record
    #[serde(default)]
    pub lan: Vec<String>,
    /// the home's computers, the main one first; none while it has one
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub computers: Vec<ComputerHealth>,
}

/// One of a home's computers.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct ComputerHealth {
    pub id: String,
    pub name: String,
    /// in charge whenever it's on
    pub main: bool,
    /// in charge now
    pub in_charge: bool,
    pub online: bool,
    /// asks to join: the owner compares this code with the one it shows
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// last heard of, UTC ms
    pub seen: Ms,
    /// recordings the one in charge still has to copy to it
    #[serde(default)]
    pub behind: u64,
    #[serde(default)]
    pub disk: Disk,
    /// its pages on the home network
    #[serde(default)]
    pub urls: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct Disk {
    pub total: u64,
    pub free: u64,
    /// free space the store keeps: below it, the oldest video goes
    pub floor: u64,
    /// the oldest video kept, UTC ms
    #[serde(default)]
    pub oldest_video: Option<Ms>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct CameraHealth {
    pub id: String,
    pub name: String,
    pub online: bool,
    pub pending: bool,
    /// the owner retired it ([`CameraSettings::retired`])
    #[serde(default)]
    pub retired: bool,
    /// last time it was connected, UTC ms
    pub seen: Ms,
    /// start of its newest recording, UTC ms
    #[serde(default)]
    pub last_recording: Option<Ms>,
    /// its newest picture between recordings, UTC ms
    #[serde(default)]
    pub last_still: Option<Ms>,
    /// the camera's battery and heat, as it last said (phones)
    #[serde(default)]
    pub power: Option<Power>,
}

/// A phone camera's battery and heat, sent when it changes. On battery or when hot it records
/// at lower quality (`saver`).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Power {
    /// percent, if the device tells
    #[serde(default)]
    pub battery: Option<u8>,
    #[serde(default)]
    pub charging: Option<bool>,
    /// the device says it is under heat or load pressure
    #[serde(default)]
    pub hot: bool,
    /// recording at lower quality to save battery or cool down
    #[serde(default)]
    pub saver: bool,
}

impl Power {
    /// Low and not charging.
    pub fn low(&self) -> bool {
        self.battery.is_some_and(|b| b < 20) && self.charging != Some(true)
    }
}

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

/// Owner actions; refused unless the connection is the owner's.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "a", rename_all = "snake_case")]
pub enum Action {
    /// prove ownership on this connection (LAN: checked against the home computer's synced verifier)
    Login {
        password: String,
    },
    /// prove ownership again with the token a LAN `Login` replied with (kept by the browser)
    Resume {
        token: String,
    },
    SetCamera {
        camera: String,
        name: String,
        settings: CameraSettings,
    },
    RemoveCamera {
        camera: String,
    },
    /// let a new camera's recordings in
    ApproveCamera {
        camera: String,
    },
    DeleteRecording {
        home_id: String,
        camera: String,
        recording: String,
    },
    /// where the home's video is kept, and for how long
    SetRetention {
        home_id: String,
        retention: Retention,
    },
    /// let another computer into the home, let it go, or make it the main one
    Computer {
        home_id: String,
        computer: String,
        what: ComputerAct,
    },
    /// play this (see [`voice`]) on a camera; done once it starts to play. It's kept nowhere.
    Say {
        home_id: String,
        camera: String,
        sound: String,
        /// percent; none: as the camera's settings say
        #[serde(default, skip_serializing_if = "Option::is_none")]
        volume: Option<u8>,
    },
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ComputerAct {
    Approve,
    Remove,
    Main,
}

/// Ready-made cameras on the home's network (RTSP), which the home computer records itself. The
/// owner asks at home only: their passwords stay on the home computer, so this isn't an [`Action`],
/// which the server passes on.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "w", rename_all = "snake_case")]
pub enum WifiAct {
    /// look for them on the network: a list of [`WifiFound`]
    Find,
    /// what a camera (or a recorder with several) shows with this login: [`WifiLook`]
    Look { address: String, login: WifiLogin },
    /// record this view from now on, as a camera of the home: its id. With `camera`, a new login
    /// for one the home has.
    Add {
        view: String,
        /// [`WifiView::small`]
        #[serde(default, skip_serializing_if = "Option::is_none")]
        small: Option<String>,
        size: (u32, u32),
        login: WifiLogin,
        name: String,
        camera: Option<String>,
    },
    /// the ones the home has: a list of [`WifiCamera`]
    List,
}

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

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Msg {
    /// first message on every connection
    Hello {
        role: Role,
        version: u32,
        home_id: String,
        /// a camera's id (its public key fingerprint) and display name
        #[serde(default)]
        camera: Option<String>,
        #[serde(default)]
        name: Option<String>,
        /// codecs this device can decode (viewers) or encode (cameras), `WebCodecs` strings
        #[serde(default)]
        codecs: Vec<String>,
        /// a browser camera's public key (P-256, raw, hex); its id is `k-` and the first 24 hex digits of its SHA-256
        #[serde(default, skip_serializing_if = "Option::is_none")]
        key: Option<String>,
        /// a camera's first ask since a person started it (not a reconnect): one the owner
        /// removed may ask to join again
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        fresh: bool,
        /// a camera that can play what the owner says ([`Msg::Say`])
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        talks: bool,
    },
    /// the home computer asks a camera to sign this to prove it holds its key
    Challenge {
        nonce: String,
    },
    /// the camera's signature of `homecam-camera:` + the nonce (P-256 ECDSA with SHA-256, r||s, hex)
    Proof {
        sig: String,
    },
    /// this camera connected again elsewhere (another tab, window or device): stop here
    Replaced,
    /// the store's answer to Hello
    Welcome {
        home_id: String,
        home_name: String,
        tz: String,
        owner: bool,
        settings: Option<CameraSettings>,
        codecs: Vec<String>,
        /// as [`HomeInfo::hour12`]
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        hour12: bool,
    },
    /// home computer -> camera: the certificates (SHA-256) of the home's computers. Sent after `Welcome` and
    /// when one joins or goes: a camera sends to these only
    Home {
        certificates: Vec<String>,
    },
    /// "I have these pieces"; the receiver answers with Want
    Have {
        pieces: Vec<Piece>,
    },
    Want {
        hashes: Vec<String>,
    },
    /// stored durably; the sender may drop its copy
    Ack {
        hashes: Vec<String>,
    },
    /// a viewer wants (on) or no longer wants (off) live video of a camera
    Watch {
        home_id: String,
        camera: String,
        on: bool,
    },
    Query {
        id: u32,
        query: Query,
    },
    Reply {
        id: u32,
        ok: bool,
        #[serde(default)]
        error: Option<String>,
        #[serde(default)]
        data: serde_json::Value,
    },
    Do {
        id: u32,
        action: Action,
    },
    /// the owner at home, about Wi-Fi cameras; answered with [`Msg::Reply`]
    Wifi {
        id: u32,
        what: WifiAct,
    },
    Error {
        message: String,
    },
    /// server -> home computer: the owner's password verifier (PHC string), so owner actions on the LAN
    /// also work while the internet is down
    Owner {
        verifier: String,
    },
    /// home computer -> server: the home's cameras and the codecs its viewers can decode, on connect
    /// and whenever they change
    Cameras {
        cameras: Vec<Camera>,
        codecs: Vec<String>,
        #[serde(default)]
        retention: Retention,
    },
    /// home computer -> server: how the home is doing, once a minute
    Health(Health),
    /// camera -> home computer: its battery and heat, when they change
    Power(Power),
    /// the owner deleted this recording: drop whatever of it you have. Passed between the home computer and
    /// the server both ways, and from the home computer to the camera; sent again on each (re)connect
    /// for the deletes of the last days.
    Forget {
        camera: String,
        recording: String,
    },
    /// home computer -> camera: keep your videos once sent, within these limits (the home's storage
    /// setting ticks Camera), or not (`None`). Sent after `Welcome` and when it changes.
    CameraRetention {
        retention: Option<CameraRetention>,
    },
    /// home computer -> camera: play this now (see [`voice`]), at `volume` percent
    Say {
        id: u32,
        sound: String,
        volume: u8,
    },
    /// camera -> home computer: `Say` `id` started to play, or why it can't
    Said {
        id: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error: Option<String>,
    },
}

/// How a camera keeps its videos (oldest go first past either limit, or the disk floor).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct CameraRetention {
    /// most GB of kept videos
    pub gb: u32,
    /// days a video is kept; 0 = until the cap or the disk floor
    pub days: u32,
}

/// Is this a first message from a program of another version? Its words may differ, so only what
/// never changes is read: the tag and the version.
pub fn other_version(text: &str) -> bool {
    #[derive(Deserialize)]
    struct Hello {
        t: String,
        version: u32,
    }
    serde_json::from_str::<Hello>(text).is_ok_and(|h| h.t == "hello" && h.version != VERSION)
}

impl Msg {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("messages serialize")
    }
    pub fn from_json(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }
    /// The reply to request `id`: its data, or the error.
    pub fn reply(id: u32, r: Result<serde_json::Value, String>) -> Self {
        match r {
            Ok(data) => Self::Reply { id, ok: true, error: None, data },
            Err(e) => Self::Reply { id, ok: false, error: Some(e), data: serde_json::Value::Null },
        }
    }
}

/// Header of a binary frame. `id` is a piece hash, or `live/<home_id>/<camera>` for live video.
/// Both are split into frames of at most [`FRAME_PAYLOAD`] bytes: `off` is the byte offset in
/// the piece (or the live fragment) and `total` its size. Live only: on the first frame of a
/// fragment (`off` 0), `init` marks the init segment and `key` a fragment that starts with a
/// keyframe; `ts` is its media time.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct Bin {
    pub id: String,
    pub off: u64,
    pub total: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub key: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub init: bool,
    /// media time of a live frame, microseconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ts: Option<i64>,
}

/// `[u16 header length, big-endian][header JSON][payload]`
pub fn encode_bin(h: &Bin, payload: &[u8]) -> Vec<u8> {
    let head = serde_json::to_vec(h).expect("header serializes");
    let mut out = Vec::with_capacity(2 + head.len() + payload.len());
    out.extend_from_slice(&(head.len() as u16).to_be_bytes());
    out.extend_from_slice(&head);
    out.extend_from_slice(payload);
    out
}

pub fn decode_bin(b: &[u8]) -> Option<(Bin, &[u8])> {
    let n = u16::from_be_bytes([*b.first()?, *b.get(1)?]) as usize;
    let h = serde_json::from_slice(b.get(2..2 + n)?).ok()?;
    Some((h, &b[2 + n..]))
}

/// `bytes` as binary frames under `first`'s id; its flags and time go on the first frame only.
pub fn frames(first: Bin, bytes: &[u8]) -> impl Iterator<Item = Vec<u8>> + '_ {
    let total = bytes.len() as u64;
    let n = bytes.len().div_ceil(FRAME_PAYLOAD).max(1);
    (0..n).map(move |i| {
        let a = i * FRAME_PAYLOAD;
        let b = (a + FRAME_PAYLOAD).min(bytes.len());
        let h = if i == 0 { Bin { off: 0, total, ..first.clone() } } else { Bin { id: first.id.clone(), off: a as u64, total, ..Default::default() } };
        encode_bin(&h, &bytes[a..b])
    })
}

/// The binary frames of a whole piece.
pub fn piece_frames<'a>(hash: &'a str, bytes: &'a [u8]) -> impl Iterator<Item = Vec<u8>> + 'a {
    frames(Bin { id: hash.into(), ..Default::default() }, bytes)
}

/// The binary frames of one live fragment (an init segment, or media from a camera).
pub fn live_frames<'a>(home_id: &str, camera: &str, bytes: &'a [u8], init: bool, key: bool, ts: Option<i64>) -> impl Iterator<Item = Vec<u8>> + 'a {
    frames(Bin { id: format!("live/{home_id}/{camera}"), init, key, ts, ..Default::default() }, bytes)
}

/// Collects the frames of pieces that arrive in order (each piece's frames in sequence; pieces
/// may interleave). Returns a piece's bytes once complete.
#[derive(Default)]
pub struct Assembler {
    open: std::collections::HashMap<String, Vec<u8>>,
}

impl Assembler {
    pub fn push(&mut self, h: &Bin, payload: &[u8]) -> Result<Option<(String, Vec<u8>)>, String> {
        if h.total > 512 << 20 {
            return Err(format!("piece {} too large: {} bytes", h.id, h.total));
        }
        let buf = if h.off == 0 { self.open.entry(h.id.clone()).or_insert_with(|| Vec::with_capacity((h.total as usize).min(16 << 20))) } else { self.open.entry(h.id.clone()).or_default() };
        if buf.len() as u64 != h.off {
            let have = buf.len();
            self.open.remove(&h.id);
            return Err(format!("piece {}: expected offset {have}, got {}", h.id, h.off));
        }
        buf.extend_from_slice(payload);
        if buf.len() as u64 >= h.total {
            let bytes = self.open.remove(&h.id).unwrap_or_default();
            return Ok(Some((h.id.clone(), bytes)));
        }
        Ok(None)
    }
}

/// SHA-256, lowercase hex.
pub fn hash(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// Lowercase hex of bytes.
pub fn hex(b: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(b.len() * 2);
    for &x in b {
        s.push(char::from(DIGITS[usize::from(x >> 4)]));
        s.push(char::from(DIGITS[usize::from(x & 15)]));
    }
    s
}

/// The bytes of a hex string, if it is one.
pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

/// A time of day: "14:05", or "2:05 PM" (which never breaks over two lines).
pub fn time_words(hour: u32, minute: u32, hour12: bool) -> String {
    if hour12 {
        format!("{}:{minute:02}\u{a0}{}", clock_hour(hour), half(hour))
    } else {
        format!("{hour:02}:{minute:02}")
    }
}

/// A whole hour, where there's little room: "14:00", or "2 PM".
pub fn hour_words(hour: u32, hour12: bool) -> String {
    if hour12 {
        format!("{}\u{a0}{}", clock_hour(hour), half(hour))
    } else {
        format!("{hour:02}:00")
    }
}

/// The hour on a 12-hour clock: midnight and noon are 12.
pub const fn clock_hour(hour: u32) -> u32 {
    (hour + 11) % 12 + 1
}

/// "AM" before noon.
pub const fn half(hour: u32) -> &'static str {
    if hour % 24 < 12 {
        "AM"
    } else {
        "PM"
    }
}

pub const fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// (year, month, day, hour, minute, second, millisecond) of a UTC ms time.
pub const fn utc(t: Ms) -> (i64, i64, i64, i64, i64, i64, i64) {
    let (secs, ms) = (t.div_euclid(1000), t.rem_euclid(1000));
    let (days, sod) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400;
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d, sod / 3600, sod % 3600 / 60, sod % 60, ms)
}

#[cfg(test)]
mod tests {
    #[test]
    fn day_recap_sums() {
        let camera = |name: &str, videos: u32, hours: Vec<Ms>, gaps: Vec<[Ms; 2]>| CameraRecap { camera: name.into(), name: name.into(), videos, moving_ms: hours.iter().sum(), hours, gaps };
        let mut hours = vec![0; 24];
        hours[18] = 60_000;
        hours[9] = 30_000;
        let mut other = vec![0; 24];
        other[9] = 40_000;
        let r = DayRecap { cameras: vec![camera("kitchen", 3, hours, vec![]), camera("door", 1, other, vec![])], ..DayRecap::default() };
        assert_eq!((r.videos(), r.busiest_hour(), r.quiet()), (4, Some(9), false));
        assert_eq!(r.most_active().map(|c| c.name.as_str()), Some("kitchen"));
        let q = DayRecap { cameras: vec![camera("kitchen", 0, vec![0; 24], vec![])], ..DayRecap::default() };
        assert_eq!((q.quiet(), q.busiest_hour(), q.most_active()), (true, None, None));
        let gap = DayRecap { cameras: vec![camera("kitchen", 0, vec![0; 24], vec![[0, 3_600_000]])], ..DayRecap::default() };
        assert!(!gap.quiet() && !gap.complete());
        let json = serde_json::to_string(&Query::DayRecap { home_id: "home".into(), day: "2026-12-19".into() }).unwrap();
        assert_eq!(json, r#"{"q":"day_recap","home_id":"home","day":"2026-12-19"}"#);
    }

    use super::*;

    #[test]
    fn file_names_round_trip() {
        let bytes = b"some chunk";
        let p = Piece::new("home", "kitchen", Kind::Chunk, 1_796_845_997_250, 1_796_845_999_250, Some("p1796845990000"), 3, bytes);
        assert_eq!(p.day_path(), "2026/12/09");
        let name = p.file_name();
        assert!(name.starts_with("195317250_2000_chunk_p1796845990000_3_"), "{name}");
        assert_eq!(Piece::parse_file_name("home", "kitchen", &p.day_path(), &name, p.size), Some(p));
        let still = Piece::new("home", "kitchen", Kind::Still, 1_796_845_997_000, 1_796_845_997_000, None, 0, b"jpg");
        assert_eq!(Piece::parse_file_name("home", "kitchen", &still.day_path(), &still.file_name(), 3), Some(still));
        assert_eq!(Piece::parse_file_name("home", "kitchen", "2026/12/09", "garbage.m4s", 1), None);
    }

    #[test]
    fn what_was_seen_counts_and_older_records_stay_as_they_were() {
        let old = r#"{"id":"p1","home_id":"h","camera":"c","start":1,"end":2,"open":false,"rev":1,"kind":"motion","peak_pct":5.0,"moving_frames":9,"boxes":[],"picture":null,"codec":null,"width":0,"height":0}"#;
        let p: Recording = serde_json::from_str(old).unwrap();
        assert_eq!(serde_json::to_string(&p).unwrap(), old);
        let with = |pct: f32, seen: &[(Subject, f32)]| Recording {
            peak_pct: pct,
            recognition: Some(Recognition { by: "m".into(), sightings: seen.iter().map(|&(subject, sure)| Sighting { subject, sure, area: [0.0; 4] }).collect() }),
            ..p.clone()
        };
        let (cat, blanket, light) = (with(5.0, &[(Subject::Pet, 0.6)]), with(9.0, &[]), with(95.0, &[]));
        assert!(cat.worth() > p.worth() && p.worth() > blanket.worth());
        assert!(cat.worth() > light.worth(), "{} {}", cat.worth(), light.worth());
        assert!(light.is_nothing() && !cat.is_nothing() && !p.is_nothing());
        assert!(with(20.0, &[(Subject::Pet, 0.6)]).worth() > with(2.0, &[(Subject::Pet, 0.9)]).worth(), "a cat's jump before one far away");
        // a kind from a newer home computer
        let s: Sighting = serde_json::from_str(r#"{"subject":"fox","sure":0.5,"area":[0,0,1,1]}"#).unwrap();
        assert_eq!(s.subject, Subject::Other);
    }

    #[test]
    fn times_on_both_clocks() {
        let both = |h, m| (time_words(h, m, false), time_words(h, m, true).replace('\u{a0}', " "));
        let is = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(both(0, 5), is("00:05", "12:05 AM"));
        assert_eq!(both(9, 0), is("09:00", "9:00 AM"));
        assert_eq!(both(12, 0), is("12:00", "12:00 PM"));
        assert_eq!(both(23, 59), is("23:59", "11:59 PM"));
        assert_eq!((hour_words(0, true), hour_words(18, true), hour_words(6, false)), ("12\u{a0}AM".into(), "6\u{a0}PM".into(), "06:00".into()));
        // programs from before don't know it, and don't say it
        let old = r#"{"t":"welcome","home_id":"h","home_name":"Home","tz":"UTC","owner":false,"settings":null,"codecs":[]}"#;
        assert!(matches!(Msg::from_json(old), Ok(m @ Msg::Welcome { hour12: false, .. }) if m.to_json() == old));
    }

    #[test]
    fn utc_matches_days_from_civil() {
        for t in [0i64, 951_782_400_000, 1_796_845_997_250, 4_102_444_800_000] {
            let (y, m, d, h, mi, s, ms) = utc(t);
            assert_eq!((days_from_civil(y, m, d) * 86400 + h * 3600 + mi * 60 + s) * 1000 + ms, t);
        }
    }

    #[test]
    fn frames_reassemble_in_any_interleaving() {
        let a: Vec<u8> = (0..200_000u32).map(|i| i as u8).collect();
        let b = vec![7u8; 10];
        let (ha, hb) = (hash(&a), hash(&b));
        let fa: Vec<_> = piece_frames(&ha, &a).collect();
        let fb: Vec<_> = piece_frames(&hb, &b).collect();
        assert_eq!(fa.len(), 4);
        let mut asm = Assembler::default();
        let mut done = vec![];
        for f in [&fa[0], &fb[0], &fa[1], &fa[2], &fa[3]] {
            let (h, p) = decode_bin(f).unwrap();
            if let Some(x) = asm.push(&h, p).unwrap() {
                done.push(x);
            }
        }
        assert_eq!(done, vec![(hb, b), (ha, a)]);
    }

    #[test]
    fn a_program_of_another_version_is_told_apart() {
        let old = r#"{"t":"hello","role":"camera","version":2,"codecs":[]}"#;
        assert!(Msg::from_json(old).is_err() && other_version(old));
        let now = Msg::Hello { role: Role::Viewer, version: VERSION, home_id: String::new(), camera: None, name: None, codecs: vec![], key: None, fresh: false, talks: false };
        assert!(!other_version(&now.to_json()) && !other_version(r#"{"t":"want","hashes":[]}"#));
    }

    #[test]
    fn messages_are_tagged_json() {
        let m = Msg::Want { hashes: vec!["ab".into()] };
        assert_eq!(m.to_json(), r#"{"t":"want","hashes":["ab"]}"#);
        assert_eq!(Msg::from_json(&m.to_json()).unwrap(), m);
        let q = Msg::Query { id: 1, query: Query::Fetch { hash: "ab".into() } };
        assert_eq!(Msg::from_json(&q.to_json()).unwrap(), q);
    }
}
