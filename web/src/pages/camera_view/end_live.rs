//! Why live ends by itself, and how it's started again.

use crate::adapters::clock;
use crate::adapters::store::client::Client;
use crate::locales::{fill, w};
use crate::models::stage::{Mode, Note, note};
use crate::pages::camera_view::blocked::lost_connection;
use crate::pages::camera_view::state::V;
use leptos::prelude::*;

impl V {
    /// Why live can't go on, if it can't: `last`, when something last came; `began`, when it started.
    pub(crate) fn live_trouble(self, c: &Client, opened: bool, last: f64, began: f64, name: &str) -> Option<Note> {
        // a frozen picture must not pass for a quiet room
        let quiet = clock::mono() - last;
        if c.closed.get() {
            Some(lost_connection(w().view.live_comes_back_when_the))
        } else if opened && quiet > 8.0 {
            // our server ends it after half an hour, outside the home
            let long = !self.ctx.lan.get_untracked() && clock::mono() - began > 1_780.0;
            Some(if long {
                note(
                    w().view.live_stops_after_30_minutes,
                    fill(w().view.is_fine, &[("name", &name)]),
                    true,
                )
            } else {
                note(
                    w().view.the_picture_stopped,
                    fill(w().view.nothing_from_for_8_seconds, &[("name", &name)]),
                    true,
                )
            })
        } else if !opened && quiet > 20.0 {
            Some(note(
                fill(w().view.sends_no_live_video, &[("name", &name)]),
                w().view.its_connected_but_nothing_came,
                true,
            ))
        } else {
            None
        }
    }

    pub(crate) fn end_live(self, c: &Client, n: Note) {
        self.stop_live(false);
        if c.closed.get() {
            self.stage.resume.set_value(true);
        } else {
            self.ctx.frame.say(
                fill(w().view.announce_note, &[("title", &n.title), ("detail", &n.line)]),
                true,
            );
        }
        self.stage.note.set(Some(n));
    }

    /// "Watch live": now, whatever day the list showed.
    pub(crate) fn go_live(self) {
        let today = untrack(|| self.d.today());
        if self.d.day.get_untracked() != today {
            self.d.day.set(today);
        }
        self.then.set_value(None);
        self.start_live();
        self.follow_address();
    }

    /// "Try again": the video again, else live.
    pub(crate) fn retry(self) {
        match self.stage.mode.get_untracked() {
            Mode::Past(p) => self.play(p, true),
            _ => self.start_live(),
        }
    }
}
