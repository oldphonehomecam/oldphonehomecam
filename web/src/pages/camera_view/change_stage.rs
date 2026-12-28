//! The stage starts on something new, or stops.

use crate::adapters::clock;
use crate::locales::w;
use crate::models::stage::Mode;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::collections::HashMap;

impl V {
    /// The stage starts on something new: what it did stops. The new request's number.
    pub(crate) fn reset(self, mode: Mode) -> u32 {
        self.epoch.update_value(|e| *e += 1);
        // something new on the stage: live paused earlier no longer comes back over it
        self.resume.set_value(false);
        self.player.set_value(None);
        self.here.set_value(HashMap::new());
        if self.confirm.is_open_now() {
            self.confirm.close();
        }
        self.note.set(None);
        for s in [self.frame, self.slow, self.ended] {
            s.set(false);
        }
        self.len.set(None);
        self.poster.set(None);
        self.mode.set(mode);
        let mine = self.epoch.get_value();
        spawn_local(async move {
            clock::sleep(1000).await;
            if self.epoch.try_get_value() == Some(mine) {
                self.slow.try_set(true);
            }
        });
        mine
    }

    /// Stop loading and playing; the last frame stays.
    pub(crate) fn halt(self) {
        self.epoch.try_update_value(|e| *e += 1);
        if let Some(v) = self.video.try_get_untracked().flatten() {
            let _ = v.pause();
        }
    }

    pub(crate) fn stop_live(self, by_hand: bool) {
        if self.mode.try_get_untracked() != Some(Mode::Live) {
            return;
        }
        if let (Some(c), Some(id)) = (
            self.ctx.client.try_get_untracked().flatten(),
            self.id.try_get_untracked(),
        ) {
            c.watch(&self.home_id(), &id, None);
        }
        self.halt();
        self.mode.set(Mode::Idle);
        if by_hand {
            self.note.set(None);
            self.ctx.frame.say(w().view.live_stopped, false);
        }
    }
}
