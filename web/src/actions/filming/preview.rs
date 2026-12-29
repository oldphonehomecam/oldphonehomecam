//! Shows what the camera sees, before it records.

use crate::actions::filming::open_camera::open_camera;
use crate::actions::filming::this_camera::ThisCamera;
use crate::adapters::camera::permission::when_allowed;
use crate::adapters::camera::stream::camera_count;
use crate::adapters::page::secure_page;
use crate::adapters::storage;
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
                old.close();
            }
            let opened = open_camera(&facing).await;
            if self.viewfinder.asks.try_get_value() != Some(ask) {
                // a later ask took over (or the page is gone)
                if let Ok(s) = &opened {
                    s.close();
                }
                return;
            }
            match opened {
                Ok(s) => {
                    if let Some(v) = self.viewfinder.video.get_untracked() {
                        s.show_in(&v);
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
    let c = *c;
    spawn_local(when_allowed(move || {
        if c.viewfinder.preview.try_get_untracked() == Some(Preview::Opening) {
            c.show();
        }
    }));
}
