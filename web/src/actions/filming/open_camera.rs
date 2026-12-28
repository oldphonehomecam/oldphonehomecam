//! Opens this device's camera.

use crate::adapters::js::{msg, wait};
use crate::adapters::{js, page, storage};
use crate::locales::w;
use crate::models::filming::NoCamera;
use domain::CameraSettings;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::MediaStreamTrack;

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
pub async fn open_camera(facing: &str) -> Result<web_sys::MediaStream, NoCamera> {
    let settings: CameraSettings = saved_json("hc_settings").unwrap_or_default();
    let md = page::window()
        .navigator()
        .media_devices()
        .map_err(|e| NoCamera::Other(msg(e)))?;
    let c = web_sys::MediaStreamConstraints::new();
    let v = js_sys::Object::new();
    let ideal = |x: f64| {
        let o = js_sys::Object::new();
        js::set(&o, "ideal", x);
        o
    };
    js::set(&v, "height", ideal(f64::from(settings.max_height)));
    js::set(
        &v,
        "width",
        ideal((f64::from(settings.max_height) * 16.0 / 9.0).round()),
    );
    js::set(&v, "frameRate", ideal(f64::from(settings.fps)));
    js::set(&v, "facingMode", ideal_str(facing));
    c.set_video(&v);
    c.set_audio(&JsValue::FALSE);
    let asked = md
        .get_user_media_with_constraints(&c)
        .map_err(|e| NoCamera::Other(msg(e)))?;
    match wasm_bindgen_futures::JsFuture::from(asked).await {
        Ok(s) => s
            .dyn_into()
            .map_err(|_| NoCamera::Other(w().camera.stopped_no_video.into())),
        Err(e) => Err(match js::get(&e, "name").as_string().as_deref() {
            Some("NotAllowedError" | "SecurityError") => NoCamera::Blocked,
            Some("NotFoundError" | "OverconstrainedError") => NoCamera::Missing,
            Some("NotReadableError" | "AbortError") => NoCamera::Busy,
            _ => NoCamera::Other(msg(e)),
        }),
    }
}

/// How many cameras this device has (names and count are known once one is open).
pub async fn camera_count() -> usize {
    let Ok(p) = page::window()
        .navigator()
        .media_devices()
        .and_then(|m| m.enumerate_devices())
    else {
        return 0;
    };
    let Ok(list) = wait::<js_sys::Array>(p).await else {
        return 0;
    };
    list.iter()
        .filter(|d| js::get(d, "kind").as_string().as_deref() == Some("videoinput"))
        .count()
}

/// Let go of a camera stream.
pub fn close_camera(stream: &web_sys::MediaStream) {
    for t in stream.get_tracks() {
        t.unchecked_into::<MediaStreamTrack>().stop();
    }
}

pub(crate) fn ideal_str(s: &str) -> js_sys::Object {
    let o = js_sys::Object::new();
    js::set(&o, "ideal", s);
    o
}
