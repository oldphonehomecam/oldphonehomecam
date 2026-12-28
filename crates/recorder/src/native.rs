//! The native camera (Android, Linux): the recording with files for its outbox, its key, and
//! a thread for the link to the home computer.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;

use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::Sender;

use domain::{CameraSettings, Ms, Piece, Power, Recording};

use crate::rec::{self, Out};
use crate::voice::{Heard, Voice};
use crate::{key, link, outbox};

/// Live frames waiting for the link, and how many bytes they are.
#[derive(Clone)]
pub(crate) struct LiveTx {
    pub tx: Sender<Vec<u8>>,
    pub queued: Arc<AtomicUsize>,
}

/// The recording's device on Android and Linux: the outbox in files, the open recording in a file,
/// live frames to the link's thread.
pub(crate) struct NativeOut {
    outbox: Arc<outbox::Outbox>,
    open_file: PathBuf,
    pub live: Option<LiveTx>,
    /// why it stopped by itself, or a storage error
    pub failed: String,
}

impl Out for NativeOut {
    fn put(&mut self, p: &Piece, bytes: &[u8]) {
        if let Err(e) = self.outbox.put(p, bytes) {
            self.failed = format!("storage: {e}");
        }
    }

    fn remove(&mut self, p: &Piece) {
        self.outbox.remove(p);
    }

    fn open(&mut self, rec: Option<&Recording>) {
        let _ = match rec {
            Some(r) => std::fs::write(&self.open_file, serde_json::to_vec(r).unwrap_or_default()),
            None => std::fs::remove_file(&self.open_file),
        };
    }

    fn live(&mut self, frame: Vec<u8>) {
        if let Some(l) = &self.live {
            l.queued.fetch_add(frame.len(), Ordering::Relaxed);
            let _ = l.tx.send(frame);
        }
    }

    fn live_backlog(&self) -> usize {
        self.live.as_ref().map_or(0, |l| l.queued.load(Ordering::Relaxed))
    }

    fn now_ms(&self) -> Ms {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as Ms)
    }
}

/// What the camera and its link share.
pub(crate) struct Shared {
    pub(crate) rec: Mutex<rec::Rec<NativeOut>>,
    pub(crate) outbox: Arc<outbox::Outbox>,
    pub(crate) key: key::DeviceKey,
    pub(crate) computer: Mutex<String>,
    pub(crate) name: String,
    pub(crate) dir: PathBuf,
    pub(crate) stop: AtomicBool,
    /// no connection has said hello yet since a person started the camera
    pub(crate) fresh: AtomicBool,
    /// the link's state in words, and the outbox (pieces, bytes)
    pub(crate) link: Mutex<(String, usize, u64)>,
    /// what it sends its home is encrypted (or never leaves this machine)
    pub(crate) encrypted: AtomicBool,
    /// what the owner says, on its way to the speaker
    pub(crate) voice: Heard,
}

impl Shared {
    pub(crate) fn rec(&self) -> MutexGuard<'_, rec::Rec<NativeOut>> {
        self.rec.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(crate) fn set_link(&self, s: &str) {
        self.link.lock().unwrap_or_else(std::sync::PoisonError::into_inner).0 = s.into();
    }

    /// The outbox's ready pieces, counted for the status line.
    pub(crate) fn outbox_ready(&self) -> Vec<Piece> {
        let (ready, total) = self.outbox.ready();
        let mut l = self.link.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        (l.1, l.2) = (ready.len(), total);
        ready
    }
}

/// A native camera. The app feeds it: gray frames ([`Camera::gray`]), the encoder's H.264
/// ([`Camera::config`], [`Camera::sample`]), the JPEGs it asked for ([`Camera::jpeg`]) and the
/// battery and heat ([`Camera::power`]); it reads [`Camera::status`] for its screen and for the
/// encoder size and rate to run.
pub struct Camera {
    sh: Arc<Shared>,
    link: Option<JoinHandle<()>>,
}

/// This device's camera id (made with its key the first time).
pub fn camera_id(dir: &Path) -> Result<String, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    Ok(key::DeviceKey::load(&dir.join("camera.key"))?.id)
}

impl Camera {
    /// Start recording into `dir` (the app's private folder) for home `home_id`, sending to the
    /// home computer at `computer` (`http://host:port`, or several, space-separated: tried in turn).
    /// `talks`: it has a speaker, and a thread that plays what [`Camera::voice`] gives.
    pub fn start(dir: &Path, computer: &str, home_id: &str, name: &str, talks: bool) -> Result<Self, String> {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let key = key::DeviceKey::load(&dir.join("camera.key"))?;
        let settings: CameraSettings = std::fs::read(dir.join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let outbox = Arc::new(outbox::Outbox::open(dir.join("outbox").join(home_id).join(&key.id), home_id, &key.id)?);
        let open_file = dir.join("open.json");
        let saved: Option<Recording> = std::fs::read(&open_file).ok().and_then(|b| serde_json::from_slice(&b).ok());
        let out = NativeOut { outbox: outbox.clone(), open_file, live: None, failed: String::new() };
        let mut rec = rec::Rec::new(home_id, &key.id, settings, out);
        rec.recover(saved);
        let sh = Arc::new(Shared {
            rec: Mutex::new(rec),
            outbox,
            key,
            computer: Mutex::new(computer.into()),
            name: name.into(),
            dir: dir.into(),
            stop: AtomicBool::new(false),
            fresh: AtomicBool::new(true),
            link: Mutex::new((String::new(), 0, 0)),
            encrypted: AtomicBool::new(false),
            voice: Heard::new(talks),
        });
        sh.outbox_ready();
        let s = sh.clone();
        let link = std::thread::Builder::new().name("homecam-link".into()).spawn(move || link::run(&s)).map_err(|e| e.to_string())?;
        Ok(Self { sh, link: Some(link) })
    }

    /// A frame's Y plane at `t_us`. Returns the JPEGs wanted of this frame.
    pub fn gray(&self, t_us: i64, y: &[u8], w: usize, h: usize, stride: usize) -> Vec<u64> {
        self.sh.rec().gray(t_us, y, w, h, stride).into_iter().map(|w| w.id).collect()
    }

    pub fn jpeg(&self, ask: u64, jpeg: Vec<u8>) {
        self.sh.rec().jpeg(ask, jpeg);
    }

    /// The encoder's codec config (SPS and PPS, Annex B): a new encoder of `w`×`h` starts.
    pub fn config(&self, config: &[u8], w: u32, h: u32) {
        let mut r = self.sh.rec();
        if !r.config(config, w, h) {
            r.out.failed = "the video encoder gave no usable H.264 setup".into();
        }
    }

    /// An encoded frame (Annex B).
    pub fn sample(&self, t_us: i64, data: &[u8], key: bool) {
        self.sh.rec().sample_annexb(t_us, data, key);
    }

    /// Battery (percent, if known), charging (if known) and heat: on battery or hot the camera
    /// saves power (see [`Camera::status`]'s `encode`).
    /// The home computer is (also) at these addresses now: tried from the next connection.
    pub fn set_computer(&self, computer: &str) {
        *self.sh.computer.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = computer.into();
    }

    /// The device turned its frames (see [`Rec::turned`]).
    pub fn turned(&self) {
        self.sh.rec().turned();
    }

    pub fn power(&self, battery: Option<u8>, charging: Option<bool>, hot: bool) {
        self.sh.rec().power = Power { battery, charging, hot, saver: charging == Some(false) || hot };
    }

    /// For the screen and the encoder, as JSON: link, recording, live, recordings, video, outbox
    /// (pieces, bytes), encode (height, fps), power, failed (why it stopped by itself), orientation
    /// (how the owner says it stands: up, left, right, down; null: the device's sensor).
    pub fn status(&self) -> String {
        let (link, n, bytes) = self.sh.link.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        let r = self.sh.rec();
        serde_json::json!({
            "camera": r.camera,
            "link": link,
            "encrypted": self.sh.encrypted.load(Ordering::Relaxed),
            "recording": r.is_recording(),
            "live": r.live,
            "recordings": r.recordings,
            "video": r.video,
            "outbox": [n, bytes],
            "encode": [r.encode.0, r.encode.1],
            "power": r.power,
            "failed": r.out.failed,
            "orientation": r.settings.orientation,
        })
        .to_string()
    }

    /// The next thing the owner says, or nothing for up to half a second. Asking again also says
    /// the last one is over: while one plays, others are refused.
    pub fn voice(&self) -> Option<Voice> {
        self.sh.voice.next(std::time::Duration::from_millis(500))
    }

    /// The one [`Camera::voice`] gave plays now, or why it can't.
    pub fn voiced(&self, error: Option<String>) {
        self.sh.voice.answer(error);
    }

    pub fn stop(mut self) {
        self.halt();
    }

    fn halt(&mut self) {
        self.sh.stop.store(true, Ordering::Relaxed);
        self.sh.rec().stop();
        if let Some(h) = self.link.take() {
            let _ = h.join();
        }
    }
}

impl Drop for Camera {
    fn drop(&mut self) {
        self.halt();
    }
}
