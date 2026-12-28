//! Keeps a tile's picture new.

use crate::actions::homes::newest_picture::newest_picture;
use crate::actions::homes::tile_now::TileNow;
use crate::adapters::clock;
use crate::adapters::page::visible;
use crate::models::tile_picture::Pic;
use leptos::prelude::*;
use leptos::task::spawn_local;

impl TileNow {
    /// On each list read (or the page seen again), a newer picture from a camera that is there.
    pub(crate) fn follow(self) {
        let Self { ctx, camera, pic, .. } = self;
        Effect::new(move |_| {
            ctx.listed.track();
            ctx.connects.track();
            ctx.vis_tick.track();
            if !visible() {
                return;
            }
            let online = camera.with_untracked(|c| c.online);
            let due = match pic.get_untracked() {
                Pic::Loading => true,
                Pic::Shown(_, t0) => online && clock::now_ms() - t0 > 120_000,
                Pic::Empty | Pic::Failed => online,
                Pic::Quota => false,
            };
            if due {
                self.fetch();
            }
        });
    }

    pub(crate) fn fetch(self) {
        let Self {
            ctx,
            home,
            today,
            pic,
            fetching,
            ..
        } = self;
        let Some(c) = ctx.client.get_untracked() else { return };
        if fetching.get_value() {
            return;
        }
        fetching.set_value(true);
        let (home_id, camera) = (home.info.with_untracked(|s| s.id.clone()), self.camera.get_untracked());
        // one that keeps no pictures between videos has its videos'
        let moved = today.all.with_untracked(|v| {
            v.iter()
                .find(|v| v.p.camera == camera.id && v.p.picture.is_some())
                .map(|v| (v.p.picture.clone().unwrap_or_default(), v.p.start))
        });
        spawn_local(async move {
            let next = newest_picture(ctx, &c, home_id, &camera, moved).await;
            // a picture that didn't come keeps the one shown (unless the month's viewing is used up)
            pic.try_update(|p| match next {
                Some(n) => *p = n,
                None if *p == Pic::Loading => *p = Pic::Failed,
                None => {}
            });
            fetching.try_set_value(false);
        });
    }
}
