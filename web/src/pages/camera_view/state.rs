//! The camera view's state.

use crate::actions::day::day_videos::DayVideos;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::store::client::Client;
use crate::models::stage::Then;
use crate::pages::camera_view::parts::{DayFilm, Playback, Saving, Stage};
use domain::Camera;
use leptos::prelude::*;
use std::rc::Rc;

/// The view's state; its methods are what its controls do.
#[derive(Clone, Copy)]
pub(crate) struct V {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    /// the home's id: its own, to stop live video with when the page goes and `home` before it
    pub(crate) home_id: StoredValue<String>,
    /// the camera on the stage
    pub(crate) id: RwSignal<String>,
    /// the list under it shows every camera's videos
    pub(crate) all: RwSignal<bool>,
    /// none once it was removed
    pub(crate) camera: Memo<Option<Camera>>,
    pub(crate) name: Memo<String>,
    pub(crate) d: DayVideos,
    pub(crate) at: StoredValue<String>,
    pub(crate) stage: Stage,
    pub(crate) playback: Playback,
    pub(crate) saving: Saving,
    pub(crate) film: DayFilm,
    /// what to show once the day's list is here
    pub(crate) then: StoredValue<Option<Then>>,
}

impl V {
    pub(crate) fn tz(self) -> String {
        self.home.info.with_untracked(|s| s.tz.clone())
    }

    pub(crate) fn home_name(self) -> String {
        self.home.info.with_untracked(|s| s.name.clone())
    }

    pub(crate) fn home_id(self) -> String {
        self.home_id.get_value()
    }

    pub(crate) fn client(self) -> Option<Rc<Client>> {
        self.ctx.client.get_untracked()
    }

    /// The view is still there: async work checks this after a wait, as the view may have closed.
    pub(crate) fn alive(self) -> bool {
        self.playback.epoch.try_get_value().is_some()
    }
}
