//! A running camera.

use crate::actions::filming::sensors::Sensors;
use crate::actions::filming::state::Shared;
use crate::adapters::interval::Interval;
use crate::adapters::{js, page};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::MediaStreamTrack;

/// Everything a running camera holds; dropping it stops the camera.
pub struct Running {
    pub(crate) _tick: Option<Interval>,
    pub(crate) _watchdog: Interval,
    pub(crate) _sensors: Sensors,
    pub(crate) stream: web_sys::MediaStream,
    pub(crate) me: Shared,
    pub(crate) wake: Rc<RefCell<Option<JsValue>>>,
    pub(crate) on_visible: Closure<dyn FnMut()>,
    pub(crate) _on_ended: Closure<dyn FnMut()>,
    pub(crate) release: js_sys::Function,
}

impl Drop for Running {
    fn drop(&mut self) {
        let mut st = self.me.borrow_mut();
        st.stop();
        if let Some(e) = st.enc.take() {
            let _ = e.encoder.close();
        }
        drop(st);
        for t in self.stream.get_tracks() {
            let t: MediaStreamTrack = t.unchecked_into();
            t.set_onended(None);
            t.stop();
        }
        let _ = page::window().document().map(|d| {
            d.remove_event_listener_with_callback("visibilitychange", self.on_visible.as_ref().unchecked_ref())
        });
        if let Some(w) = self.wake.borrow_mut().take()
            && let Ok(f) = js::get(&w, "release").dyn_into::<js_sys::Function>()
        {
            let _ = f.call0(&w);
        }
        let _ = self.release.call0(&JsValue::NULL);
    }
}
