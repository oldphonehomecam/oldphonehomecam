//! Looks at a frame: movement, and the pictures the recording wants.

use crate::actions::filming::start_encoder::start_encoder;
use crate::actions::filming::state::{Filming, Shared};
use crate::adapters::camera::detector_canvas::DetectorCanvas;
use crate::adapters::camera::frame::Frame;
use crate::adapters::js::spawn;
use leptos::prelude::*;

impl Filming {
    /// Give the detector a frame (twice a second): pictures it wants, and a new encoder when the
    /// size or rate should change.
    pub(crate) fn look(&mut self, t_us: i64, frame: &Frame, ctx: &DetectorCanvas, me: &Shared) {
        let Some(px) = ctx.pixels(frame) else {
            return;
        };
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
    frame: &Frame,
    max_w: u32,
    q: f64,
    then: impl FnOnce(&mut Filming, Vec<u8>) + 'static,
) {
    let jpeg = frame.jpeg(max_w, q);
    let me = me.clone();
    spawn(async move {
        match jpeg.await {
            Ok(b) => then(&mut me.borrow_mut(), b),
            Err(e) => leptos::logging::warn!("picture: {e:?}"),
        }
    });
}
