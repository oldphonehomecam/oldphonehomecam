//! The camera view's state in parts: what is on the stage, the player behind it, saving and
//! deleting videos, and the day's film.

use crate::actions::layer::Layer;
use crate::adapters::page::focus_soon;
use crate::adapters::player::open::Player;
use crate::models::stage::{Mode, Note, Sum};
use crate::models::video_job::Job;
use domain::Ms;
use leptos::prelude::*;
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::JsValue;

/// What the stage shows.
#[derive(Clone, Copy)]
pub(crate) struct Stage {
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
    pub(crate) video: NodeRef<leptos::html::Video>,
    pub(crate) area: NodeRef<leptos::html::Div>,
}

/// The player that feeds the stage's video.
#[derive(Clone, Copy)]
pub(crate) struct Playback {
    pub(crate) player: StoredValue<Option<Rc<Player>>, LocalStorage>,
    /// a newer playback ends an older one
    pub(crate) epoch: StoredValue<u32>,
    /// the pieces of the video on the stage, by hash: saving it doesn't fetch them again
    pub(crate) here: StoredValue<HashMap<String, Rc<[u8]>>, LocalStorage>,
}

/// Saving and deleting videos.
#[derive(Clone, Copy)]
pub(crate) struct Saving {
    /// Delete asks
    pub(crate) confirm: Layer,
    pub(crate) jobs: RwSignal<HashMap<String, Job>>,
    /// files ready to share, by row
    pub(crate) files: StoredValue<HashMap<String, Vec<JsValue>>, LocalStorage>,
}

/// The day's film: one short video of the day's moments.
#[derive(Clone, Copy)]
pub(crate) struct DayFilm {
    pub(crate) sum: RwSignal<Option<Sum>>,
    /// the summary video's object URL
    pub(crate) sum_video: StoredValue<Option<String>>,
    /// the camera and day whose film was asked for
    pub(crate) sum_of: StoredValue<Option<(String, Ms)>>,
}

impl Stage {
    pub(crate) fn new() -> Self {
        Self {
            mode: RwSignal::new(Mode::Idle),
            frame: RwSignal::new(false),
            slow: RwSignal::new(false),
            ended: RwSignal::new(false),
            note: RwSignal::new(None),
            len: RwSignal::new(None),
            poster: RwSignal::new(None),
            resume: StoredValue::new(false),
            video: NodeRef::new(),
            area: NodeRef::new(),
        }
    }
}

impl Playback {
    pub(crate) fn new() -> Self {
        Self {
            player: StoredValue::new_local(None),
            epoch: StoredValue::new(0),
            here: StoredValue::new_local(HashMap::new()),
        }
    }
}

impl Saving {
    pub(crate) fn new() -> Self {
        Self {
            confirm: Layer::new().on_close(|| focus_soon("#cv-del")),
            jobs: RwSignal::new(HashMap::new()),
            files: StoredValue::new_local(HashMap::new()),
        }
    }
}

impl DayFilm {
    pub(crate) fn new() -> Self {
        Self {
            sum: RwSignal::new(None),
            sum_video: StoredValue::new(None),
            sum_of: StoredValue::new(None),
        }
    }
}
