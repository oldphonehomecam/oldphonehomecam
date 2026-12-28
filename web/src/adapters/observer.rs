//! The browser's observers of elements.

use crate::adapters::js::{call, get};
use js_sys::Reflect;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// A browser observer (`IntersectionObserver`, `ResizeObserver`) of some elements, with its
/// callback; it stops when dropped.
pub struct Observer {
    pub(crate) obs: JsValue,
    pub(crate) _f: Closure<dyn FnMut(js_sys::Array)>,
}

impl Observer {
    /// `kind` with `options`, watching `els`; `f` gets the entries.
    pub fn new(
        kind: &str,
        options: &JsValue,
        els: &[&web_sys::Element],
        f: impl FnMut(js_sys::Array) + 'static,
    ) -> Option<Self> {
        let f = Closure::<dyn FnMut(js_sys::Array)>::new(f);
        let ctor = get(&js_sys::global(), kind).dyn_into::<js_sys::Function>().ok()?;
        let obs = Reflect::construct(&ctor, &js_sys::Array::of2(f.as_ref(), options)).ok()?;
        for e in els {
            call(&obs, "observe", e);
        }
        Some(Self { obs, _f: f })
    }
}

impl Drop for Observer {
    fn drop(&mut self) {
        call(&self.obs, "disconnect", &JsValue::UNDEFINED);
    }
}
