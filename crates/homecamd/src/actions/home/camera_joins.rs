//! A camera asks to join.

use domain::CameraSettings;
use shared::approvals::{approved_key, removed_key};
use shared::clock::now_ms;

use crate::actions::state::this_computer::ThisComputer;

impl ThisComputer {
    /// A camera that proved its key: listed (by `label` the first time), and approved if the
    /// owner did so, or if there is no owner yet to ask. Returns its name, settings, approval.
    /// May this camera ask to join? Not one the owner removed, until a person starts it again
    /// (`asks_again`), which forgets the removal.
    pub(crate) fn may_ask(&self, id: &str, asks_again: bool) -> bool {
        let mut st = self.store.lock().expect("store lock");
        if st.get(&removed_key(id)).ok().flatten().is_none() {
            return true;
        }
        if asks_again {
            let _ = st.delete_key(&removed_key(id));
        }
        asks_again
    }

    pub(crate) fn camera_joins(&self, id: &str, label: &str) -> (String, CameraSettings, bool, bool) {
        let mut st = self.store.lock().expect("store lock");
        let existing = st.camera(&self.home_id, id).ok().flatten();
        let label = if label.trim().is_empty() {
            "Camera"
        } else {
            label.trim()
        };
        let name = existing
            .as_ref()
            .map_or_else(|| label.chars().take(60).collect(), |c| c.name.clone());
        let settings = st
            .upsert_camera(&self.home_id, id, &name, None, Some(now_ms()))
            .map_or_else(|_| CameraSettings::default(), |c| c.settings);
        let approved = st.get(&approved_key(id)).ok().flatten().is_some() || st.get("owner").ok().flatten().is_none();
        if approved {
            let _ = st.set(&approved_key(id), "1");
        }
        drop(st);
        (name, settings, approved, existing.is_none())
    }
}
