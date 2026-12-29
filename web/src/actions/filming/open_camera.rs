//! Opens this device's camera.

use crate::adapters::camera::stream::Stream;
use crate::adapters::storage;
use crate::models::filming::NoCamera;
use domain::CameraSettings;

pub(crate) fn saved_json<T: serde::de::DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_str(&storage::local_get(key)?).ok()
}

/// The lens this device used last: "environment" (back, the default) or "user" (front).
pub fn last_lens() -> String {
    storage::local_get("hc_facing")
        .filter(|f| f == "user")
        .unwrap_or_else(|| "environment".into())
}

/// Open this device's camera (`facing`: "environment" or "user") at the saved size and rate.
pub async fn open_camera(facing: &str) -> Result<Stream, NoCamera> {
    let settings: CameraSettings = saved_json("hc_settings").unwrap_or_default();
    Stream::open(facing, settings).await
}
