//! A native camera, from its start to its stop.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use domain::{CameraSettings, Recording};

use crate::actions::link::run::run;
use crate::actions::shared::Shared;
use crate::adapters::device::NativeOut;
use crate::adapters::files::key::DeviceKey;
use crate::adapters::files::outbox::Outbox;
use crate::adapters::speaker::Heard;
use crate::models::link_state::LinkState;
use crate::services::recording::state::Rec;

/// A native camera. The app feeds it: gray frames ([`Camera::gray`]), the encoder's H.264
/// ([`Camera::config`], [`Camera::sample`]), the JPEGs it asked for ([`Camera::jpeg`]) and the
/// battery and heat ([`Camera::power`]); it reads [`Camera::status`] for its screen and for the
/// encoder size and rate to run.
pub struct Camera {
    pub(super) sh: Arc<Shared>,
    pub(super) link: Option<JoinHandle<()>>,
}

/// This device's camera id (made with its key the first time).
pub fn camera_id(dir: &Path) -> Result<String, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    Ok(DeviceKey::load(&dir.join("camera.key"))?.id)
}

impl Camera {
    /// Start recording into `dir` (the app's private folder) for home `home_id`, sending to the
    /// home computer at `computer` (`http://host:port`, or several, space-separated: tried in turn).
    /// `talks`: it has a speaker, and a thread that plays what [`Camera::voice`] gives.
    pub fn start(dir: &Path, computer: &str, home_id: &str, name: &str, talks: bool) -> Result<Self, String> {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let key = DeviceKey::load(&dir.join("camera.key"))?;
        let settings: CameraSettings = std::fs::read(dir.join("settings.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let outbox = Arc::new(Outbox::open(
            dir.join("outbox").join(home_id).join(&key.id),
            home_id,
            &key.id,
        )?);
        let open_file = dir.join("open.json");
        let saved: Option<Recording> = std::fs::read(&open_file)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok());
        let out = NativeOut {
            outbox: outbox.clone(),
            open_file,
            live: None,
            failed: None,
        };
        let mut rec = Rec::new(home_id, &key.id, settings, out);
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
            link: Mutex::new((LinkState::default(), 0, 0)),
            encrypted: AtomicBool::new(false),
            voice: Heard::new(talks),
        });
        sh.outbox_ready();
        let s = sh.clone();
        let link = std::thread::Builder::new()
            .name("homecam-link".into())
            .spawn(move || run(&s))
            .map_err(|e| e.to_string())?;
        Ok(Self { sh, link: Some(link) })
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
