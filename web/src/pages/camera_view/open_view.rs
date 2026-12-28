//! The camera view's state as it opens.

use crate::actions::day::day_videos::DayVideos;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::pages::camera_view::parts::{DayFilm, Playback, Saving, Stage};
use crate::pages::camera_view::state::V;
use domain::Camera;
use leptos::prelude::*;

impl V {
    pub(crate) fn new(
        ctx: Ctx,
        home: HomeCtx,
        id: RwSignal<String>,
        camera: Memo<Option<Camera>>,
        name: Memo<String>,
        d: DayVideos,
        at: StoredValue<String>,
    ) -> Self {
        Self {
            ctx,
            home,
            home_id: StoredValue::new(home.info.with_untracked(|s| s.id.clone())),
            id,
            all: RwSignal::new(false),
            camera,
            name,
            d,
            at,
            stage: Stage::new(),
            playback: Playback::new(),
            saving: Saving::new(),
            film: DayFilm::new(),
            then: StoredValue::new(None),
        }
    }
}
