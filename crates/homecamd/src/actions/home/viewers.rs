//! What a browser hears once it is in, and which video all of them can play.

use std::collections::HashSet;

use domain::CameraSettings;
use protocol::Msg;
use shared::clock::now_ms;

use crate::actions::state::this_computer::ThisComputer;

impl ThisComputer {
    /// What a browser connection hears once it is in.
    pub(crate) fn welcome(&self, owner: bool, settings: Option<CameraSettings>) -> Msg {
        Msg::Welcome {
            home_id: self.home_id.clone(),
            home_name: self.home_name(),
            tz: self.home_tz(),
            owner,
            settings,
            codecs: self.codecs(),
            hour12: self.hour12(),
        }
    }

    /// Codec families every viewer seen in the last 30 days can decode (H.264 if none known).
    pub(crate) fn codecs(&self) -> Vec<String> {
        let rows = self
            .store
            .lock()
            .expect("store lock")
            .get_prefix("viewer:")
            .unwrap_or_default();
        let since = now_ms() - 30 * 86_400_000;
        let mut common: Option<HashSet<String>> = None;
        for (_, v) in rows {
            let Ok(j) = serde_json::from_str::<serde_json::Value>(&v) else {
                continue;
            };
            if j["seen"].as_i64().unwrap_or(0) < since {
                continue;
            }
            let set: HashSet<String> = serde_json::from_value(j["codecs"].clone()).unwrap_or_default();
            common = Some(match common {
                None => set,
                Some(c) => c.intersection(&set).cloned().collect(),
            });
        }
        let mut v: Vec<String> = common.unwrap_or_default().into_iter().collect();
        if v.is_empty() {
            v.push("avc1".into());
        }
        v.sort();
        v
    }

    /// Remember what a viewer plays (for the codec choice).
    pub(crate) fn saw_viewer(&self, device: &str, codecs: &[String]) {
        let v = serde_json::json!({ "codecs": codecs, "seen": now_ms() });
        let _ = self
            .store
            .lock()
            .expect("store lock")
            .set(&format!("viewer:{device}"), &v.to_string());
    }
}
