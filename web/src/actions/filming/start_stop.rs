//! Turns this device's camera on and off.

use crate::actions::filming::left_camera::{LEFT, ON, set_runs, tab_storage};
use crate::actions::filming::open_camera::open_camera;
use crate::actions::filming::start_error::StartError;
use crate::actions::filming::start_filming::start_filming;
use crate::actions::filming::this_camera::ThisCamera;
use crate::adapters::page::focus_soon;
use crate::adapters::storage;
use crate::locales::{fill, w};
use crate::models::camera_page::{OffNote, Preview};
use leptos::prelude::*;
use leptos::task::spawn_local;

/// The longest camera name (as the camera's settings).
pub(crate) const MAX_NAME: usize = 60;

impl ThisCamera {
    /// The camera was on when this page went away (a reload, the browser closed or crashed), not
    /// turned off here: turn it on again, once, so it doesn't stay off unnoticed, and the videos it
    /// held go out.
    pub(crate) fn resume(self) {
        if self.resumed.get_value()
            || self.on.get_untracked()
            || self.starting.get_untracked()
            || storage::local_get(ON).as_deref() != Some("1")
        {
            return;
        }
        self.resumed.set_value(true);
        self.start(false);
    }

    /// On or off, for this page, the top bar and the page this one is left for.
    pub(crate) fn turned(self, on: bool) {
        self.on.set(on);
        set_runs(on);
        if let Some(s) = tab_storage() {
            let _ = match self.home.get_untracked().filter(|_| on) {
                Some(h) => s.set_item(LEFT, &format!("/camera?home_id={}", h.id)),
                None => s.remove_item(LEFT),
            };
        }
    }

    /// "Start camera": check the name, then start. `by_person`: pressed, not turned back on.
    pub(crate) fn start(self, by_person: bool) {
        let (Some(home_id), Some(video)) = (self.home.get_untracked(), self.video.get_untracked()) else {
            return;
        };
        if self.starting.get_untracked() {
            return;
        }
        let n = self.name.get_untracked().trim().to_string();
        self.start_err.set(None);
        if n.is_empty() || n.chars().count() > MAX_NAME {
            self.name_err.set(Some(if n.is_empty() {
                w().camera_page.give_this_camera_a_name
            } else {
                w().camera_page.use_at_most_60_characters
            }));
            focus_soon("#camera-name");
            return;
        }
        self.name_err.set(None);
        storage::local_set("hc_camera_name", &n);
        // turning it back on is for a fresh page only, not after it stops here
        self.resumed.set_value(true);
        self.asked.set_value(by_person);
        self.starting.set(true);
        self.status.reset();
        spawn_local(async move {
            let opened = match self.stream.get_value() {
                Some(st) => Ok(st),
                None => open_camera(&self.lens.get_untracked()).await,
            };
            self.stream.set_value(None);
            match opened {
                Ok(st) => match start_filming(home_id.id, n, video, st, self.status, by_person).await {
                    Ok(r) => {
                        storage::local_set(ON, "1");
                        // the page was left meanwhile
                        if self.running.try_set_value(Some(r)).is_some() {
                            return;
                        }
                        self.off_note.set(None);
                        self.turned(true);
                        self.frame.say(w().camera_page.camera_on, false);
                        focus_soon("#camera-h1");
                    }
                    Err(e) => {
                        self.start_err.set(Some(if matches!(e, StartError::OtherTab) {
                            w().camera_trouble.this_browser_already_runs_a.into()
                        } else {
                            fill(w().camera_trouble.couldnt_start_the_camera_try, &[("e", &e.words())])
                        }));
                        self.show();
                    }
                },
                Err(e) => self.preview.set(Preview::No(e)),
            }
            self.starting.set(false);
        });
    }

    /// The camera is off: let go of it, say why, and show the preview again.
    pub(crate) fn let_go(self, note: OffNote) {
        self.running.set_value(None);
        self.turned(false);
        self.status.reset();
        self.off_note.set(Some(note));
        self.details.set(false);
        self.show();
        focus_soon("#camera-start");
    }

    pub(crate) fn stop(self) {
        storage::local_set(ON, "");
        self.let_go(OffNote::Stopped);
        self.frame.say(w().camera_page.camera_off, false);
    }
}
