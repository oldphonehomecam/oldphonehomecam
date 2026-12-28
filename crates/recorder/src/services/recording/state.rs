//! The recording of every camera (browser, Android, Linux): the encoder runs all the time
//! (a keyframe every 2 s, one GOP per chunk piece) and the last GOPs wait in memory as the
//! pre-roll. The detector looks at 2 frames a second. When something changes, a recording opens: an
//! open record goes out, then the pre-roll and every GOP after it, as they are made. The grouper
//! decides when the recording closes; the closed record then says where the video ends, and stores
//! drop the chunks past it.
//!
//! Times from the device are microseconds on one monotonic clock (the camera's frame
//! timestamps, which the encoder's output keeps); the first one seen is "now" in UTC.
//!
//! The recording touches no files, clocks or sockets itself: the device gives it an [`Out`]
//! (native: files and a thread; the browser: OPFS and its link).

use std::collections::{HashMap, VecDeque};

use detect::{Detector, Grouper, Params};
use domain::{CameraSettings, Ms, Piece, Power, Recording};
use media::Track;

use crate::models::out::Out;
use crate::models::video::{Gop, Smp};
use crate::services::saving_power::effective;

pub(super) struct Open {
    pub(super) rec: Recording,
    pub(super) seq: u32,
    pub(super) chunks: Vec<Piece>,
}

/// A JPEG the host was asked for.
pub(super) enum Ask {
    Peak(u32, f64),
    Still(Ms),
}

pub struct Rec<O: Out> {
    pub out: O,
    pub home_id: String,
    pub camera: String,
    pub settings: CameraSettings,
    pub power: Power,
    /// the encoder size and rate the host should run: follows [`Rec::eff`] while no recording is open
    pub encode: (u32, u32),
    /// first frame: (µs on the host's clock, UTC ms)
    pub(super) base: Option<(i64, Ms)>,
    pub(super) det: Detector,
    pub(super) grouper: Grouper<u32>,
    pub(super) next_det: f64,
    /// looks left before the detector starts over: the device turned its frames
    pub(super) turning: u8,
    pub(super) track: Option<Track>,
    pub(super) init: Option<Vec<u8>>,
    pub(super) cur: Vec<Smp>,
    pub(super) ring: VecDeque<Gop>,
    pub(super) open: Option<Open>,
    pub(super) peaks: HashMap<u32, (f64, Vec<u8>)>,
    pub(super) next_peak: u32,
    pub(super) asks: HashMap<u64, Ask>,
    pub(super) next_ask: u64,
    pub(super) last_still: f64,
    /// someone is watching live
    pub live: bool,
    pub(super) live_synced: bool,
    pub(super) live_seq: u32,
    pub recordings: u32,
    /// "1280×720", once the encoder said
    pub video: String,
}

impl<O: Out> Rec<O> {
    pub fn new(home_id: &str, camera: &str, settings: CameraSettings, out: O) -> Self {
        let params = Params::default();
        Self {
            out,
            home_id: home_id.into(),
            camera: camera.into(),
            settings,
            power: Power::default(),
            encode: (settings.max_height, settings.fps),
            base: None,
            det: Detector::new(&params),
            grouper: Grouper::new(&params),
            next_det: 0.0,
            turning: 0,
            track: None,
            init: None,
            cur: vec![],
            ring: VecDeque::new(),
            open: None,
            peaks: HashMap::new(),
            next_peak: 0,
            asks: HashMap::new(),
            next_ask: 1,
            last_still: f64::MIN,
            live: false,
            live_synced: false,
            live_seq: 0,
            recordings: 0,
            video: String::new(),
        }
    }

    /// A recording the device was recording when it died (what [`Out::open`] last kept): closed
    /// where its chunks end.
    pub fn recover(&mut self, saved: Option<Recording>) {
        if let Some(mut p) = saved.filter(|p| p.home_id == self.home_id && p.camera == self.camera && p.open) {
            (p.open, p.rev) = (false, p.rev + 1);
            self.record(&p);
        }
        self.out.open(None);
    }

    pub fn eff(&self) -> CameraSettings {
        effective(self.settings, self.power)
    }

    pub const fn is_recording(&self) -> bool {
        self.open.is_some()
    }
}
