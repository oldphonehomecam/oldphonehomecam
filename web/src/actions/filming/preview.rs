//! Shows what the camera sees, before it records.

use crate::actions::filming::open_camera::{camera_count, close_camera, open_camera};
use crate::actions::filming::this_camera::ThisCamera;
use crate::adapters::page::secure_page;
use crate::adapters::{js, page, storage};
use crate::models::camera_page::Preview;
use crate::models::filming::NoCamera;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl ThisCamera {
    /// Open the camera for the preview (again).
    pub(crate) fn show(self) {
        let facing = self.lens.get_untracked();
        self.preview.set(Preview::Opening);
        self.slow.set(false);
        self.stuck.set(false);
        let ask = self.asks.get_value().wrapping_add(1);
        self.asks.set_value(ask);
        let still = move || {
            self.asks.try_get_value() == Some(ask) && self.preview.try_get_untracked() == Some(Preview::Opening)
        };
        set_timeout(move || self.slow.set(still()), std::time::Duration::from_secs(1));
        set_timeout(move || self.stuck.set(still()), std::time::Duration::from_secs(10));
        if !secure_page() {
            self.preview.set(Preview::No(NoCamera::Insecure));
            return;
        }
        spawn_local(async move {
            if let Some(old) = self.stream.get_value() {
                close_camera(&old);
            }
            let opened = open_camera(&facing).await;
            if self.asks.try_get_value() != Some(ask) {
                // a later ask took over (or the page is gone)
                if let Ok(s) = &opened {
                    close_camera(s);
                }
                return;
            }
            match opened {
                Ok(s) => {
                    if let Some(v) = self.video.get_untracked() {
                        v.set_src_object(Some(&s));
                    }
                    self.stream.set_value(Some(s));
                    self.preview.set(Preview::Showing);
                    self.lenses.set(camera_count().await);
                }
                Err(e) => self.preview.set(Preview::No(e)),
            }
        });
    }

    pub(crate) fn switch(self) {
        let other = if self.lens.get_untracked() == "user" {
            "environment"
        } else {
            "user"
        };
        storage::local_set("hc_facing", other);
        self.lens.set(other.into());
        self.show();
    }
}

/// When the camera is allowed while the page still waits for it, ask again: Chrome on Linux can
/// leave the first ask unanswered after Allow (seen 2026-12-15; a reload opened it at once).
pub(crate) fn retry_when_allowed(c: &ThisCamera) {
    use wasm_bindgen::JsCast;
    let c = *c;
    spawn_local(async move {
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
            if js::get(&st, "state").as_string().as_deref() == Some("granted")
                && c.preview.try_get_untracked() == Some(Preview::Opening)
            {
                c.show();
            }
        });
        js::set(&status, "onchange", changed.as_ref().clone());
        // lives as long as the browser's permission object; does nothing once the page is gone
        changed.forget();
    });
}
