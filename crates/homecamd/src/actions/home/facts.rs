//! What the home computer knows of its home: names, time, where video is kept.

use domain::{CameraSettings, Retention, StoragePlaces};
use shared::home_time;

use crate::actions::home::this_computer::ThisComputer;
use crate::actions::page::login::LAN_LOGIN;
use crate::config::time_zone::local_tz;

impl ThisComputer {
    pub(crate) fn get(&self, key: &str) -> Option<String> {
        self.store.lock().expect("store lock").get(key).ok().flatten()
    }

    /// Where the home's video is kept (the owner's storage setting).
    pub(crate) fn retention(&self) -> Retention {
        self.get("retention")
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }

    /// Where one camera's video is kept.
    pub(crate) fn places(&self, camera: &str) -> StoragePlaces {
        let settings = self
            .store
            .lock()
            .expect("store lock")
            .camera(&self.home_id, camera)
            .ok()
            .flatten()
            .map_or_else(CameraSettings::default, |c| c.settings);
        self.retention().places_for(&settings)
    }

    pub(crate) fn has_cloud(&self) -> bool {
        self.cloud.lock().expect("cloud lock").is_some()
    }

    pub(crate) fn home_name(&self) -> String {
        self.get("home_name").unwrap_or_else(|| self.home_id.clone())
    }

    /// The home's timezone: as the server set it, else this machine's.
    pub(crate) fn home_tz(&self) -> String {
        self.get("home_tz").or_else(local_tz).unwrap_or_default()
    }

    pub(crate) fn hour12(&self) -> bool {
        home_time::hour12(&self.store.lock().expect("store lock"))
    }

    /// The owner's password verifier, from the server; a new password ends the LAN logins of
    /// the old one.
    pub(crate) fn set_owner(&self, verifier: &str) {
        let mut st = self.store.lock().expect("store lock");
        if st.get("owner").ok().flatten().as_deref() != Some(verifier) {
            for (k, _) in st.get_prefix(LAN_LOGIN).unwrap_or_default() {
                let _ = st.delete_key(&k);
            }
        }
        let _ = st.set("owner", verifier);
    }

    /// The home's name, timezone and clock, as the server has them.
    pub(crate) fn set_home(&self, name: &str, tz: &str, hour12: bool) {
        let mut st = self.store.lock().expect("store lock");
        let _ = st.set("home_name", name);
        let _ = st.set("home_tz", tz);
        let _ = st.set(home_time::HOUR12, if hour12 { "1" } else { "0" });
    }
}
