//! The ready-made cameras this computer records, with their logins. Those stay on this computer:
//! `<store>/wifi-cameras/<camera>/`, readable by its user only. They never go to the server, nor to the
//! home's other computers.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use domain::{WifiCamera, WifiTrouble};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::models::rtsp::address;
use crate::models::rtsp::source::Source;

/// The file of one, in its folder.
pub(crate) const FILE: &str = "camera.json";

pub(crate) const MOST: usize = 32;

pub(crate) struct Kept {
    pub(crate) dir: PathBuf,
    pub(crate) source: Source,
    pub(crate) trouble: Option<WifiTrouble>,
    pub(crate) recorder: Option<Recorder>,
}

/// Dropping the sender stops it.
pub(crate) type Recorder = (watch::Sender<()>, JoinHandle<()>);

#[derive(Default)]
pub(crate) struct Wifi {
    pub(crate) dir: PathBuf,
    /// by camera id
    pub(crate) kept: Mutex<HashMap<String, Kept>>,
}

impl Wifi {
    /// The ones added before, in the home's folder.
    pub(crate) fn load(store: &Path) -> Self {
        let dir = store.join("wifi-cameras");
        let mut kept = HashMap::new();
        for d in std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
        {
            if !d.join(FILE).exists() {
                continue;
            }
            match Source::load(&d.join(FILE)).and_then(|s| Ok((recorder::camera_id(&d)?, s))) {
                Ok((id, source)) => {
                    kept.insert(
                        id,
                        Kept {
                            dir: d,
                            source,
                            trouble: None,
                            recorder: None,
                        },
                    );
                }
                Err(e) => eprintln!("homecamd: a Wi-Fi camera's settings: {e}"),
            }
        }
        Self {
            dir,
            kept: Mutex::new(kept),
        }
    }

    /// What's wrong with a camera, if it's one of these and gives no video.
    pub(crate) fn trouble(&self, camera: &str) -> Option<WifiTrouble> {
        self.kept.lock().expect("wifi lock").get(camera)?.trouble
    }

    pub(crate) fn list(&self) -> Vec<WifiCamera> {
        let kept = self.kept.lock().expect("wifi lock");
        kept.iter()
            .map(|(id, k)| WifiCamera {
                camera: id.clone(),
                address: address::parts(&k.source.view).map_or_default(|p| p.0.to_string()),
                view: k.source.view.clone(),
                size: k.source.size,
                login_name: k.source.login.login_name.clone(),
                trouble: k.trouble,
            })
            .collect()
    }

    /// The owner removed it: no recorder, and no login kept.
    pub(crate) async fn remove(&self, camera: &str) {
        let Some(k) = self.kept.lock().expect("wifi lock").remove(camera) else {
            return;
        };
        // at once: a crash meanwhile must not bring it back
        let _ = std::fs::remove_file(k.dir.join(FILE));
        stop(k.recorder).await;
        // its own folder, made by `keep`
        if k.dir.parent() == Some(&self.dir) {
            let _ = std::fs::remove_dir_all(&k.dir);
        }
    }
}

pub(crate) async fn stop(recorder: Option<Recorder>) {
    if let Some((tell, done)) = recorder {
        drop(tell);
        let _ = done.await;
    }
}
