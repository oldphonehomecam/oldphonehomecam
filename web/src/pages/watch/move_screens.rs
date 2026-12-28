//! Opens and closes the camera screens, with their history.

use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::settings::gone::Gone;
use crate::adapters::address::{hash, history_go, push_url, replace_url, watch_base_url};
use crate::adapters::page;
use crate::adapters::page::{card_sel, focus};
use crate::models::want::Want;
use crate::pages::watch::screen::Screen;
use leptos::prelude::*;

impl Screen {
    /// From a tile or a video's picture.
    pub(crate) fn open(self, home: HomeCtx, w: Want) {
        let sel = w.video.as_ref().map_or_else(
            || card_sel(&w.camera),
            |v| format!(".vid[data-camera=\"{}\"][data-id=\"{v}\"]", w.camera),
        );
        self.came_from
            .set_value((page::window().scroll_y().unwrap_or(0.0), sel));
        push_url(&w.url());
        self.pushed.set_value((true, false));
        self.enter(home, w);
    }

    /// What the address asked for, once its home shows.
    pub(crate) fn show(self, home: HomeCtx, mut w: Want) {
        w.settings = w.settings && self.ctx.owner.get_untracked();
        replace_url(&w.url());
        self.enter(home, w);
    }

    pub(crate) fn enter(self, home: HomeCtx, w: Want) {
        self.notice.set(None);
        self.at.set_value(w.camera.clone());
        self.settings.set(w.settings);
        self.open.set(Some((home, w)));
        page::window().scroll_to_with_x_and_y(0.0, 0.0);
    }

    /// Back to the page under it, where it was.
    pub(crate) fn close(self) {
        self.open.set(None);
        self.settings.set(false);
        self.pushed.set_value((false, false));
        let (y, sel) = self.came_from.get_value();
        self.came_from.set_value((0.0, String::new()));
        request_animation_frame(move || {
            page::window().scroll_to_with_x_and_y(0.0, y);
            if sel.is_empty() || !focus(&sel) {
                let _ = focus("#day-title") || focus("#page-title");
            }
        });
        // a rename made in the camera's settings shows at once
        self.ctx.refresh();
    }

    pub(crate) fn back(self) {
        if self.pushed.get_value().0 {
            history_go(-1);
        } else {
            replace_url(&watch_base_url());
            self.close();
        }
    }

    pub(crate) fn open_settings(self) {
        push_url(&format!("{}&settings", hash()));
        self.pushed.update_value(|p| p.1 = true);
        self.settings.set(true);
        page::window().scroll_to_with_x_and_y(0.0, 0.0);
    }

    pub(crate) fn close_settings(self) {
        if self.pushed.get_value().1 {
            history_go(-1);
        } else {
            replace_url(&hash().replace("&settings", ""));
            self.settings.set(false);
        }
    }

    /// The camera was removed or moved in its settings: the page says so.
    pub(crate) fn gone(self, g: &Gone) {
        self.ctx.frame.say(g.said(), false);
        self.came_from.update_value(|c| c.1.clear());
        let (camera, set) = self.pushed.get_value();
        if camera {
            history_go(-1 - i32::from(set));
        } else {
            replace_url(&watch_base_url());
            self.close();
        }
        self.notice.set(Some(g.notice()));
    }
}
