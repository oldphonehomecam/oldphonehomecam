//! Opens a day's page, goes to another day, and back.

use crate::actions::recap::recaps::{Recaps, day_url};
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::address::{history_go, push_url, replace_url, watch_base_url};
use crate::adapters::page;
use crate::adapters::page::focus_soon;
use leptos::prelude::*;

impl Recaps {
    /// From a home's strip of days, or its recap line (`play`: the film too).
    pub(crate) fn show(self, home: HomeCtx, day: String, play: bool) {
        self.scroll.set_value(page::window().scroll_y().unwrap_or(0.0));
        push_url(&day_url(&home.info.with_untracked(|s| s.id.clone()), &day, None));
        self.pushed.set_value(true);
        self.play.set_value(play);
        self.only.set(None);
        self.open.set(Some((home, day)));
        page::window().scroll_to_with_x_and_y(0.0, 0.0);
        focus_soon("#day-title");
    }

    /// Another day, or another camera, in place.
    pub(crate) fn go(self, day: String, only: Option<String>) {
        let Some((home, was)) = self.open.get_untracked() else {
            return;
        };
        replace_url(&day_url(
            &home.info.with_untracked(|s| s.id.clone()),
            &day,
            only.as_deref(),
        ));
        self.only.set(only);
        if was != day {
            self.open.set(Some((home, day)));
        }
    }

    pub(crate) fn back(self) {
        if self.pushed.get_value() {
            history_go(-1);
        } else {
            replace_url(&watch_base_url());
            self.open.set(None);
            focus_soon("#page-title");
        }
    }
}
