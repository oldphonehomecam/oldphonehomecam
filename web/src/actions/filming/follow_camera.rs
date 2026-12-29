//! Follows what happens to the camera while its page is open.

use crate::actions::filming::left_camera::{ON, set_runs};
use crate::actions::filming::pair_link::PAIRED_HOME;
use crate::actions::filming::preview::retry_when_allowed;
use crate::actions::filming::this_camera::ThisCamera;
use crate::adapters::page::set_title;
use crate::adapters::storage;
use crate::locales::w;
use crate::models::camera_page::{OffNote, Preview};
use crate::models::filming::{Conn, Why};
use leptos::prelude::*;

impl ThisCamera {
    /// Follow what happens to the camera while the page is open. `down`: nobody answers.
    pub(crate) fn follow(self, down: RwSignal<bool>) {
        self.open_at_home();
        self.on_by_itself(down);
        retry_when_allowed(&self);
        on_cleanup(move || {
            set_runs(false);
            if let Some(s) = self.viewfinder.stream.try_get_value().flatten() {
                s.close();
            }
        });
        Effect::new(move |_| {
            set_title(if self.on.get() {
                w().page.title_camera_on
            } else {
                w().page.title_camera
            });
        });
        self.say_why_off();
    }

    /// The camera opens once the page knows its home (not on a page that can't record).
    pub(crate) fn open_at_home(self) {
        Effect::new(move |opened: Option<bool>| {
            if opened == Some(true) {
                return true;
            }
            let ready = self.home.get().is_some() && self.viewfinder.video.get().is_some();
            if ready {
                self.show();
            }
            ready
        });
    }

    /// It was on, or just got its login: on by itself, once the camera and the home are there.
    pub(crate) fn on_by_itself(self, down: RwSignal<bool>) {
        Effect::new(move |_| {
            if self.viewfinder.preview.get() != Preview::Showing
                || self.home.get().is_none()
                || !(self.searched.get() || down.get())
            {
                return;
            }
            if self.joining.get() {
                if self.signed_in.get() {
                    self.joining.set(false);
                    self.start(true);
                }
            } else {
                self.resume();
            }
        });
    }

    pub(crate) fn say_why_off(self) {
        // stopped by itself: say why
        Effect::new(move |_| {
            if let Some(why) = self.status.failed.get() {
                // the owner took it out, or it runs elsewhere now: a reload doesn't bring it back
                if matches!(why, Why::Removed | Why::Replaced) {
                    storage::local_set(ON, "");
                    storage::local_set(PAIRED_HOME, "");
                }
                self.let_go(if why == Why::Removed && !self.lan.get_untracked() {
                    OffNote::NotIn { was: true }
                } else {
                    OffNote::Failed(why)
                });
            }
        });
        // the cloud doesn't know this camera: nobody would ever see its videos, so it doesn't go on filming
        Effect::new(move |_| {
            if self.status.conn.get() == Conn::Waiting
                && !self.lan.get_untracked()
                && self.on.get_untracked()
                && !self.asked.get_value()
            {
                storage::local_set(ON, "");
                storage::local_set(PAIRED_HOME, "");
                self.let_go(OffNote::NotIn { was: false });
            }
        });
    }
}
