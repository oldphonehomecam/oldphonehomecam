//! A camera's settings: read from the list, sent to its home.

use crate::actions::saving::change::Store;
use crate::actions::settings::camera_set::CameraSet;
use crate::actions::settings::why_fixed::is_cloud_camera;
use crate::actions::state::ctx::Ctx;
use crate::actions::state::home_ctx::HomeCtx;
use crate::adapters::android;
use crate::adapters::store::client::Client;
use crate::models::failure::Failure;
use crate::models::res::Res;
use domain::{Camera, CameraSettings};
use leptos::prelude::*;
use protocol::Action;

/// A camera as an owner action names it: through the cloud, with its home.
pub(crate) fn camera_ref(c: &Client, home_id: &str, id: &str) -> String {
    if c.is_lan() {
        id.to_string()
    } else {
        format!("{home_id}/{id}")
    }
}

#[derive(Clone)]
pub(crate) struct CameraStore {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
    pub(crate) home_id: String,
    pub(crate) id: String,
}

impl CameraStore {
    pub(crate) fn camera<T>(&self, f: impl FnOnce(&Camera) -> T) -> Option<T> {
        self.ctx.homes.with(|v| {
            v.iter()
                .find(|s| s.id == self.home_id)?
                .cameras
                .iter()
                .find(|c| c.id == self.id)
                .map(f)
        })
    }
}

impl Store for CameraStore {
    type C = CameraSet;

    fn ctx(&self) -> Ctx {
        self.ctx
    }

    fn read(&self) -> Option<(String, CameraSettings)> {
        self.camera(|c| (c.name.clone(), c.settings))
    }

    async fn send(&self, (name, settings): (String, CameraSettings)) -> Res<()> {
        let c = self.ctx.client.get_untracked().ok_or(Failure::Unreachable)?;
        c.act(Action::SetCamera {
            camera: camera_ref(&c, &self.home_id, &self.id),
            name,
            settings,
        })
        .await
    }

    fn whose(&self) -> (String, String) {
        (
            self.camera(|c| c.name.clone()).unwrap_or_default(),
            format!("{}#camera={}", android::settings_url(), self.id),
        )
    }

    fn at_home(&self) -> bool {
        !is_cloud_camera(self.ctx, self.home, &self.id)
    }

    fn later(&self, c: &CameraSet) -> Option<String> {
        // the rest is the home's, not the camera's
        let its = !matches!(
            c,
            CameraSet::Name(_) | CameraSet::Own(_) | CameraSet::Away(_) | CameraSet::Look(_)
        );
        self.camera(|c| (!c.online).then(|| c.name.clone()))
            .flatten()
            .filter(|_| its)
    }
}
