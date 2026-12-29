//! This device's battery and heat.

use crate::actions::filming::state::Shared;
use crate::adapters::camera::sensors::{Battery, Pressure};
use crate::adapters::interval::Interval;
use domain::Power;
use std::cell::Cell;
use std::rc::Rc;

/// Battery (where the browser tells: Chrome on Android) and heat (the Compute Pressure API,
/// where there is one), checked every 10 s. On battery or hot the camera saves power.
pub(crate) struct Sensors {
    // dropped first: it stops following the pressure before the checks stop
    pub(crate) _pressure: Option<Pressure>,
    pub(crate) _tick: Interval,
}

impl Sensors {
    pub(crate) fn start(me: &Shared) -> Self {
        let battery = Battery::default();
        let hot = Rc::new(Cell::new(false));
        let check = {
            let (me, battery, hot) = (me.clone(), battery.clone(), hot.clone());
            Rc::new(move || {
                if me.borrow().stopped {
                    return;
                }
                let level = battery.level().map(|l| (l * 100.0).round().clamp(0.0, 100.0) as u8);
                let charging = battery.charging();
                let p = Power {
                    battery: level,
                    charging,
                    hot: hot.get(),
                    saver: charging == Some(false) || hot.get(),
                };
                me.borrow_mut().set_power(p);
            })
        };
        let asked = check.clone();
        battery.ask(move || asked());
        Self {
            _pressure: watch_pressure(hot),
            _tick: Interval::new(10_000, move || check()),
        }
    }
}

/// Follow the CPU's pressure ("serious" or "critical" counts as hot), if this browser has the API.
pub(crate) fn watch_pressure(hot: Rc<Cell<bool>>) -> Option<Pressure> {
    Pressure::watch(move |state| hot.set(matches!(state.as_deref(), Some("serious" | "critical"))))
}
