//! The camera view's state as it opens.

#![allow(
    clippy::large_types_passed_by_value,
    reason = "handles of signals are Copy, and move into each closure"
)]

use crate::actions::day::day_videos::DayVideos;
use crate::actions::layer::Layer;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::page::focus_soon;
use crate::models::stage::Mode;
use crate::pages::camera_view::state::V;
use domain::Camera;
use leptos::prelude::*;
use std::collections::HashMap;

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
            mode: RwSignal::new(Mode::Idle),
            frame: RwSignal::new(false),
            slow: RwSignal::new(false),
            ended: RwSignal::new(false),
            note: RwSignal::new(None),
            len: RwSignal::new(None),
            poster: RwSignal::new(None),
            resume: StoredValue::new(false),
            sum: RwSignal::new(None),
            confirm: Layer::new().on_close(|| focus_soon("#cv-del")),
            jobs: RwSignal::new(HashMap::new()),
            files: StoredValue::new_local(HashMap::new()),
            sum_video: StoredValue::new(None),
            video: NodeRef::new(),
            stage: NodeRef::new(),
            player: StoredValue::new_local(None),
            epoch: StoredValue::new(0),
            sum_of: StoredValue::new(None),
            here: StoredValue::new_local(HashMap::new()),
            then: StoredValue::new(None),
        }
    }
}
