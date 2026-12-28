//! This device as a camera: all the page knows of it.

use crate::actions::filming::open_camera::last_lens;
use crate::actions::filming::running::Running;
use crate::actions::filming::status::Status;
use crate::actions::frame::Frame;
use crate::actions::homes::record_for::{follow_home, follow_home_name};
use crate::actions::homes::use_home::Homes;
use crate::adapters::storage;
use crate::models::camera_page::{Does, Lacks, OffNote, Preview};
use crate::models::found::Found;
use leptos::prelude::*;

/// The page's state; copied into every closure.
#[derive(Clone, Copy)]
pub(crate) struct ThisCamera {
    pub(crate) frame: Frame,
    /// the home this device is in, once known and allowed
    pub(crate) home: Memo<Option<Found>>,
    /// that home, as people call it
    pub(crate) home_name: Memo<String>,
    /// the home's own computer serves the page, not the cloud
    pub(crate) lan: Memo<bool>,
    /// the search for the home is over
    pub(crate) searched: ReadSignal<bool>,
    pub(crate) signed_in: ReadSignal<bool>,
    pub(crate) status: Status,
    pub(crate) video: NodeRef<leptos::html::Video>,
    /// the running camera; dropping it stops the camera
    pub(crate) running: StoredValue<Option<Running>, LocalStorage>,
    /// the preview's stream before the camera starts (starting hands it over)
    pub(crate) stream: StoredValue<Option<web_sys::MediaStream>, LocalStorage>,
    pub(crate) name: RwSignal<String>,
    pub(crate) name_err: RwSignal<Option<&'static str>>,
    pub(crate) start_err: RwSignal<Option<String>>,
    pub(crate) preview: RwSignal<Preview>,
    /// the camera takes over a second to open
    pub(crate) slow: RwSignal<bool>,
    /// it hasn't opened in 10 s: say so, and offer to try again
    pub(crate) stuck: RwSignal<bool>,
    /// which ask for the camera is the latest: an older one that answers late gives its camera back
    pub(crate) asks: StoredValue<u32>,
    /// this page load has tried to turn the camera back on (`ON`)
    pub(crate) resumed: StoredValue<bool>,
    /// started by a person: asking to join is expected, and it waits for the owner
    pub(crate) asked: StoredValue<bool>,
    pub(crate) lens: RwSignal<String>,
    pub(crate) lenses: RwSignal<usize>,
    pub(crate) on: RwSignal<bool>,
    pub(crate) starting: RwSignal<bool>,
    pub(crate) off_note: RwSignal<Option<OffNote>>,
    pub(crate) details: RwSignal<bool>,
    /// "Log in and add it" was pressed: the login shows, and after it the camera starts
    pub(crate) joining: RwSignal<bool>,
}

impl ThisCamera {
    pub(crate) fn blocked(self) -> bool {
        matches!(self.preview.get(), Preview::No(_))
    }

    /// What the camera does. One that can't keep its videos isn't recording, whatever moves.
    pub(crate) fn does(self) -> Does {
        if !self.on.get() || self.status.storage.get().is_some() {
            Does::Nothing
        } else if self.status.is_recording.get() {
            Does::Recording
        } else {
            Does::On
        }
    }
}

impl ThisCamera {
    pub(crate) fn new(
        frame: Frame,
        found: Homes,
        on: RwSignal<bool>,
        lan: Memo<bool>,
        lacks: Memo<Option<Lacks>>,
    ) -> Self {
        let home = follow_home(found, on, lacks);
        let status = Status::new();
        Self {
            frame,
            home,
            home_name: follow_home_name(home, found.found, status),
            lan,
            searched: found.searched,
            signed_in: found.signed_in,
            status,
            video: NodeRef::new(),
            running: StoredValue::new_local(None),
            stream: StoredValue::new_local(None),
            name: RwSignal::new(storage::local_get("hc_camera_name").unwrap_or_default()),
            name_err: RwSignal::new(None),
            start_err: RwSignal::new(None),
            preview: RwSignal::new(Preview::Opening),
            slow: RwSignal::new(false),
            stuck: RwSignal::new(false),
            asks: StoredValue::new(0),
            resumed: StoredValue::new(false),
            asked: StoredValue::new(false),
            lens: RwSignal::new(last_lens()),
            lenses: RwSignal::new(0),
            on,
            starting: RwSignal::new(false),
            off_note: RwSignal::new(None),
            details: RwSignal::new(false),
            joining: RwSignal::new(false),
        }
    }
}
