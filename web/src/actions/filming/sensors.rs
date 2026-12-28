//! This device's battery and heat.

use crate::actions::filming::state::Shared;
use crate::adapters::interval::Interval;
use crate::adapters::js::wait_any;
use crate::adapters::{js, page};
use domain::Power;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// Battery (where the browser tells: Chrome on Android) and heat (the Compute Pressure API,
/// where there is one), checked every 10 s. On battery or hot the camera saves power.
pub(crate) struct Sensors {
    pub(crate) _tick: Interval,
    pub(crate) pressure: Option<Pressure>,
}

impl Sensors {
    pub(crate) fn start(me: &Shared) -> Self {
        let battery: Rc<RefCell<Option<JsValue>>> = Rc::default();
        let hot = Rc::new(Cell::new(false));
        let check = {
            let (me, battery, hot) = (me.clone(), battery.clone(), hot.clone());
            Rc::new(move || {
                if me.borrow().stopped {
                    return;
                }
                let b = battery.borrow();
                let level = b
                    .as_ref()
                    .and_then(|b| js::get(b, "level").as_f64())
                    .map(|l| (l * 100.0).round().clamp(0.0, 100.0) as u8);
                let charging = b.as_ref().and_then(|b| js::get(b, "charging").as_bool());
                let p = Power {
                    battery: level,
                    charging,
                    hot: hot.get(),
                    saver: charging == Some(false) || hot.get(),
                };
                me.borrow_mut().set_power(p);
            })
        };
        let nav = page::window().navigator();
        if let Ok(f) = js::get(&nav, "getBattery").dyn_into::<js_sys::Function>()
            && let Ok(p) = f.call0(&nav)
        {
            let (battery, check) = (battery, check.clone());
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(b) = wait_any(p).await {
                    *battery.borrow_mut() = Some(b);
                    check();
                }
            });
        }
        Self {
            pressure: watch_pressure(hot),
            _tick: Interval::new(10_000, move || check()),
        }
    }
}

impl Drop for Sensors {
    fn drop(&mut self) {
        if let Some((obs, _)) = &self.pressure
            && let Ok(f) = js::get(obs, "disconnect").dyn_into::<js_sys::Function>()
        {
            let _ = f.call0(obs);
        }
    }
}

/// The pressure observer and its callback (kept alive while the camera runs).
pub(crate) type Pressure = (JsValue, Closure<dyn FnMut(js_sys::Array)>);

/// Follow the CPU's pressure ("serious" or "critical" counts as hot): the observer and its
/// callback, if this browser has the API.
pub(crate) fn watch_pressure(hot: Rc<Cell<bool>>) -> Option<Pressure> {
    let ctor: js_sys::Function = js::get(&js_sys::global(), "PressureObserver").dyn_into().ok()?;
    let cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |records: js_sys::Array| {
        let last = records.get(records.length().saturating_sub(1));
        hot.set(matches!(
            js::get(&last, "state").as_string().as_deref(),
            Some("serious" | "critical")
        ));
    });
    let obs = js_sys::Reflect::construct(&ctor, &js_sys::Array::of1(cb.as_ref())).ok()?;
    let observe: js_sys::Function = js::get(&obs, "observe").dyn_into().ok()?;
    let p = observe.call1(&obs, &"cpu".into()).ok()?;
    // a source this device lacks rejects: nothing to follow then
    wasm_bindgen_futures::spawn_local(async move {
        let _ = wait_any(p).await;
    });
    Some((obs, cb))
}
