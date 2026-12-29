//! What a camera's tile says: its label, and what stands in place of its picture.

use crate::actions::homes::plan::next_month;
use crate::actions::homes::tile_now::TileNow;
use crate::actions::wording::times::since;
use crate::locales::{fill, w};
use crate::models::tile_picture::Pic;
use leptos::prelude::*;

impl TileNow {
    /// What the tile is called: the camera's name and how it is now.
    pub(crate) fn label(self) -> String {
        let Self {
            camera,
            joining,
            off,
            records,
            ..
        } = self;
        let name = camera.with(|c| c.name.clone());
        let template = if off.get() {
            let seen = camera.with(|c| c.seen);
            if seen > 0 {
                return fill(
                    w().tiles.live_offline,
                    &[("name", &name), ("time", &since(seen, &self.home.tz()))],
                );
            }
            w().tiles.live_never
        } else if joining.get() {
            w().tiles.live_joining
        } else if records.get() {
            w().tiles.live_recording
        } else {
            w().tiles.live_plain
        };
        fill(template, &[("name", &name)])
    }

    /// What stands in place of the picture.
    pub(crate) fn words(self) -> Option<String> {
        match self.pic.get() {
            Pic::Empty => Some(w().tiles.no_picture_today.to_string()),
            Pic::Failed => Some(w().tiles.the_picture_didnt_load.into()),
            Pic::Quota => Some(fill(w().tiles.no_picture_until, &[("value", &next_month(self.ctx))])),
            Pic::Loading | Pic::Shown(..) => None,
        }
    }
}
