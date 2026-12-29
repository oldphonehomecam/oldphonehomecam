//! Keeps the screen on while a camera runs.

use crate::adapters::js::wait_any;
use crate::adapters::{js, page};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// Ask for the screen to stay on (again: browsers let go of it when the page is hidden).
pub(crate) fn keep_screen_on(wake: &Rc<RefCell<Option<JsValue>>>) {
    let wake = wake.clone();
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(w) = wait_any(
            page::window()
                .navigator()
                .wake_lock()
                .request(web_sys::WakeLockType::Screen),
        )
        .await
        {
            *wake.borrow_mut() = Some(w);
        }
    });
}

/// Ask again for the screen to stay on each time the page is seen.
pub(crate) fn screen_on_again(wake: &Rc<RefCell<Option<JsValue>>>) -> Closure<dyn FnMut()> {
    let w = wake.clone();
    let on_visible = Closure::<dyn FnMut()>::new(move || {
        if page::window().document().is_some_and(|d| !d.hidden()) {
            keep_screen_on(&w);
        }
    });
    if let Some(d) = page::window().document() {
        let _ = d.add_event_listener_with_callback("visibilitychange", on_visible.as_ref().unchecked_ref());
    }
    on_visible
}

/// The screen, kept on while a camera runs.
pub(crate) struct ScreenOn {
    wake: Rc<RefCell<Option<JsValue>>>,
    on_visible: Option<Closure<dyn FnMut()>>,
}

impl ScreenOn {
    /// Ask for the screen to stay on.
    pub(crate) fn keep() -> Self {
        let wake = Rc::new(RefCell::new(None));
        keep_screen_on(&wake);
        Self { wake, on_visible: None }
    }

    /// Ask again each time the page is seen.
    pub(crate) fn again_when_seen(&mut self) {
        self.on_visible = Some(screen_on_again(&self.wake));
    }

    /// The screen may go off again.
    pub(crate) fn let_go(&self) {
        if let Some(on_visible) = &self.on_visible {
            let _ = page::window().document().map(|d| {
                d.remove_event_listener_with_callback("visibilitychange", on_visible.as_ref().unchecked_ref())
            });
        }
        if let Some(w) = self.wake.borrow_mut().take()
            && let Ok(f) = js::get(&w, "release").dyn_into::<js_sys::Function>()
        {
            let _ = f.call0(&w);
        }
    }
}
