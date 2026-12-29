//! When live can't be watched, and what the picture says then.

use crate::actions::checks::camera_offline::offline_words;
use crate::actions::homes::plan::plan_ended;
use crate::actions::state::computer_offline::computer_offline;
use crate::actions::wording::times::since;
use crate::adapters::page::visible;
use crate::adapters::{android, js, page};
use crate::locales::{fill, w};
use crate::models::stage::{Note, note};
use crate::pages::camera_view::state::V;
use leptos::prelude::*;

/// What waits for the connection.
pub(crate) fn lost_connection(line: &str) -> Note {
    Note {
        connection_lost: true,
        ..note(w().view.not_connected, line, false)
    }
}

/// The browser asks to save data.
pub(crate) fn save_data() -> bool {
    js::get(&js::get(&page::window().navigator(), "connection"), "saveData").as_bool() == Some(true)
}

impl V {
    /// When live can't be watched now, said on the picture: what, and what to do.
    pub(crate) fn blocked(self) -> Option<Note> {
        let name = self.name.get();
        let Some((online, retired, seen)) = self
            .camera
            .with(|c| c.as_ref().map(|c| (c.online, c.settings.retired, c.seen)))
        else {
            return Some(note(fill(w().view.was_removed, &[("name", &name)]), "", false));
        };
        let tz = self.tz();
        if self.ctx.starting.get() {
            Some(note(w().view.connecting, "", false))
        } else if !self.ctx.connected.get() {
            Some(lost_connection(w().view.live_when_connected))
        } else if plan_ended(self.ctx).is_some() {
            Some(note(
                if android::in_app() {
                    w().view.live_off_account
                } else {
                    w().view.live_off_plan_ended
                },
                w().view.videos_below_play,
                false,
            ))
        } else if self.ctx.quota_hit.get() {
            Some(note(
                w().view.viewing_used_up,
                fill(
                    w().view.viewing_back_on,
                    &[("value", &crate::actions::homes::plan::next_month(self.ctx))],
                ),
                false,
            ))
        } else if online {
            None
        } else if let Some((at, _)) = computer_offline(self.ctx, self.home) {
            let title = if at > 0 {
                fill(w().health.home_computer_offline_since, &[("time", &since(at, &tz))])
            } else {
                w().health.home_computer_offline.into()
            };
            Some(note(title, w().view.computer_offline_todo, false))
        } else if retired {
            Some(note(
                fill(w().view.is_put_away, &[("name", &name)]),
                w().view.videos_below_play,
                false,
            ))
        } else if seen <= 0 {
            Some(note(
                fill(w().view.hasnt_connected_yet, &[("name", &name)]),
                w().view.never_connected_todo,
                false,
            ))
        } else {
            Some(self.offline_note(seen, &tz))
        }
    }

    /// The camera is offline since `seen`: why it may be, and what to do.
    fn offline_note(self, seen: i64, tz: &str) -> Note {
        let id = self.id.get();
        let words = self.home.health.with(|h| {
            h.as_ref()
                .and_then(|h| h.cameras.iter().find(|c| c.id == id).map(offline_words))
        });
        let line =
            words.map_or_default(|(why, todo)| fill(w().view.offline_details, &[("todo", &todo), ("why", &why)]));
        note(fill(w().view.offline_since, &[("time", &since(seen, tz))]), line, false)
    }

    /// Live may start now (by itself: `auto`, which also respects the browser saving data).
    pub(crate) fn can_live(self, auto: bool) -> bool {
        untrack(|| self.blocked()).is_none() && visible() && !(auto && save_data())
    }
}
