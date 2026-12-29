//! Where the detector's small frames are drawn.

use crate::adapters::camera::frame::Frame;
use crate::adapters::js;
use crate::adapters::js::failure;
use crate::models::failure::Failure;
use crate::models::res::Res;
use wasm_bindgen::JsCast;
use web_sys::{OffscreenCanvas, OffscreenCanvasRenderingContext2d};

/// A canvas of the detector's size.
#[derive(Clone)]
pub(crate) struct DetectorCanvas(OffscreenCanvasRenderingContext2d);

impl DetectorCanvas {
    pub(crate) fn new() -> Res<Self> {
        let canvas = OffscreenCanvas::new(detect::W as u32, detect::H as u32).map_err(failure)?;
        let opts = js_sys::Object::new();
        js::set(&opts, "willReadFrequently", true);
        Ok(Self(
            canvas
                .get_context_with_context_options("2d", &opts)
                .map_err(failure)?
                .ok_or_else(|| Failure::Browser("no 2D context".into()))?
                .unchecked_into(),
        ))
    }

    /// `frame` drawn at the detector's size: its pixels, RGBA; none if it can't be drawn.
    pub(crate) fn pixels(&self, frame: &Frame) -> Option<Vec<u8>> {
        if self
            .0
            .draw_image_with_video_frame_and_dw_and_dh(&frame.0, 0.0, 0.0, detect::W as f64, detect::H as f64)
            .is_err()
        {
            return None;
        }
        let img = self.0.get_image_data(0, 0, detect::W as i32, detect::H as i32).ok()?;
        Some(img.data().0)
    }
}
