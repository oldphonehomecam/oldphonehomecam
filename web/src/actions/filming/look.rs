//! Looks at a frame: movement, and the pictures the recording wants.

use crate::actions::filming::start_encoder::start_encoder;
use crate::actions::filming::state::{Filming, Shared};
use crate::adapters::js;
use crate::adapters::js::{failure, wait, wait_any};
use crate::models::failure::Failure;
use crate::models::res::Res;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{OffscreenCanvas, OffscreenCanvasRenderingContext2d, VideoFrame};

impl Filming {
    /// Give the detector a frame (twice a second): pictures it wants, and a new encoder when the
    /// size or rate should change.
    pub(crate) fn look(&mut self, t_us: i64, frame: &VideoFrame, ctx: &OffscreenCanvasRenderingContext2d, me: &Shared) {
        if ctx
            .draw_image_with_video_frame_and_dw_and_dh(frame, 0.0, 0.0, detect::W as f64, detect::H as f64)
            .is_err()
        {
            return;
        }
        let Ok(img) = ctx.get_image_data(0, 0, detect::W as i32, detect::H as i32) else {
            return;
        };
        let px = img.data();
        let gray: Vec<u8> = px
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| ((77 * u32::from(p[0]) + 150 * u32::from(p[1]) + 29 * u32::from(p[2]) + 128) >> 8) as u8)
            .collect();
        for want in self.rec.gray(t_us, &gray, detect::W, detect::H, detect::W) {
            let (max_w, q) = if want.still { (1280, 0.7) } else { (1920, 0.85) };
            capture(me, frame, max_w, q, move |st, jpeg| st.rec.jpeg(want.id, jpeg));
        }
        self.status.is_recording.set(self.rec.is_recording());
        self.status.recordings.set(self.rec.recordings);
        if !self.rec.is_recording() && self.rec.encode != self.encoding {
            start_encoder(me);
        }
    }
}

/// A JPEG of `frame`, at most `max_w` wide: drawn now, encoded later; `then` stores it.
pub(crate) fn capture(
    me: &Shared,
    frame: &VideoFrame,
    max_w: u32,
    q: f64,
    then: impl FnOnce(&mut Filming, Vec<u8>) + 'static,
) {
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
    let me = me.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let r = async {
            let c = drawn?;
            let o = web_sys::ImageEncodeOptions::new();
            o.set_type("image/jpeg");
            o.set_quality(q);
            let blob: web_sys::Blob = wait(c.convert_to_blob_with_options(&o).map_err(failure)?).await?;
            Ok::<_, Failure>(js::bytes(&wait_any(blob.array_buffer()).await?))
        };
        match r.await {
            Ok(b) => then(&mut me.borrow_mut(), b),
            Err(e) => web_sys::console::warn_1(&format!("picture: {e:?}").into()),
        }
    });
}
