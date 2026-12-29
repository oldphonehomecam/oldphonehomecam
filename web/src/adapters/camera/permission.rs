//! Whether the person allows the camera.

use crate::adapters::{js, page};
use wasm_bindgen::JsCast;

/// Each time the person allows the camera from now on, call `allowed` (where the browser tells).
pub(crate) async fn when_allowed(allowed: impl Fn() + 'static) {
    let perms = js::get(&page::window().navigator(), "permissions");
    if perms.is_undefined() {
        return;
    }
    let q = js_sys::Object::new();
    js::set(&q, "name", "camera");
    let query: js_sys::Function = js::get(&perms, "query").unchecked_into();
    let Ok(asked) = query.call1(&perms, &q) else { return };
    let Ok(status) = js::wait_any(asked).await else { return };
    let st = status.clone();
    let changed = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
        if js::get(&st, "state").as_string().as_deref() == Some("granted") {
            allowed();
        }
    });
    js::set(&status, "onchange", changed.as_ref().clone());
    // lives as long as the browser's permission object; does nothing once the page is gone
    changed.forget();
}
