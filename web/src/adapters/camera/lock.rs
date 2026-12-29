//! One camera page at a time in a browser.

use crate::adapters::js::failure;
use crate::adapters::{js, page};
use crate::models::failure::Failure;
use crate::models::res::Res;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// Hold this browser's camera lock (one camera page at a time: they would share one key).
/// `Ok(None)` if another tab has it.
pub(crate) async fn camera_lock() -> Res<Option<Lock>> {
    let locks = js::get(&page::window().navigator(), "locks");
    if locks.is_undefined() {
        return Ok(Some(Lock(js_sys::Function::new_no_args(""))));
    }
    let (tx, rx) = futures::channel::oneshot::channel::<Option<js_sys::Function>>();
    let cb = Closure::once_into_js(move |lock: JsValue| -> JsValue {
        if lock.is_null() {
            let _ = tx.send(None);
            return JsValue::UNDEFINED;
        }
        let mut release = None;
        let held = js_sys::Promise::new(&mut |resolve, _| release = Some(resolve));
        let _ = tx.send(release);
        held.into()
    });
    let opts = js_sys::Object::new();
    js::set(&opts, "ifAvailable", true);
    let request: js_sys::Function = js::get(&locks, "request").unchecked_into();
    request
        .call3(&locks, &"homecam-camera".into(), &opts, &cb)
        .map_err(failure)?;
    rx.await
        .map(|f| f.map(Lock))
        .map_err(|_| Failure::Browser("the camera lock was dropped".into()))
}

/// The camera lock, held: [`Lock::release`] lets go of it.
#[derive(Clone)]
pub(crate) struct Lock(js_sys::Function);

impl Lock {
    pub(crate) fn release(&self) {
        let _ = self.0.call0(&JsValue::NULL);
    }
}

/// Lets go of the camera lock when dropped, if still holding it.
pub(crate) struct Release(pub(crate) Option<Lock>);

impl Drop for Release {
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            f.release();
        }
    }
}
