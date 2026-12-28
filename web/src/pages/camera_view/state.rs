//! The camera view's state.

use crate::actions::day::day_videos::DayVideos;
use crate::actions::homes::ctx::Ctx;
use crate::actions::homes::home_ctx::HomeCtx;
use crate::actions::layer::Layer;
use crate::adapters::player::open::Player;
use crate::adapters::store::client::Client;
use crate::models::stage::{Mode, Note, Sum, Then};
use crate::models::video_job::Job;
use domain::{Camera, Ms};
use leptos::prelude::*;
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::JsValue;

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
    pub(crate) mode: RwSignal<Mode>,
    /// the video shows a frame (else the poster picture)
    pub(crate) frame: RwSignal<bool>,
    /// over 1 s without the first frame
    pub(crate) slow: RwSignal<bool>,
    pub(crate) ended: RwSignal<bool>,
    pub(crate) note: RwSignal<Option<Note>>,
    /// the past video's length, s
    pub(crate) len: RwSignal<Option<i64>>,
    /// the picture of the past video or summary on the stage
    pub(crate) poster: RwSignal<Option<String>>,
    /// live was on when it paused (page hidden, connection lost, settings open)
    pub(crate) resume: StoredValue<bool>,
    pub(crate) sum: RwSignal<Option<Sum>>,
    /// Delete asks
    pub(crate) confirm: Layer,
    pub(crate) jobs: RwSignal<HashMap<String, Job>>,
    /// files ready to share, by row
    pub(crate) files: StoredValue<HashMap<String, Vec<JsValue>>, LocalStorage>,
    /// the summary video's object URL
    pub(crate) sum_video: StoredValue<Option<String>>,
    pub(crate) video: NodeRef<leptos::html::Video>,
    pub(crate) stage: NodeRef<leptos::html::Div>,
    pub(crate) player: StoredValue<Option<Rc<Player>>, LocalStorage>,
    /// a newer playback ends an older one
    pub(crate) epoch: StoredValue<u32>,
    /// the camera and day whose film was asked for
    pub(crate) sum_of: StoredValue<Option<(String, Ms)>>,
    /// the pieces of the video on the stage, by hash: saving it doesn't fetch them again
    pub(crate) here: StoredValue<HashMap<String, Rc<[u8]>>, LocalStorage>,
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
        self.epoch.try_get_value().is_some()
    }
}
