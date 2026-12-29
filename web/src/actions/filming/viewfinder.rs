//! The camera's picture on the page before and while it films: opening it, and which lens.

use crate::actions::filming::open_camera::last_lens;
use crate::adapters::camera::stream::Stream;
use crate::models::camera_page::Preview;
use leptos::prelude::*;

#[derive(Clone, Copy)]
pub(crate) struct Viewfinder {
    pub(crate) video: NodeRef<leptos::html::Video>,
    /// the preview's stream before the camera starts (starting hands it over)
    pub(crate) stream: StoredValue<Option<Stream>, LocalStorage>,
    pub(crate) preview: RwSignal<Preview>,
    /// the camera takes over a second to open
    pub(crate) slow: RwSignal<bool>,
    /// it hasn't opened in 10 s: say so, and offer to try again
    pub(crate) stuck: RwSignal<bool>,
    /// which ask for the camera is the latest: an older one that answers late gives its camera back
    pub(crate) asks: StoredValue<u32>,
    pub(crate) lens: RwSignal<String>,
    pub(crate) lenses: RwSignal<usize>,
}

impl Viewfinder {
    pub(crate) fn new() -> Self {
        Self {
            video: NodeRef::new(),
            stream: StoredValue::new_local(None),
            preview: RwSignal::new(Preview::Opening),
            slow: RwSignal::new(false),
            stuck: RwSignal::new(false),
            asks: StoredValue::new(0),
            lens: RwSignal::new(last_lens()),
            lenses: RwSignal::new(0),
        }
    }

    pub(crate) fn blocked(self) -> bool {
        matches!(self.preview.get(), Preview::No(_))
    }
}
