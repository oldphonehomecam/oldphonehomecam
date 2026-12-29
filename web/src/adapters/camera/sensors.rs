//! What the browser tells of this device: its battery, and its heat.

use crate::adapters::js::wait_any;
use crate::adapters::{js, page};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// The battery, once the browser told of it.
#[derive(Clone, Default)]
pub(crate) struct Battery(Rc<RefCell<Option<JsValue>>>);

impl Battery {
    /// How full it is, 0 to 1.
    pub(crate) fn level(&self) -> Option<f64> {
        self.0.borrow().as_ref().and_then(|b| js::get(b, "level").as_f64())
    }

    pub(crate) fn charging(&self) -> Option<bool> {
        self.0.borrow().as_ref().and_then(|b| js::get(b, "charging").as_bool())
    }

    /// Ask the browser of it (where it tells: Chrome on Android); `then` once it did.
    pub(crate) fn ask(&self, then: impl FnOnce() + 'static) {
        let nav = page::window().navigator();
        if let Ok(f) = js::get(&nav, "getBattery").dyn_into::<js_sys::Function>()
            && let Ok(p) = f.call0(&nav)
        {
            let battery = self.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(b) = wait_any(p).await {
                    *battery.0.borrow_mut() = Some(b);
                    then();
                }
            });
        }
    }
}

/// The CPU's pressure, followed while kept (the Compute Pressure API, where there is one).
pub(crate) struct Pressure {
    observer: JsValue,
    _f: Closure<dyn FnMut(js_sys::Array)>,
}

impl Pressure {
    /// Follow it: `state` gets each new one ("nominal", "fair", "serious" or "critical"). None if
    /// this browser has no such API.
    pub(crate) fn watch(mut state: impl FnMut(Option<String>) + 'static) -> Option<Self> {
        let ctor: js_sys::Function = js::get(&js_sys::global(), "PressureObserver").dyn_into().ok()?;
        let cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |records: js_sys::Array| {
            let last = records.get(records.length().saturating_sub(1));
            state(js::get(&last, "state").as_string());
        });
        let obs = js_sys::Reflect::construct(&ctor, &js_sys::Array::of1(cb.as_ref())).ok()?;
        let observe: js_sys::Function = js::get(&obs, "observe").dyn_into().ok()?;
        let p = observe.call1(&obs, &"cpu".into()).ok()?;
        // a source this device lacks rejects: nothing to follow then
        wasm_bindgen_futures::spawn_local(async move {
            let _ = wait_any(p).await;
        });
        Some(Self { observer: obs, _f: cb })
    }
}

impl Drop for Pressure {
    fn drop(&mut self) {
        if let Ok(f) = js::get(&self.observer, "disconnect").dyn_into::<js_sys::Function>() {
            let _ = f.call0(&self.observer);
        }
    }
}
