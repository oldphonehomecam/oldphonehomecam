//! Something done again and again.

use crate::adapters::page::window;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// Call `f` every `ms` milliseconds until the returned guard is dropped.
pub struct Interval {
    pub(crate) id: i32,
    pub(crate) _f: Closure<dyn FnMut()>,
}

impl Interval {
    pub fn new(ms: i32, f: impl FnMut() + 'static) -> Self {
        let f = Closure::<dyn FnMut()>::new(f);
        let id = window()
            .set_interval_with_callback_and_timeout_and_arguments_0(f.as_ref().unchecked_ref(), ms)
            .expect("setInterval");
        Self { id, _f: f }
    }
}

impl Drop for Interval {
    fn drop(&mut self) {
        window().clear_interval_with_handle(self.id);
    }
}
