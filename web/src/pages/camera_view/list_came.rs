//! The day's list came: what waited for it goes on the stage.

use crate::adapters::home_clock::DAY;
use crate::locales::w;
use crate::models::day_list::Load;
use crate::models::stage::{Mode, Then, note};
use crate::pages::camera_view::state::V;
use domain::Recording;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl V {
    /// The day's list came, or changed: what waited for it.
    pub(crate) fn list_came(self) {
        if self.d.state.get() != Load::Ready {
            return;
        }
        self.d.all.track();
        let Some(then) = self.then.get_value() else {
            // a video deleted elsewhere leaves the stage
            untrack(|| {
                if let Some(p) = self.video_on()
                    && p.start >= self.d.day.get()
                    && p.start < self.d.day.get() + DAY
                    && self.d.fresh_without(&p)
                {
                    self.halt();
                    self.stage.mode.set(Mode::Idle);
                    self.stage
                        .note
                        .set(Some(note(w().view.this_video_was_deleted, "", false)));
                }
            });
            return;
        };
        untrack(|| {
            let v = match &then {
                Then::Video(id, _) => self
                    .d
                    .of(None)
                    .into_iter()
                    .find(|v| v.p.id == *id && v.p.camera == self.id.get()),
                Then::Newest => self
                    .d
                    .of(Some(&self.id.get()))
                    .into_iter()
                    .next()
                    .or_else(|| self.all.get().then(|| self.d.of(None).into_iter().next()).flatten()),
            };
            match (v, &then) {
                (Some(v), then) => {
                    self.then.set_value(None);
                    self.show_video(v, matches!(then, Then::Video(_, true)));
                }
                // kept from last time, it may lack it: the new list says
                (None, _) if !self.d.read_now() => {}
                (None, Then::Video(..)) => {
                    self.then.set_value(None);
                    self.stage
                        .note
                        .set(Some(note(w().view.this_video_is_gone, w().view.it_was_deleted, false)));
                }
                (None, Then::Newest) => self.then.set_value(None),
            }
        });
    }

    pub(crate) fn picture_of(self, p: &Recording) {
        let (mine, pic) = (self.playback.epoch.get_value(), p.picture.clone());
        spawn_local(async move {
            if let (Some(c), Some(h)) = (self.ctx.client_soon().await, pic) {
                let u = self.ctx.pics.url(&c, &h).await;
                if self.playback.epoch.try_get_value() == Some(mine) {
                    self.stage.poster.try_set(u);
                }
            }
        });
    }
}
