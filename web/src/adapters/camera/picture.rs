//! A frame as a JPEG.

use crate::adapters::camera::frame::Frame;
use crate::adapters::js;
use crate::adapters::js::{failure, wait, wait_any};
use crate::models::failure::Failure;
use crate::models::res::Res;
use std::future::Future;
use wasm_bindgen::JsCast;
use web_sys::{OffscreenCanvas, OffscreenCanvasRenderingContext2d};

impl Frame {
    /// A JPEG of it, at most `max_w` wide and of quality `q`: drawn now, encoded by the future.
    pub(crate) fn jpeg(&self, max_w: u32, q: f64) -> impl Future<Output = Res<Vec<u8>>> + 'static {
        let frame = &self.0;
        let (vw, vh) = (frame.display_width().max(1), frame.display_height().max(1));
        let w = vw.min(max_w);
        let h = (f64::from(vh) * f64::from(w) / f64::from(vw)).round() as u32;
        let drawn = (|| -> Res<OffscreenCanvas> {
            let c = OffscreenCanvas::new(w, h).map_err(failure)?;
            let ctx: OffscreenCanvasRenderingContext2d = c
                .get_context("2d")
                .map_err(failure)?
                .ok_or_else(|| Failure::Browser("no 2D context".into()))?
                .unchecked_into();
            ctx.draw_image_with_video_frame_and_dw_and_dh(frame, 0.0, 0.0, f64::from(w), f64::from(h))
                .map_err(failure)?;
            Ok(c)
        })();
        async move {
            let c = drawn?;
            let o = web_sys::ImageEncodeOptions::new();
            o.set_type("image/jpeg");
            o.set_quality(q);
            let blob: web_sys::Blob = wait(c.convert_to_blob_with_options(&o).map_err(failure)?).await?;
            Ok::<_, Failure>(js::bytes(&wait_any(blob.array_buffer()).await?))
        }
    }
}
