//! Opens this device's camera.

use crate::adapters::js::{failure, wait};
use crate::adapters::{js, page};
use crate::models::failure::Failure;
use crate::models::filming::NoCamera;
use domain::CameraSettings;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// This device's camera, open: what it films, until it is let go of.
#[derive(Clone)]
pub(crate) struct Stream(pub(crate) web_sys::MediaStream);

impl Stream {
    /// Open this device's camera (`facing`: "environment" or "user") at this size and rate.
    pub(crate) async fn open(facing: &str, settings: CameraSettings) -> Result<Self, NoCamera> {
        let md = page::window()
            .navigator()
            .media_devices()
            .map_err(|e| NoCamera::Other(failure(e)))?;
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
            .map_err(|e| NoCamera::Other(failure(e)))?;
        match wasm_bindgen_futures::JsFuture::from(asked).await {
            Ok(s) => s.dyn_into().map(Self).map_err(|_| NoCamera::Other(Failure::NoVideo)),
            Err(e) => Err(match js::get(&e, "name").as_string().as_deref() {
                Some("NotAllowedError" | "SecurityError") => NoCamera::Blocked,
                Some("NotFoundError" | "OverconstrainedError") => NoCamera::Missing,
                Some("NotReadableError" | "AbortError") => NoCamera::Busy,
                _ => NoCamera::Other(failure(e)),
            }),
        }
    }
}

/// How many cameras this device has (names and count are known once one is open).
pub(crate) async fn camera_count() -> usize {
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

pub(crate) fn ideal_str(s: &str) -> js_sys::Object {
    let o = js_sys::Object::new();
    js::set(&o, "ideal", s);
    o
}
