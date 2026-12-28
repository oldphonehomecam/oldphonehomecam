//! The home with its cameras, and how it is doing.

use domain::{CameraHealth, Health, HomeInfo, Kind};
use shared::approvals::approved;
use shared::clock::now_ms;

use crate::actions::state::this_computer::ThisComputer;

impl ThisComputer {
    pub(crate) fn home_info(&self) -> HomeInfo {
        let online: Vec<String> = self.cameras.lock().expect("cameras lock").keys().cloned().collect();
        let st = self.store.lock().expect("store lock");
        let mut cameras = st.cameras(&self.home_id).unwrap_or_default();
        let recognises = crate::adapters::programs::recognition().is_some();
        // a camera is online while connected; a Wi-Fi camera's recorder always is, so there it counts
        // whether the camera gives video
        for c in &mut cameras {
            c.online = online.contains(&c.id) && self.wifi.trouble(&c.id).is_none();
            c.pending = !approved(&st, &c.id);
            c.talks = c.online && self.voices.can(&c.id);
            c.recognises = recognises;
        }
        drop(st);
        HomeInfo {
            id: self.home_id.clone(),
            name: self.home_name(),
            tz: self.home_tz(),
            cameras,
            codecs: self.codecs(),
            retention: self.retention(),
            cloud: self.has_cloud(),
            hour12: self.hour12(),
        }
    }

    /// How the home is doing (the health page).
    pub(crate) fn health(&self) -> Health {
        let computers = self.computers();
        let cameras = self.home_info().cameras;
        let power = self.power.lock().expect("power lock").clone();
        let st = self.store.lock().expect("store lock");
        let span = |camera: Option<&str>, kind| st.span(&self.home_id, camera, kind).unwrap_or_default();
        let cameras = cameras
            .into_iter()
            .map(|c| CameraHealth {
                last_recording: span(Some(&c.id), Kind::Recording).1,
                last_still: span(Some(&c.id), Kind::Still).1,
                power: power.get(&c.id).copied(),
                retired: c.settings.retired,
                id: c.id,
                name: c.name,
                online: c.online,
                pending: c.pending,
                seen: c.seen,
            })
            .collect();
        Health {
            at: now_ms(),
            computer_online: true,
            computer_started: self.started,
            disk: shared::disk_floor::disk(&st, &self.home_id),
            cloud_disk: None,
            cloud_linked: self.has_cloud().then(|| self.link.lock().expect("link lock").is_some()),
            unsent: if self.has_cloud() {
                st.unforwarded_count().unwrap_or(0)
            } else {
                0
            },
            cameras,
            lan: self.lan_urls(),
            computers,
        }
    }
}
