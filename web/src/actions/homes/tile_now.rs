//! A camera as its tile shows it.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_videos::DayVideos;
use crate::actions::homes::plan::next_month;
use crate::actions::state::computer_offline::computer_offline;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::actions::wording::times::since;
use crate::locales::{fill, w};
use crate::models::tile_picture::Pic;
use domain::Camera;
use leptos::prelude::*;

/// A camera as its tile shows it.
#[derive(Clone, Copy)]
pub(crate) struct TileNow {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    pub(crate) today: DayVideos,
    pub(crate) camera: Memo<Camera>,
    pub(crate) pic: RwSignal<Pic>,
    pub(crate) fetching: StoredValue<bool>,
    pub(crate) joining: Memo<bool>,
    /// what's out of the ordinary; nothing while we can't know
    pub(crate) off: Memo<bool>,
    pub(crate) records: Memo<bool>,
    /// how old an old picture is
    pub(crate) age: Memo<Option<String>>,
}

impl TileNow {
    pub(crate) fn new(ctx: Ctx, home: HomeCtx, id: &str, today: DayVideos) -> Self {
        let camera = {
            let id = id.to_string();
            Memo::new(move |prev: Option<&Camera>| {
                home.info
                    .with(|s| s.cameras.iter().find(|c| c.id == id).cloned())
                    .or_else(|| prev.cloned())
                    .unwrap_or_else(|| Camera {
                        id: id.clone(),
                        ..Camera::default()
                    })
            })
        };
        // back from another page: the one it had
        let had = camera.with_untracked(|c| ctx.pics.latest.with_untracked(|m| m.get(&c.id).cloned()));
        let pic = RwSignal::new(had.map_or(Pic::Loading, |(u, at)| Pic::Shown(u, at)));
        let joining = Memo::new(move |_| camera.with(|c| !c.online && ctx.joined.with(|j| j.contains(&c.id))));
        let off = Memo::new(move |_| {
            ctx.connected.get()
                && ctx.fresh.get()
                && !joining.get()
                && camera.with(|c| !c.online && !c.settings.retired)
                || computer_offline(ctx, home).is_some() && camera.with(|c| !c.online)
        });
        let records = {
            let id = id.to_string();
            Memo::new(move |_| {
                ctx.connected.get()
                    && camera.with(|c| c.online)
                    && today
                        .all
                        .with(|v| v.iter().find(|v| v.p.camera == id).is_some_and(|v| v.p.open))
            })
        };
        let age = Memo::new(move |_| {
            let now = ctx.now.get();
            pic.with(|p| {
                if let Pic::Shown(_, t0) = p {
                    (now - t0 > 600_000).then(|| ctx.ago(*t0, &home.tz()))
                } else {
                    None
                }
            })
        });
        let t = Self {
            ctx,
            home,
            today,
            camera,
            pic,
            fetching: StoredValue::new(false),
            joining,
            off,
            records,
            age,
        };
        t.follow();
        t
    }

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
