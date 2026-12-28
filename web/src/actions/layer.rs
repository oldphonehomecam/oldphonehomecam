//! What opens over a page (a sheet, a window, a question) adds one step to the history, so that Back,
//! Escape and its own way out all do the same: take it away, and nothing under it. Folds, days and
//! filters aren't layers.

use crate::adapters::page;
use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::JsValue;

/// What closes a layer.
pub(crate) type Closer = Rc<dyn Fn()>;

thread_local! {
    /// the layers open now, the topmost last: its number, and what closes it
    /// (a plain closure: a reactive one could be gone with the part of the page that opened it)
    static OPEN: RefCell<Vec<(u32, Closer)>> = const { RefCell::new(vec![]) };
    static NEXT: RefCell<u32> = const { RefCell::new(0) };
}

/// Listen for Back before anything else does: once, as the app starts.
pub fn listen() {
    let h = window_event_listener(leptos::ev::popstate, |e| {
        let Some((_, close)) = OPEN.with_borrow_mut(Vec::pop) else {
            return;
        };
        // the address under it is the same: nobody else has to know
        e.stop_immediate_propagation();
        close();
    });
    std::mem::forget(h);
}

/// Something open over the page.
#[derive(Clone, Copy)]
pub struct Layer {
    pub(crate) open: RwSignal<bool>,
    pub(crate) number: StoredValue<u32>,
    pub(crate) closed: StoredValue<Option<Callback<()>>>,
}

impl Layer {
    /// Closed at first. When the page that made it goes, it goes with it.
    pub fn new() -> Self {
        let l = Self {
            open: RwSignal::new(false),
            number: StoredValue::new(0),
            closed: StoredValue::new(None),
        };
        on_cleanup(move || {
            if let Some(n) = l.number.try_get_value() {
                OPEN.with_borrow_mut(|o| o.retain(|(m, _)| *m != n));
            }
        });
        l
    }

    /// What to do whenever it closed, however it was closed (where focus goes).
    pub fn on_close(self, f: impl Fn() + Send + Sync + 'static) -> Self {
        self.closed.set_value(Some(Callback::new(move |()| f())));
        self
    }

    pub fn is_open(self) -> bool {
        self.open.get()
    }

    /// The same, asked once.
    pub fn is_open_now(self) -> bool {
        self.open.try_get_untracked() == Some(true)
    }

    pub fn open(self) {
        if self.open.get_untracked() {
            return;
        }
        let n = NEXT.with_borrow_mut(|n| {
            *n += 1;
            *n
        });
        self.number.set_value(n);
        OPEN.with_borrow_mut(|o| {
            o.push((
                n,
                Rc::new(move || {
                    self.open.try_set(false);
                    if let Some(f) = self.closed.try_get_value().flatten() {
                        f.try_run(());
                    }
                }),
            ));
        });
        let href = page::window().location().href().unwrap_or_default();
        let _ = page::window()
            .history()
            .and_then(|h| h.push_state_with_url(&JsValue::NULL, "", Some(&href)));
        self.open.set(true);
    }

    /// Its own way out (✕, "Keep it", Escape): the same as Back.
    pub fn close(self) {
        if self.open.get_untracked()
            && OPEN.with_borrow(|o| o.iter().any(|(n, _)| Some(*n) == self.number.try_get_value()))
        {
            let _ = page::window().history().and_then(|h| h.back());
        } else {
            self.open.try_set(false);
        }
    }
}
