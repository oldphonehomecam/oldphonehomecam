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
        let facing = self.viewfinder.lens.get_untracked();
        self.viewfinder.preview.set(Preview::Opening);
        self.viewfinder.slow.set(false);
        self.viewfinder.stuck.set(false);
        let ask = self.viewfinder.asks.get_value().wrapping_add(1);
        self.viewfinder.asks.set_value(ask);
        let still = move || {
            self.viewfinder.asks.try_get_value() == Some(ask)
                && self.viewfinder.preview.try_get_untracked() == Some(Preview::Opening)
        };
        set_timeout(
            move || self.viewfinder.slow.set(still()),
            std::time::Duration::from_secs(1),
        );
        set_timeout(
            move || self.viewfinder.stuck.set(still()),
            std::time::Duration::from_secs(10),
        );
        if !secure_page() {
            self.viewfinder.preview.set(Preview::No(NoCamera::Insecure));
            return;
        }
        spawn_local(async move {
            if let Some(old) = self.viewfinder.stream.get_value() {
                close_camera(&old);
            }
            let opened = open_camera(&facing).await;
            if self.viewfinder.asks.try_get_value() != Some(ask) {
                // a later ask took over (or the page is gone)
                if let Ok(s) = &opened {
                    close_camera(s);
                }
                return;
            }
            match opened {
                Ok(s) => {
                    if let Some(v) = self.viewfinder.video.get_untracked() {
                        v.set_src_object(Some(&s));
                    }
                    self.viewfinder.stream.set_value(Some(s));
                    self.viewfinder.preview.set(Preview::Showing);
                    self.viewfinder.lenses.set(camera_count().await);
                }
                Err(e) => self.viewfinder.preview.set(Preview::No(e)),
            }
        });
    }

    pub(crate) fn switch(self) {
        let other = if self.viewfinder.lens.get_untracked() == "user" {
            "environment"
        } else {
            "user"
        };
        storage::local_set("hc_facing", other);
        self.viewfinder.lens.set(other.into());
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
                && c.viewfinder.preview.try_get_untracked() == Some(Preview::Opening)
            {
                c.show();
            }
        });
        js::set(&status, "onchange", changed.as_ref().clone());
        // lives as long as the browser's permission object; does nothing once the page is gone
        changed.forget();
    });
}
