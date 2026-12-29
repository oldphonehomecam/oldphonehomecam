//! A camera's settings, shared by the page's parts: the camera, its saver, why nothing can be changed.

use crate::actions::saving::saver::Saver;
use crate::actions::settings::camera_store::CameraStore;
use crate::actions::settings::why_fixed::camera_off;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::components::question::Question;
use domain::Camera;
use leptos::prelude::*;

/// A camera's settings, shared by the page's parts.
#[derive(Clone, Copy)]
pub(crate) struct CameraForm {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    pub(crate) id: StoredValue<String>,
    pub(crate) camera: Memo<Option<Camera>>,
    pub(crate) name: Memo<String>,
    pub(crate) s: Saver<CameraStore>,
    pub(crate) q: Question,
    /// why nothing can be changed now
    pub(crate) why: Signal<Option<String>>,
    pub(crate) off: Signal<bool>,
}

impl CameraForm {
    pub(crate) fn new(ctx: Ctx, home: HomeCtx, camera: Memo<Option<Camera>>, name: Memo<String>) -> Self {
        let id = camera
            .with_untracked(|c| c.as_ref().map(|c| c.id.clone()))
            .unwrap_or_default();
        let store = CameraStore {
            ctx,
            home,
            home_id: home.info.with_untracked(|s| s.id.clone()),
            id: id.clone(),
        };
        let why = {
            let id = id.clone();
            Memo::new(move |_| camera_off(ctx, home, &id))
        };
        Self {
            ctx,
            home,
            id: StoredValue::new(id),
            camera,
            name,
            s: Saver::new(store),
            q: Question::new(),
            why: why.into(),
            off: Signal::derive(move || why.with(Option::is_some)),
        }
    }
}
