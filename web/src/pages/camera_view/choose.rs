//! Another camera, day or video on the stage.

use crate::adapters::page::focus_soon;
use crate::models::stage::{Mode, Then};
use crate::pages::camera_view::state::V;
use domain::Ms;
use leptos::prelude::*;

impl V {
    /// Another day: live ends, and that day's newest video of the camera waits on the stage. Today:
    /// live.
    pub(crate) fn set_day(self, to: Ms) {
        let today = untrack(|| self.d.today());
        let to = to.min(today);
        if to == self.d.day.get_untracked() {
            return;
        }
        self.stop_live(false);
        self.halt();
        self.reset(Mode::Idle);
        self.d.day.set(to);
        if to == today && self.can_live(true) {
            self.start_live();
        } else if to != today {
            self.then.set_value(Some(Then::Newest));
        }
        self.follow_address();
        focus_soon(".camera-view .week [aria-current]");
    }

    /// A camera of the row, or all of them. A camera takes the stage; all only changes the list.
    pub(crate) fn choose(self, camera: Option<String>) {
        let Some(camera) = camera else {
            self.all.set(true);
            return self.follow_address();
        };
        self.all.set(false);
        if self.id.get_untracked() != camera {
            self.turn_to(&camera);
            self.halt();
            self.reset(Mode::Idle);
            if untrack(|| self.d.is_today()) {
                if self.can_live(true) {
                    self.start_live();
                }
            } else {
                self.then.set_value(Some(Then::Newest));
                untrack(|| self.list_came());
            }
        }
        self.follow_address();
    }
}
