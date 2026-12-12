//! camcore: a camera outside the browser (the Android app). It records exactly like the web
//! camera (web/src/camera.rs): periods with movement at full quality with pre-roll, a picture of
//! each period's peak, stills between periods, live video on request; keeps pieces in an outbox
//! on disk; and sends them to the home's agent.
//!
//! The host app feeds it: gray frames ([`Camera::gray`]), the encoder's H.264
//! ([`Camera::config`], [`Camera::sample`]), the JPEGs it asked for ([`Camera::jpeg`]) and the
//! battery and heat ([`Camera::power`]); it reads [`Camera::status`] for its screen and for the
//! encoder size and rate to run.

mod key;
mod link;
mod outbox;
mod rec;

#[cfg(target_os = "android")]
mod android;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;

use proto::{CameraSettings, Power};

pub use link::discover;

/// What the camera and its link share.
pub(crate) struct Shared {
    rec: Mutex<rec::Rec>,
    outbox: Arc<outbox::Outbox>,
    key: key::DeviceKey,
    agent: String,
    name: String,
    dir: PathBuf,
    stop: AtomicBool,
    /// the link's state in words, and the outbox (pieces, bytes)
    link: Mutex<(String, usize, u64)>,
}

impl Shared {
    fn rec(&self) -> MutexGuard<'_, rec::Rec> {
        self.rec.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn set_link(&self, s: &str) {
        self.link.lock().unwrap_or_else(|e| e.into_inner()).0 = s.into();
    }

    fn set_outbox(&self, n: usize, bytes: u64) {
        let mut l = self.link.lock().unwrap_or_else(|e| e.into_inner());
        (l.1, l.2) = (n, bytes);
    }
}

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
    /// Start recording into `dir` (the app's private folder) for home `site`, sending to the
    /// agent at `agent` (`http://host:port`).
    pub fn start(dir: &Path, agent: &str, site: &str, name: &str) -> Result<Camera, String> {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let key = key::DeviceKey::load(&dir.join("camera.key"))?;
        let settings: CameraSettings = std::fs::read(dir.join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let outbox = Arc::new(outbox::Outbox::open(dir.join("outbox").join(site).join(&key.id), site, &key.id)?);
        let rec = rec::Rec::new(site, &key.id, settings, outbox.clone(), dir.join("open.json"));
        let sh = Arc::new(Shared {
            rec: Mutex::new(rec),
            outbox,
            key,
            agent: agent.into(),
            name: name.into(),
            dir: dir.into(),
            stop: AtomicBool::new(false),
            link: Mutex::new((String::new(), 0, 0)),
        });
        let (ready, total) = sh.outbox.ready();
        sh.set_outbox(ready.len(), total);
        let s = sh.clone();
        let link = std::thread::Builder::new().name("homecam-link".into()).spawn(move || link::run(s)).map_err(|e| e.to_string())?;
        Ok(Camera { sh, link: Some(link) })
    }

    /// A frame's Y plane at `t_us`. Returns the JPEGs wanted of this frame.
    pub fn gray(&self, t_us: i64, y: &[u8], w: usize, h: usize, stride: usize) -> Vec<u64> {
        self.sh.rec().gray(t_us, y, w, h, stride)
    }

    pub fn jpeg(&self, ask: u64, jpeg: Vec<u8>) {
        self.sh.rec().jpeg(ask, jpeg);
    }

    /// The encoder's codec config (SPS and PPS, Annex B): a new encoder of `w`×`h` starts.
    pub fn config(&self, config: &[u8], w: u32, h: u32) {
        self.sh.rec().config(config, w, h);
    }

    /// An encoded frame (Annex B).
    pub fn sample(&self, t_us: i64, data: &[u8], key: bool) {
        self.sh.rec().sample(t_us, data, key);
    }

    /// Battery (percent, if known), charging (if known) and heat: on battery or hot the camera
    /// saves power (see [`Camera::status`]'s `encode`).
    pub fn power(&self, battery: Option<u8>, charging: Option<bool>, hot: bool) {
        self.sh.rec().power = Power { battery, charging, hot, saver: charging == Some(false) || hot };
    }

    /// For the screen and the encoder, as JSON: link, recording, live, periods, video, outbox
    /// (pieces, bytes), encode (height, fps), power, failed (why it stopped by itself).
    pub fn status(&self) -> String {
        let (link, n, bytes) = self.sh.link.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let r = self.sh.rec();
        serde_json::json!({
            "camera": r.camera,
            "link": link,
            "recording": r.recording(),
            "live": r.live.is_some(),
            "periods": r.periods,
            "video": r.video,
            "outbox": [n, bytes],
            "encode": [r.encode.0, r.encode.1],
            "power": r.power,
            "failed": r.failed,
        })
        .to_string()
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
