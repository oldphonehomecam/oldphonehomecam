//! Where and how long a home keeps video: one choice, and where it is kept.

use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::saving::change::{Change, Store};
use crate::adapters::android;
use crate::locales::w;
use crate::models::failure::Failure;
use crate::models::res::Res;
use crate::services::retention::{days_of, places_on};
use domain::Retention;
use leptos::prelude::*;
use protocol::Action;

/// One thing about where and how long a home keeps video.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum RetentionSet {
    /// camera 0, home 1, cloud 2
    Place(usize, bool),
    Days(usize, u32),
    Gb(u32),
}

impl Change for RetentionSet {
    type Of = Retention;

    fn put(&self, k: &mut Retention) {
        match *self {
            Self::Place(i, on) => *[&mut k.places.camera, &mut k.places.home, &mut k.places.cloud][i] = on,
            Self::Days(i, d) => *[&mut k.camera_days, &mut k.home_days, &mut k.cloud_days][i] = d,
            Self::Gb(g) => k.camera_gb = g,
        }
    }

    fn now(&self, k: &Retention) -> Self {
        match *self {
            Self::Place(i, _) => Self::Place(i, places_on(k.places)[i]),
            Self::Days(i, _) => Self::Days(i, days_of(k)[i]),
            Self::Gb(_) => Self::Gb(k.camera_gb),
        }
    }

    fn field(&self) -> (u8, &'static str) {
        match *self {
            Self::Place(i, _) => (30 + i as u8, w().retention.where_videos_are_kept),
            Self::Days(i, _) => (33 + i as u8, w().retention.how_long_videos_are_kept),
            Self::Gb(_) => (36, w().retention.space_on_each_camera),
        }
    }
}

#[derive(Clone)]
pub(crate) struct HomeStore {
    pub(crate) ctx: Ctx,
    pub(crate) home: HomeCtx,
}

impl Store for HomeStore {
    type C = RetentionSet;

    fn ctx(&self) -> Ctx {
        self.ctx
    }

    fn read(&self) -> Option<Retention> {
        let id = self.home.info.with_untracked(|s| s.id.clone());
        self.ctx
            .homes
            .with(|v| v.iter().find(|s| s.id == id).map(|s| s.retention))
    }

    async fn send(&self, retention: Retention) -> Res<()> {
        let c = self.ctx.client.get_untracked().ok_or(Failure::Unreachable)?;
        c.act(Action::SetRetention {
            home_id: self.home.info.with_untracked(|s| s.id.clone()),
            retention,
        })
        .await
    }

    fn whose(&self) -> (String, String) {
        (
            self.home.info.with_untracked(|s| s.name.clone()),
            android::settings_url().to_string(),
        )
    }

    fn at_home(&self) -> bool {
        !self.home.is_cloud_only(self.ctx)
    }
}
